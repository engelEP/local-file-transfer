use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

use tokio::{
    fs::File,
    io::{AsyncWriteExt, BufWriter},
    task,
};
use uuid::Uuid;

use super::{
    ledger::{Ledger, Receipt},
    lock,
};
use crate::domain::file_name::SafeFileName;

/// Inside the receiving folder, so that publishing is a simple rename.
const PARTIAL_DIR: &str = ".partial";
const WRITE_BUFFER_BYTES: usize = 512 * 1024;
const MAX_NAME_COPIES: u32 = 10_000;

/// The only module that modifies the receiving folder.
#[derive(Debug, Clone)]
pub struct Storage {
    root: PathBuf,
    ledger: Arc<Mutex<Ledger>>,
}

impl Storage {
    /// Prepares the folder and discards leftovers from a previous run.
    pub fn open(root: PathBuf) -> io::Result<Self> {
        let partial_dir = root.join(PARTIAL_DIR);
        fs::create_dir_all(&partial_dir)?;
        for entry in fs::read_dir(&partial_dir)? {
            fs::remove_file(entry?.path())?;
        }
        let ledger = Arc::new(Mutex::new(Ledger::load(&root)));
        Ok(Self { root, ledger })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Files received in previous runs that are still available.
    pub fn received(&self) -> Vec<(PathBuf, Receipt)> {
        let receipts = lock(&self.ledger).intact();
        receipts
            .into_iter()
            .map(|receipt| (self.root.join(&receipt.name), receipt))
            .collect()
    }

    pub async fn create_partial(&self) -> io::Result<PartialFile> {
        let path = self.root.join(PARTIAL_DIR).join(Uuid::new_v4().to_string());
        // The guard exists before the file: cancelling here leaves nothing behind either.
        let guard = RemoveOnDrop(Some(path.clone()));
        let file = File::create_new(&path).await?;
        Ok(PartialFile {
            writer: BufWriter::with_capacity(WRITE_BUFFER_BYTES, file),
            guard,
            storage: self.clone(),
        })
    }

    /// Deletes a published file. It already being gone also counts as success.
    pub async fn remove(&self, path: PathBuf) -> io::Result<()> {
        let ledger = Arc::clone(&self.ledger);
        task::spawn_blocking(move || {
            match fs::remove_file(&path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
            lock(&ledger).forget(&path);
            Ok(())
        })
        .await?
    }

    /// Deletes what was received before `limit` and returns the removed paths.
    pub async fn remove_received_before(&self, limit: SystemTime) -> io::Result<Vec<PathBuf>> {
        let ledger = Arc::clone(&self.ledger);
        Ok(task::spawn_blocking(move || lock(&ledger).remove_received_before(limit)).await?)
    }
}

/// A file being received. If it is never published, dropping it deletes it.
pub struct PartialFile {
    // Declared before the guard so that it is closed before being deleted.
    writer: BufWriter<File>,
    guard: RemoveOnDrop,
    storage: Storage,
}

impl PartialFile {
    pub async fn write(&mut self, chunk: &[u8]) -> io::Result<()> {
        self.writer.write_all(chunk).await
    }

    /// Makes the file visible under a free name and returns its path.
    pub async fn publish(mut self, name: SafeFileName, sender_name: String) -> io::Result<PathBuf> {
        self.writer.flush().await?;
        let Self {
            writer,
            guard,
            storage,
        } = self;
        drop(writer.into_inner().into_std().await);
        // A blocking task is not cancelled halfway even if the client leaves.
        task::spawn_blocking(move || {
            let path = publish_blocking(guard, &storage.root, &name)?;
            lock(&storage.ledger).record(&path, &sender_name);
            Ok(path)
        })
        .await?
    }
}

fn publish_blocking(mut partial: RemoveOnDrop, root: &Path, name: &SafeFileName) -> io::Result<PathBuf> {
    let Some(source) = partial.0.as_deref() else {
        return Err(io::ErrorKind::NotFound.into());
    };
    let target = reserve_name(root, name)?;
    if let Err(error) = fs::rename(source, &target) {
        remove_quietly(&target);
        return Err(error);
    }
    partial.0 = None;
    Ok(target)
}

/// `create_new` reserves the name atomically; the later rename only replaces
/// that empty placeholder, never one of the user's files.
fn reserve_name(root: &Path, name: &SafeFileName) -> io::Result<PathBuf> {
    for copy in 0..MAX_NAME_COPIES {
        let candidate = root.join(name.numbered(copy).as_str());
        match fs::File::create_new(&candidate) {
            Ok(_) => return Ok(candidate),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

struct RemoveOnDrop(Option<PathBuf>);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            remove_quietly(path);
        }
    }
}

fn remove_quietly(path: &Path) {
    if let Err(error) = fs::remove_file(path)
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(%error, "could not remove a temporary file");
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    fn partial_count(directory: &TempDir) -> usize {
        fs::read_dir(directory.path().join(PARTIAL_DIR)).unwrap().count()
    }

    #[tokio::test]
    async fn publishes_without_overwriting() {
        let directory = TempDir::new().unwrap();
        fs::write(directory.path().join("note.txt"), "original").unwrap();
        let storage = Storage::open(directory.path().to_owned()).unwrap();

        let mut partial = storage.create_partial().await.unwrap();
        partial.write(b"new content").await.unwrap();
        let path = partial
            .publish(SafeFileName::sanitize("note.txt"), "Pixel".to_owned())
            .await
            .unwrap();

        assert_eq!(path.file_name().unwrap(), "note (1).txt");
        assert_eq!(fs::read(path).unwrap(), b"new content");
        assert_eq!(fs::read(directory.path().join("note.txt")).unwrap(), b"original");
        assert_eq!(partial_count(&directory), 0);
    }

    #[tokio::test]
    async fn removes_unpublished_and_stale_partials() {
        let directory = TempDir::new().unwrap();
        let storage = Storage::open(directory.path().to_owned()).unwrap();

        let partial = storage.create_partial().await.unwrap();
        assert_eq!(partial_count(&directory), 1);
        drop(partial);
        assert_eq!(partial_count(&directory), 0);

        fs::write(directory.path().join(PARTIAL_DIR).join("stale"), "x").unwrap();
        Storage::open(directory.path().to_owned()).unwrap();
        assert_eq!(partial_count(&directory), 0);
    }
}
