//! ORIGIN persistence: versioned, checksummed local snapshots.
//!
//! This is a single-process local persistence layer, not a distributed database.
//! Atomic rename protects readers from partially-written snapshots on filesystems
//! that provide the usual same-filesystem rename guarantees.

use crate::{hash::digest, ledger::Chain};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use thiserror::Error;

const FORMAT_VERSION: u32 = 1;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum PersistenceError {
    #[error("snapshot I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("snapshot JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported snapshot format version: {0}")]
    UnsupportedVersion(u32),
    #[error("snapshot checksum mismatch")]
    ChecksumMismatch,
}

#[derive(Debug, Serialize, Deserialize)]
struct Snapshot {
    format_version: u32,
    state: Chain,
    checksum: String,
}

/// Save a complete ledger snapshot using write-sync-rename semantics.
pub fn save_snapshot(path: impl AsRef<Path>, chain: &Chain) -> Result<(), PersistenceError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }

    let state_bytes = serde_json::to_vec(chain)?;
    let snapshot = Snapshot {
        format_version: FORMAT_VERSION,
        state: chain.clone(),
        checksum: digest(b"REV/ORIGIN/SNAPSHOT/V1", &state_bytes),
    };
    let bytes = serde_json::to_vec_pretty(&snapshot)?;

    let temp_path = temporary_path(path);
    let write_result = (|| -> Result<(), PersistenceError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, path)?;
        Ok(())
    })();

    if write_result.is_err() {
        let _ = fs::remove_file(&temp_path);
    }
    write_result
}

/// Load a snapshot and reject unknown versions or corrupted state.
pub fn load_snapshot(path: impl AsRef<Path>) -> Result<Chain, PersistenceError> {
    let mut file = File::open(path)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let snapshot: Snapshot = serde_json::from_slice(&bytes)?;

    if snapshot.format_version != FORMAT_VERSION {
        return Err(PersistenceError::UnsupportedVersion(
            snapshot.format_version,
        ));
    }

    let state_bytes = serde_json::to_vec(&snapshot.state)?;
    let actual = digest(b"REV/ORIGIN/SNAPSHOT/V1", &state_bytes);
    if actual != snapshot.checksum {
        return Err(PersistenceError::ChecksumMismatch);
    }

    Ok(snapshot.state)
}

fn temporary_path(path: &Path) -> PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("snapshot");
    path.with_file_name(format!(".{name}.{}.{}.tmp", std::process::id(), sequence))
}

#[cfg(test)]
mod tests {
    use super::{load_snapshot, save_snapshot, PersistenceError};
    use crate::{
        ledger::{Chain, Transaction},
        persistence::FORMAT_VERSION,
    };
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn test_path(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("rev-{label}-{}-{nonce}.json", std::process::id()))
    }

    #[test]
    fn snapshot_round_trip_preserves_ledger_state() {
        let path = test_path("roundtrip");
        let mut chain = Chain::new([("alice", 100)]);
        chain
            .append_block(vec![Transaction::transfer("alice", "bob", 40, 0)], 10)
            .unwrap();

        save_snapshot(&path, &chain).unwrap();
        let restored = load_snapshot(&path).unwrap();

        assert_eq!(restored.height(), chain.height());
        assert_eq!(restored.tip_hash(), chain.tip_hash());
        assert_eq!(restored.balance("alice"), 60);
        assert_eq!(restored.balance("bob"), 40);
        assert_eq!(restored.nonce("alice"), 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn snapshot_detects_modified_state() {
        let path = test_path("tamper");
        let chain = Chain::new([("alice", 100)]);
        save_snapshot(&path, &chain).unwrap();

        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["state"]["balances"]["alice"] = serde_json::json!(999);
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();

        assert!(matches!(
            load_snapshot(&path),
            Err(PersistenceError::ChecksumMismatch)
        ));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn snapshot_rejects_unknown_format_version() {
        let path = test_path("version");
        let chain = Chain::new([("alice", 100)]);
        save_snapshot(&path, &chain).unwrap();

        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["format_version"] = serde_json::json!(FORMAT_VERSION + 1);
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();

        assert!(matches!(
            load_snapshot(&path),
            Err(PersistenceError::UnsupportedVersion(_))
        ));
        let _ = fs::remove_file(path);
    }
}
