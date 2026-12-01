//! Creating and removing `.metadata_never_index` markers, recorded in the ledger.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use sbg_core::{Classification, Ledger, LedgerEntry, MARKER_NAME, Verdict};

use crate::gitignore;

/// Result of attempting to exclude a directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Marker created and ledger updated.
    Marked,
    /// Marker already present; nothing to do.
    AlreadyMarked,
    /// `auto_apply` was false; nothing written.
    WouldMark,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// Path of the marker file inside `dir`.
#[must_use]
pub fn marker_path(dir: &Path) -> PathBuf {
    dir.join(MARKER_NAME)
}

/// Exclude `dir`: write the marker (unless already present or `auto_apply`
/// is false) and append a ledger entry.
pub fn mark(
    dir: &Path,
    verdict: &Verdict,
    source: &str,
    ledger: &Ledger,
    auto_apply: bool,
) -> Result<Outcome> {
    let marker = marker_path(dir);
    if marker.exists() {
        return Ok(Outcome::AlreadyMarked);
    }
    if !auto_apply {
        return Ok(Outcome::WouldMark);
    }
    fs::File::create(&marker).with_context(|| format!("creating marker {}", marker.display()))?;
    // Keep the marker out of `git status` if it landed inside a repo.
    // Best-effort: a git failure must not undo a successful exclusion.
    let _ = gitignore::ensure_excluded(dir);
    ledger.append(&LedgerEntry {
        path: dir.to_path_buf(),
        marker,
        class: verdict.class,
        reason: verdict.reason.clone(),
        ts_unix: now_unix(),
        source: source.to_string(),
    })?;
    Ok(Outcome::Marked)
}

/// Remove the marker from `dir` and record the reversal in the ledger.
/// Returns true if a marker was actually removed.
pub fn unmark(dir: &Path, ledger: &Ledger) -> Result<bool> {
    let marker = marker_path(dir);
    if !marker.exists() {
        return Ok(false);
    }
    fs::remove_file(&marker).with_context(|| format!("removing marker {}", marker.display()))?;
    ledger.append(&LedgerEntry {
        path: dir.to_path_buf(),
        marker,
        class: Classification::Unknown,
        reason: "unmarked by user".into(),
        ts_unix: now_unix(),
        source: "unmark".into(),
    })?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    use sbg_core::{Classification, Verdict};
    use tempfile::TempDir;

    fn verdict() -> Verdict {
        Verdict {
            class: Classification::Build,
            reason: "test".into(),
        }
    }

    #[test]
    fn would_mark_when_not_apply() {
        let base = TempDir::new().unwrap();
        fs::create_dir_all(base.path().join("junk")).unwrap();
        let ledger = Ledger::new(base.path().join("ledger.jsonl"));
        let dir = base.path().join("junk");

        assert_eq!(
            mark(&dir, &verdict(), "sweep", &ledger, false).unwrap(),
            Outcome::WouldMark
        );
        assert!(!marker_path(&dir).exists());
        assert!(ledger.read_all().unwrap().is_empty());
    }

    #[test]
    fn marked_creates_file_and_ledger() {
        let base = TempDir::new().unwrap();
        fs::create_dir_all(base.path().join("junk")).unwrap();
        let ledger = Ledger::new(base.path().join("ledger.jsonl"));
        let dir = base.path().join("junk");

        assert_eq!(
            mark(&dir, &verdict(), "sweep", &ledger, true).unwrap(),
            Outcome::Marked
        );
        assert!(marker_path(&dir).exists());
        assert_eq!(ledger.read_all().unwrap().len(), 1);
    }

    #[test]
    fn already_marked_is_idempotent() {
        let base = TempDir::new().unwrap();
        fs::create_dir_all(base.path().join("junk")).unwrap();
        let ledger = Ledger::new(base.path().join("ledger.jsonl"));
        let dir = base.path().join("junk");

        assert_eq!(
            mark(&dir, &verdict(), "sweep", &ledger, true).unwrap(),
            Outcome::Marked
        );
        assert_eq!(
            mark(&dir, &verdict(), "sweep", &ledger, true).unwrap(),
            Outcome::AlreadyMarked
        );
        assert_eq!(ledger.read_all().unwrap().len(), 1);
    }

    #[test]
    fn unmark_removes_and_records() {
        let base = TempDir::new().unwrap();
        fs::create_dir_all(base.path().join("junk")).unwrap();
        let ledger = Ledger::new(base.path().join("ledger.jsonl"));
        let dir = base.path().join("junk");

        mark(&dir, &verdict(), "sweep", &ledger, true).unwrap();
        assert!(unmark(&dir, &ledger).unwrap());
        assert!(!marker_path(&dir).exists());
        let entries = ledger.read_all().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].source, "unmark");
    }
}
