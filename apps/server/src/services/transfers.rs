use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use uuid::Uuid;

use super::{events::EventBus, lock};
use crate::{
    domain::{
        device::Device,
        event::ServerEvent,
        transfer::{Direction, FailureReason, Transfer, TransferStatus},
    },
    error::AppError,
};

const PUBLISH_INTERVAL: Duration = Duration::from_millis(250);
const MAX_FINISHED_TRANSFERS: usize = 100;
/// Weight of the latest measurement in the displayed speed; the rest is history.
const SPEED_SMOOTHING: f64 = 0.4;

pub struct NewTransfer {
    pub id: Uuid,
    pub direction: Direction,
    pub file_name: String,
    pub total_bytes: u64,
    pub device: Device,
}

/// Registry of active and recent transfers.
#[derive(Clone)]
pub struct TransferTracker {
    transfers: Arc<Mutex<VecDeque<Transfer>>>,
    events: EventBus,
}

impl TransferTracker {
    pub fn new(events: EventBus) -> Self {
        Self {
            transfers: Arc::default(),
            events,
        }
    }

    pub fn list(&self) -> Vec<Transfer> {
        lock(&self.transfers).iter().cloned().collect()
    }

    pub fn begin(&self, new: NewTransfer) -> Result<TransferHandle, AppError> {
        let transfer = Transfer {
            id: new.id,
            direction: new.direction,
            file_name: new.file_name,
            total_bytes: new.total_bytes,
            transferred_bytes: 0,
            bytes_per_second: 0,
            device: new.device,
            status: TransferStatus::Active,
        };

        let mut transfers = lock(&self.transfers);
        if transfers.iter().any(|existing| existing.id == new.id) {
            return Err(AppError::DuplicateTransfer);
        }
        discard_oldest_finished(&mut transfers);
        transfers.push_back(transfer.clone());
        self.events.publish(ServerEvent::TransferUpdated { transfer });
        drop(transfers);

        let now = Instant::now();
        Ok(TransferHandle {
            tracker: self.clone(),
            id: new.id,
            transferred_bytes: 0,
            started_at: now,
            published_at: now,
            published_bytes: 0,
            speed: None,
            finished: false,
        })
    }

    /// Publishes while holding the lock so that events go out in order.
    fn update(&self, id: Uuid, change: impl FnOnce(&mut Transfer)) {
        let mut transfers = lock(&self.transfers);
        if let Some(transfer) = transfers.iter_mut().find(|transfer| transfer.id == id) {
            change(transfer);
            self.events.publish(ServerEvent::TransferUpdated {
                transfer: transfer.clone(),
            });
        }
    }
}

fn log_outcome(transfer: &Transfer) {
    let Transfer {
        direction,
        status,
        file_name,
        transferred_bytes,
        device,
        ..
    } = transfer;
    // `?` escapes the names: the client chooses them and they must not alter the terminal.
    match status {
        TransferStatus::Failed { reason } => {
            tracing::warn!(?file_name, device = ?device.name, ?reason, "{direction:?} failed");
        }
        _ => {
            tracing::info!(?file_name, device = ?device.name, bytes = transferred_bytes, "{direction:?} completed")
        }
    }
}

fn discard_oldest_finished(transfers: &mut VecDeque<Transfer>) {
    let is_finished = |transfer: &Transfer| transfer.status != TransferStatus::Active;
    if transfers.iter().filter(|transfer| is_finished(transfer)).count() >= MAX_FINISHED_TRANSFERS
        && let Some(oldest) = transfers.iter().position(is_finished)
    {
        transfers.remove(oldest);
    }
}

/// A transfer in progress. Dropping it unfinished marks it as interrupted,
/// which also covers cancellation when the client disconnects.
pub struct TransferHandle {
    tracker: TransferTracker,
    id: Uuid,
    transferred_bytes: u64,
    started_at: Instant,
    published_at: Instant,
    published_bytes: u64,
    speed: Option<f64>,
    finished: bool,
}

