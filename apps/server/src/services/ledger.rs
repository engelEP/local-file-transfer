use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

const LEDGER_FILE: &str = ".received.json";
const LEDGER_TEMP_FILE: &str = ".received.json.tmp";

/// Identifies a file exactly as it was received. If its size or date changes, the
/// user modified or replaced it and it no longer belongs to the application.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    pub name: String,
    pub size_bytes: u64,
    received_at_ms: u64,
    #[serde(default)]
    pub sender_name: String,
}

impl Receipt {
    fn read(path: &Path, sender_name: &str) -> io::Result<Self> {
        let metadata = fs::symlink_metadata(path)?;
        let name = path.file_name().and_then(OsStr::to_str);
        let (Some(name), true) = (name, metadata.is_file()) else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        Ok(Self {
            name: name.to_owned(),
            size_bytes: metadata.len(),
            received_at_ms: to_millis(metadata.modified()?),
            sender_name: sender_name.to_owned(),
        })
    }

    /// Whether `root` still holds exactly what was received.
    fn is_intact(&self, root: &Path) -> bool {
        // A tampered ledger must not give access to anything outside the folder.
        is_single_component(&self.name)
            && Self::read(&root.join(&self.name), &self.sender_name).is_ok_and(|current| {
                current.size_bytes == self.size_bytes && current.received_at_ms == self.received_at_ms
            })
    }
}

/// Persistent record of what was received. Automatic cleanup only deletes what is
/// listed here: the folder may also hold the user's own files.
#[derive(Debug)]
pub struct Ledger {
    root: PathBuf,
    receipts: Vec<Receipt>,
}

impl Ledger {
    /// An unreadable ledger starts empty: keeping too much is the safe option.
    pub fn load(root: &Path) -> Self {
        let receipts = match fs::read(root.join(LEDGER_FILE)) {
            Ok(content) => serde_json::from_slice(&content).unwrap_or_else(|error| {
                tracing::warn!(%error, "ignoring an unreadable ledger; older files will be kept");
                Vec::new()
            }),
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    tracing::warn!(%error, "could not read the ledger; older files will be kept");
                }
                Vec::new()
            }
        };
        Self {
            root: root.to_owned(),
            receipts,
        }
    }

    /// Received files that are still intact, oldest first.
    pub fn intact(&self) -> Vec<Receipt> {
        self.receipts
            .iter()
            .filter(|receipt| receipt.is_intact(&self.root))
            .cloned()
            .collect()
    }

    pub fn record(&mut self, path: &Path, sender_name: &str) {
        match Receipt::read(path, sender_name) {
            Ok(receipt) => {
                self.receipts.retain(|existing| existing.name != receipt.name);
                self.receipts.push(receipt);
                self.save();
            }
            Err(error) => tracing::warn!(%error, "a received file will not expire"),
        }
    }

    pub fn forget(&mut self, path: &Path) {
        self.receipts
            .retain(|receipt| path.file_name() != Some(OsStr::new(&receipt.name)));
        self.save();
    }

    pub fn remove_received_before(&mut self, limit: SystemTime) -> Vec<PathBuf> {
        let limit_ms = to_millis(limit);
        let mut removed = Vec::new();
        let root = &self.root;
        let count = self.receipts.len();
        self.receipts.retain(|receipt| {
            if receipt.received_at_ms >= limit_ms {
                return true;
            }
            // Moved, deleted or modified: no longer our responsibility.
            if !receipt.is_intact(root) {
                return false;
            }
            let path = root.join(&receipt.name);
            if let Err(error) = fs::remove_file(&path) {
                tracing::warn!(%error, "could not delete an expired file; will retry");
                return true;
            }
            removed.push(path);
            false
        });
        if self.receipts.len() != count {
            self.save();
        }
        removed
    }

    /// A failure here only delays future cleanups; it must not spoil an upload.
    fn save(&self) {
        let temp = self.root.join(LEDGER_TEMP_FILE);
        let result = serde_json::to_vec(&self.receipts)
            .map_err(io::Error::from)
            .and_then(|content| fs::write(&temp, content))
            .and_then(|()| fs::rename(&temp, self.root.join(LEDGER_FILE)));
        if let Err(error) = result {
            tracing::warn!(%error, "could not save the ledger");
        }
    }
}

fn is_single_component(name: &str) -> bool {
    Path::new(name).file_name() == Some(OsStr::new(name))
}

fn to_millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |elapsed| {
        u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tempfile::TempDir;

    use super::*;

    fn write(directory: &TempDir, name: &str, content: &str) -> PathBuf {
        let path = directory.path().join(name);
        fs::write(&path, content).unwrap();
        path
    }

    fn future() -> SystemTime {
        SystemTime::now() + Duration::from_secs(60)
    }

    #[test]
    fn removes_only_expired_files_it_received_even_after_a_restart() {
        let directory = TempDir::new().unwrap();
        let received = write(&directory, "received.txt", "1");
        let personal = write(&directory, "personal.txt", "2");
        Ledger::load(directory.path()).record(&received, "Pixel");

        let mut ledger = Ledger::load(directory.path());
        let intact = ledger.intact();
        assert_eq!(intact.len(), 1);
        assert_eq!(
            (intact[0].name.as_str(), intact[0].sender_name.as_str()),
            ("received.txt", "Pixel")
        );
        let past = SystemTime::now() - Duration::from_secs(60);
        assert!(ledger.remove_received_before(past).is_empty());
        assert_eq!(
            ledger.remove_received_before(future()),
            std::slice::from_ref(&received)
        );
        assert!(!received.exists());
        assert!(personal.exists());
    }

    #[test]
    fn keeps_files_the_user_changed() {
        let directory = TempDir::new().unwrap();
        let path = write(&directory, "note.txt", "original");
        let mut ledger = Ledger::load(directory.path());
        ledger.record(&path, "Pixel");
        write(&directory, "note.txt", "edited by the user");

        assert!(ledger.intact().is_empty());
        assert!(ledger.remove_received_before(future()).is_empty());
        assert!(path.exists());
    }

    #[test]
    fn a_damaged_or_tampered_ledger_exposes_and_deletes_nothing() {
        let directory = TempDir::new().unwrap();
        let outside = write(&directory, "outside.txt", "x");
        let root = directory.path().join("root");
        fs::create_dir(&root).unwrap();
        let mut receipt = Receipt::read(&outside, "x").unwrap();
        receipt.name = "../outside.txt".to_owned();

        for content in [b"not json".to_vec(), serde_json::to_vec(&[receipt]).unwrap()] {
            fs::write(root.join(LEDGER_FILE), content).unwrap();
            assert!(Ledger::load(&root).intact().is_empty());
            assert!(Ledger::load(&root).remove_received_before(future()).is_empty());
            assert!(outside.exists());
        }
    }
}
