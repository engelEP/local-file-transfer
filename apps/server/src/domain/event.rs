use serde::Serialize;
use uuid::Uuid;

use super::{shared_file::SharedFile, transfer::Transfer};

/// Messages the server emits in real time.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ServerEvent {
    /// The full state; replaces whatever the client had.
    Snapshot {
        files: Vec<SharedFile>,
        transfers: Vec<Transfer>,
    },
    TransferUpdated {
        transfer: Transfer,
    },
    FileAdded {
        file: SharedFile,
    },
    #[serde(rename_all = "camelCase")]
    FileRemoved {
        file_id: Uuid,
    },
}
