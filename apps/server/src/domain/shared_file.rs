use serde::Serialize;
use uuid::Uuid;

use super::device::Device;

/// A complete file, available for download.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct SharedFile {
    pub id: Uuid,
    pub name: String,
    pub size_bytes: u64,
    pub sender: Device,
}