impl TransferHandle {
    pub fn advance(&mut self, bytes: u64) {
        self.transferred_bytes += bytes;
        let elapsed = self.published_at.elapsed();
        if elapsed < PUBLISH_INTERVAL {
            return;
        }
        let current = (self.transferred_bytes - self.published_bytes) as f64 / elapsed.as_secs_f64();
        let speed = self.speed.map_or(current, |previous| {
            current * SPEED_SMOOTHING + previous * (1.0 - SPEED_SMOOTHING)
        });
        self.speed = Some(speed);
        self.published_at = Instant::now();
        self.published_bytes = self.transferred_bytes;
        self.publish(TransferStatus::Active, speed);
    }

    pub fn transferred_bytes(&self) -> u64 {
        self.transferred_bytes
    }

    pub fn complete(mut self) {
        self.finish(TransferStatus::Completed);
    }

    pub fn fail(mut self, reason: FailureReason) {
        self.finish(TransferStatus::Failed { reason });
    }

    fn finish(&mut self, status: TransferStatus) {
        if self.finished {
            return;
        }
        self.finished = true;
        let seconds = self.started_at.elapsed().as_secs_f64().max(f64::EPSILON);
        self.publish(status, self.transferred_bytes as f64 / seconds);
    }

    fn publish(&self, status: TransferStatus, speed: f64) {
        self.tracker.update(self.id, |transfer| {
            transfer.transferred_bytes = self.transferred_bytes;
            transfer.bytes_per_second = speed as u64;
            transfer.status = status;
            if status != TransferStatus::Active {
                log_outcome(transfer);
            }
        });
    }
}

impl Drop for TransferHandle {
    fn drop(&mut self) {
        self.finish(TransferStatus::Failed {
            reason: FailureReason::Interrupted,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upload(id: Uuid) -> NewTransfer {
        NewTransfer {
            id,
            direction: Direction::Upload,
            file_name: "a.bin".to_owned(),
            total_bytes: 10,
            device: Device::new("PC"),
        }
    }

    #[test]
    fn records_the_outcome_of_each_transfer() {
        let tracker = TransferTracker::new(EventBus::default());
        let mut completed = tracker.begin(upload(Uuid::new_v4())).unwrap();
        completed.advance(10);
        completed.complete();
        drop(tracker.begin(upload(Uuid::new_v4())).unwrap());
        tracker
            .begin(upload(Uuid::new_v4()))
            .unwrap()
            .fail(FailureReason::StorageFull);

        let transfers = tracker.list();
        assert_eq!(transfers[0].status, TransferStatus::Completed);
        assert_eq!(transfers[0].transferred_bytes, 10);
        assert_eq!(
            transfers[1].status,
            TransferStatus::Failed {
                reason: FailureReason::Interrupted
            }
        );
        assert_eq!(
            transfers[2].status,
            TransferStatus::Failed {
                reason: FailureReason::StorageFull
            }
        );
    }

    #[test]
    fn rejects_duplicate_ids() {
        let tracker = TransferTracker::new(EventBus::default());
        let id = Uuid::new_v4();
        let _active = tracker.begin(upload(id)).unwrap();
        assert!(matches!(
            tracker.begin(upload(id)),
            Err(AppError::DuplicateTransfer)
        ));
    }

    #[test]
    fn bounds_history_without_dropping_active_transfers() {
        let tracker = TransferTracker::new(EventBus::default());
        let active_id = Uuid::new_v4();
        let _active = tracker.begin(upload(active_id)).unwrap();
        for _ in 0..MAX_FINISHED_TRANSFERS * 2 {
            tracker.begin(upload(Uuid::new_v4())).unwrap().complete();
        }
        let transfers = tracker.list();
        assert_eq!(transfers.len(), MAX_FINISHED_TRANSFERS + 1);
        assert!(transfers.iter().any(|transfer| transfer.id == active_id));
    }
}
