//! Persistent ingestion progress checkpoint.
//!
//! The checkpoint records the **next** fragment file that should be processed,
//! together with a `completed` flag flipped to `true` once the whole input
//! directory has been consumed. Granularity is intentionally per-fragment: on
//! restart the program will re-open the recorded fragment from the beginning,
//! which is safe because [`crate::dao::system_dao::SystemDao`] upserts on
//! natural keys.

use std::fs;
use std::path::{Path, PathBuf};

use exn::{Result, ResultExt};
use serde::{Deserialize, Serialize};

/// On-disk checkpoint payload.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Checkpoint {
    /// File name (not full path) of the next fragment to ingest. `None` once
    /// ingestion has completed.
    pub next_fragment: Option<String>,
    /// `true` once all fragments have been fully ingested at least once.
    pub completed: bool,
}

/// Errors raised while loading or persisting a [`Checkpoint`].
#[derive(Debug)]
pub enum CheckpointError {
    /// Reading the checkpoint file from disk failed.
    ReadFailed(PathBuf),
    /// Deserializing the checkpoint JSON payload failed.
    DeserializeFailed(PathBuf),
    /// Serializing the checkpoint payload to JSON failed.
    SerializeFailed,
    /// Writing the temporary checkpoint file failed.
    WriteFailed(PathBuf),
    /// Atomically renaming the temporary file over the destination failed.
    RenameFailed(PathBuf),
}

impl core::fmt::Display for CheckpointError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ReadFailed(p) => write!(f, "failed to read checkpoint file at {p:?}"),
            Self::DeserializeFailed(p) => {
                write!(f, "failed to deserialize checkpoint JSON at {p:?}")
            }
            Self::SerializeFailed => write!(f, "failed to serialize checkpoint payload to JSON"),
            Self::WriteFailed(p) => write!(f, "failed to write temporary checkpoint file at {p:?}"),
            Self::RenameFailed(p) => {
                write!(f, "failed to atomically replace checkpoint file at {p:?}")
            }
        }
    }
}

impl core::error::Error for CheckpointError {}

/// Loads a checkpoint from `path`.
///
/// Returns `Ok(None)` if the file does not exist, allowing first-run startup
/// to proceed without a checkpoint. Any other I/O or deserialization failure
/// is reported as an error so silent data corruption cannot be masked.
pub fn load(path: &Path) -> Result<Option<Checkpoint>, CheckpointError> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(path)
        .or_raise(|| CheckpointError::ReadFailed(path.to_path_buf()))?;
    let parsed: Checkpoint = serde_json::from_str(&raw)
        .or_raise(|| CheckpointError::DeserializeFailed(path.to_path_buf()))?;
    Ok(Some(parsed))
}

/// Atomically writes `checkpoint` to `path`.
///
/// The payload is first written to a sibling `*.tmp` file and then renamed
/// over the destination so partial writes never leave a corrupt checkpoint
/// behind. The temporary file lives in the same directory as `path` so the
/// rename stays on a single filesystem.
pub fn save_atomic(path: &Path, checkpoint: &Checkpoint) -> Result<(), CheckpointError> {
    let json = serde_json::to_string_pretty(checkpoint)
        .or_raise(|| CheckpointError::SerializeFailed)?;

    let mut tmp_path = path.to_path_buf();
    let tmp_file_name = match path.file_name() {
        Some(name) => {
            let mut owned = name.to_os_string();
            owned.push(".tmp");
            owned
        }
        // Fallback for unusual paths without a file name component.
        None => std::ffi::OsString::from("ingest_checkpoint.json.tmp"),
    };
    tmp_path.set_file_name(tmp_file_name);

    fs::write(&tmp_path, json.as_bytes())
        .or_raise(|| CheckpointError::WriteFailed(tmp_path.clone()))?;
    fs::rename(&tmp_path, path)
        .or_raise(|| CheckpointError::RenameFailed(path.to_path_buf()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Builds a unique temp path for an individual test, avoiding collisions
    /// between concurrent test executions.
    fn unique_temp_path(suffix: &str) -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after UNIX_EPOCH")
            .as_nanos();
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "spansh_ingester_ckpt_{}_{}_{}_{}",
            std::process::id(),
            nanos,
            n,
            suffix
        ))
    }

    #[test]
    fn load_returns_none_when_file_missing() {
        let path = unique_temp_path("missing.json");
        let _ = fs::remove_file(&path);
        let result = load(&path).expect("loading a missing checkpoint should succeed");
        assert!(result.is_none());
    }

    #[test]
    fn save_then_load_round_trips_payload() {
        let path = unique_temp_path("roundtrip.json");
        let original = Checkpoint {
            next_fragment: Some("items_42_to_43.json.gz".to_string()),
            completed: false,
        };
        save_atomic(&path, &original).expect("save should succeed");
        let loaded = load(&path)
            .expect("load should succeed")
            .expect("file should exist after save");
        assert_eq!(loaded, original);
        let _ = fs::remove_file(&path);
    }
}

