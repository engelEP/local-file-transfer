use std::{
    io,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime},
};

use bytes::Bytes;
use futures_util::{Stream, StreamExt};
use tokio::{fs::File, sync::broadcast, time::timeout};
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use super::{
    events::EventBus,
    lock,
    storage::Storage,
    transfers::{NewTransfer, TransferHandle, TransferTracker},
};
use crate::{
    domain::{
        device::Device, event::ServerEvent, file_name::SafeFileName, shared_file::SharedFile,
        transfer::Direction,
    },
    error::AppError,
};

/// After this long without data, the sender is considered gone.
const UPLOAD_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const ONE_DAY: Duration = Duration::from_secs(24 * 60 * 60);
const READ_BUFFER_BYTES: usize = 256 * 1024;

pub struct UploadRequest {
    pub transfer_id: Uuid,
    pub file_name: SafeFileName,
    pub size_bytes: u64,
    pub sender: Device,
}

pub struct Download<S> {
    pub name: String,
    pub size_bytes: u64,
    pub content: S,
}

struct CatalogEntry {
    file: SharedFile,
    path: PathBuf,
}

/// Limits chosen by whoever runs the server.
#[derive(Debug, Clone, Copy)]
pub struct FilePolicy {
    pub max_file_size_bytes: u64,
    /// `None` keeps files indefinitely.
    pub retention_days: Option<u32>,
}

/// File use cases: receive, list and deliver.
pub struct FileService {
    storage: Storage,
    catalog: Mutex<Vec<CatalogEntry>>,
    transfers: TransferTracker,
    events: EventBus,
    policy: FilePolicy,
}

impl FileService {
    pub fn new(storage: Storage, policy: FilePolicy) -> Self {
        let events = EventBus::default();
        let catalog = storage
            .received()
            .into_iter()
            .map(|(path, receipt)| CatalogEntry {
                file: SharedFile {
                    id: Uuid::new_v4(),
                    name: receipt.name,
                    size_bytes: receipt.size_bytes,
                    // Its session no longer exists, so only the name is kept.
                    sender: Device::new(&receipt.sender_name),
                },
                path,
            })
            .collect();
        Self {
            storage,
            catalog: Mutex::new(catalog),
            transfers: TransferTracker::new(events.clone()),
            events,
            policy,
        }
    }

