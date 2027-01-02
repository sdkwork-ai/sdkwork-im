//! Durable snapshot storage contract for data channels.
//!
//! The default production adapter writes one atomic JSON snapshot to a
//! configured shared path; deployments that outgrow a shared volume can plug a
//! database-backed implementation of [`DataTransferSnapshotStore`] without
//! changing the runtime.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::{DataChannel, DataMember, DataMessage};

pub const DATA_TRANSFER_SNAPSHOT_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataChannelSnapshot {
    pub channel: DataChannel,
    pub members: Vec<DataMember>,
    pub seq: u64,
    pub log: Vec<DataMessage>,
    pub cursors: BTreeMap<String, u64>,
    pub trimmed_through_seq: u64,
    pub dedup: BTreeMap<String, u64>,
    pub dedup_order: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataTransferSnapshot {
    pub schema_version: u32,
    pub channels: Vec<DataChannelSnapshot>,
}

impl Default for DataTransferSnapshot {
    fn default() -> Self {
        Self {
            schema_version: DATA_TRANSFER_SNAPSHOT_SCHEMA_VERSION,
            channels: Vec::new(),
        }
    }
}

pub trait DataTransferSnapshotStore: Send + Sync {
    fn load_snapshot(&self) -> Result<Option<String>, String>;
    fn save_snapshot(&self, snapshot_json: &str) -> Result<(), String>;
}

#[derive(Clone, Debug)]
pub struct JsonFileSnapshotStore {
    path: PathBuf,
}

impl JsonFileSnapshotStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        self.path.as_path()
    }
}

impl DataTransferSnapshotStore for JsonFileSnapshotStore {
    fn load_snapshot(&self) -> Result<Option<String>, String> {
        match fs::read_to_string(&self.path) {
            Ok(content) => Ok(Some(content)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!(
                "failed to read data transfer snapshot {}: {error}",
                self.path.display()
            )),
        }
    }

    fn save_snapshot(&self, snapshot_json: &str) -> Result<(), String> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "failed to create data transfer snapshot directory {}: {error}",
                    parent.display()
                )
            })?;
        }
        let temp_path = self.path.with_extension("json.tmp");
        let mut file = fs::File::create(&temp_path).map_err(|error| {
            format!(
                "failed to create data transfer snapshot temp file {}: {error}",
                temp_path.display()
            )
        })?;
        file.write_all(snapshot_json.as_bytes()).map_err(|error| {
            format!(
                "failed to write data transfer snapshot temp file {}: {error}",
                temp_path.display()
            )
        })?;
        file.sync_all().map_err(|error| {
            format!(
                "failed to sync data transfer snapshot temp file {}: {error}",
                temp_path.display()
            )
        })?;
        fs::rename(&temp_path, &self.path).map_err(|error| {
            format!(
                "failed to publish data transfer snapshot {}: {error}",
                self.path.display()
            )
        })
    }
}