    pub fn policy(&self) -> FilePolicy {
        self.policy
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ServerEvent> {
        self.events.subscribe()
    }

    pub fn snapshot(&self) -> ServerEvent {
        ServerEvent::Snapshot {
            files: lock(&self.catalog)
                .iter()
                .map(|entry| entry.file.clone())
                .collect(),
            transfers: self.transfers.list(),
        }
    }

    pub async fn upload<S, E>(&self, request: UploadRequest, content: S) -> Result<SharedFile, AppError>
    where
        S: Stream<Item = Result<Bytes, E>> + Unpin,
    {
        if request.size_bytes > self.policy.max_file_size_bytes {
            return Err(AppError::FileTooLarge {
                limit_bytes: self.policy.max_file_size_bytes,
            });
        }
        let mut transfer = self.transfers.begin(NewTransfer {
            id: request.transfer_id,
            direction: Direction::Upload,
            file_name: request.file_name.to_string(),
            total_bytes: request.size_bytes,
            device: request.sender.clone(),
        })?;

        match self.receive(request, content, &mut transfer).await {
            Ok(file) => {
                transfer.complete();
                Ok(file)
            }
            Err(error) => {
                transfer.fail(error.failure_reason());
                Err(error)
            }
        }
    }

    async fn receive<S, E>(
        &self,
        request: UploadRequest,
        mut content: S,
        transfer: &mut TransferHandle,
    ) -> Result<SharedFile, AppError>
    where
        S: Stream<Item = Result<Bytes, E>> + Unpin,
    {
        let mut partial = self.storage.create_partial().await?;
        while let Some(chunk) = timeout(UPLOAD_IDLE_TIMEOUT, content.next())
            .await
            .map_err(|_| AppError::Interrupted)?
        {
            let chunk = chunk.map_err(|_| AppError::Interrupted)?;
            partial.write(&chunk).await?;
            transfer.advance(chunk.len() as u64);
            if transfer.transferred_bytes() > request.size_bytes {
                return Err(AppError::InvalidRequest("more data than declared".to_owned()));
            }
        }
        if transfer.transferred_bytes() != request.size_bytes {
            return Err(AppError::Interrupted);
        }

        let path = partial
            .publish(request.file_name.clone(), request.sender.name.clone())
            .await?;
        // The final name may carry a suffix if another file already had it.
        let name = path.file_name().map_or_else(
            || request.file_name.to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let file = SharedFile {
            id: Uuid::new_v4(),
            name,
            size_bytes: request.size_bytes,
            sender: request.sender,
        };
        lock(&self.catalog).push(CatalogEntry {
            file: file.clone(),
            path,
        });
        self.events.publish(ServerEvent::FileAdded { file: file.clone() });
        Ok(file)
    }

    /// Stops sharing the file and deletes it from disk.
    pub async fn delete(&self, file_id: Uuid) -> Result<(), AppError> {
        let (name, path) = lock(&self.catalog)
            .iter()
            .find(|entry| entry.file.id == file_id)
            .map(|entry| (entry.file.name.clone(), entry.path.clone()))
            .ok_or(AppError::NotFound)?;
        self.storage.remove(path.clone()).await?;
        tracing::info!(file_name = ?name, "File deleted");
        self.unlist(&[path]);
        Ok(())
    }

    /// Deletes files kept longer than allowed and returns how many there were.
    pub async fn delete_expired(&self) -> Result<usize, AppError> {
        let limit = self
            .policy
            .retention_days
            .and_then(|days| SystemTime::now().checked_sub(ONE_DAY.saturating_mul(days)));
        let Some(limit) = limit else {
            return Ok(0);
        };
        let removed = self.storage.remove_received_before(limit).await?;
        self.unlist(&removed);
        Ok(removed.len())
    }

    fn unlist(&self, paths: &[PathBuf]) {
        lock(&self.catalog).retain(|entry| {
            let is_removed = paths.contains(&entry.path);
            if is_removed {
                self.events.publish(ServerEvent::FileRemoved {
                    file_id: entry.file.id,
                });
            }
            !is_removed
        });
    }

    pub async fn download(
        &self,
        file_id: Uuid,
        recipient: Device,
    ) -> Result<Download<impl Stream<Item = io::Result<Bytes>> + use<>>, AppError> {
        let (name, path) = lock(&self.catalog)
            .iter()
            .find(|entry| entry.file.id == file_id)
            .map(|entry| (entry.file.name.clone(), entry.path.clone()))
            .ok_or(AppError::NotFound)?;

        // The user may have moved or edited the file from their file manager.
        let file = File::open(path).await.map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => AppError::NotFound,
            _ => error.into(),
        })?;
        let size_bytes = file.metadata().await?.len();
        let transfer = self.transfers.begin(NewTransfer {
            id: Uuid::new_v4(),
            direction: Direction::Download,
            file_name: name.clone(),
            total_bytes: size_bytes,
            device: recipient,
        })?;
        Ok(Download {
            name,
            size_bytes,
            content: track(file, size_bytes, transfer),
        })
    }
}

/// Reads the file while counting what is delivered. If the recipient leaves, the
/// stream is dropped along with `transfer`, which is then marked as interrupted.
fn track(file: File, size_bytes: u64, transfer: TransferHandle) -> impl Stream<Item = io::Result<Bytes>> {
    let mut transfer = Some(transfer);
    if size_bytes == 0 {
        complete(&mut transfer);
    }
    ReaderStream::with_capacity(file, READ_BUFFER_BYTES).inspect(move |chunk| {
        if let (Ok(chunk), Some(active)) = (chunk, transfer.as_mut()) {
            active.advance(chunk.len() as u64);
            // HTTP stops reading once it reaches Content-Length: there is no later chance.
            if active.transferred_bytes() >= size_bytes {
                complete(&mut transfer);
            }
        }
    })
}

fn complete(transfer: &mut Option<TransferHandle>) {
    if let Some(transfer) = transfer.take() {
        transfer.complete();
    }
}
