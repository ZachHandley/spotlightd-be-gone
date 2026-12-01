//! Append-only JSONL ledger of every exclusion the tool has performed.

use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::classify::Classification;

/// One recorded exclusion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    /// The directory that was excluded.
    pub path: PathBuf,
    /// The marker file that was created inside it.
    pub marker: PathBuf,
    /// How the directory was classified.
    pub class: Classification,
    /// Why it was excluded.
    pub reason: String,
    /// Unix timestamp (seconds) when the marker was written.
    pub ts_unix: u64,
    /// What produced the entry: `"sweep"` or `"watch"`.
    pub source: String,
}

/// A JSONL ledger backed by a single file.
pub struct Ledger {
    path: PathBuf,
}

impl Ledger {
    /// Create a handle to the ledger at `path` (the file need not exist yet).
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Append one entry, creating the parent directory and file if needed.
    pub fn append(&self, entry: &LedgerEntry) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("creating ledger dir {}", parent.display()))?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .with_context(|| format!("opening ledger {}", self.path.display()))?;
        let line = serde_json::to_string(entry).context("serializing ledger entry")?;
        writeln!(file, "{line}").context("writing ledger entry")?;
        Ok(())
    }

    /// Read every entry. Returns an empty vector if the ledger does not exist.
    pub fn read_all(&self) -> Result<Vec<LedgerEntry>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let file = File::open(&self.path)
            .with_context(|| format!("opening ledger {}", self.path.display()))?;
        let mut entries = Vec::new();
        for line in BufReader::new(file).lines() {
            let line = line.context("reading ledger line")?;
            if line.trim().is_empty() {
                continue;
            }
            // Tolerate a single corrupt line rather than failing the whole read.
            if let Ok(entry) = serde_json::from_str::<LedgerEntry>(&line) {
                entries.push(entry);
            }
        }
        Ok(entries)
    }

    /// True if `dir` already appears in the ledger.
    pub fn contains(&self, dir: &Path) -> Result<bool> {
        Ok(self.read_all()?.iter().any(|e| e.path == dir))
    }

    /// The ledger's path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(path: &str) -> LedgerEntry {
        LedgerEntry {
            path: PathBuf::from(path),
            marker: PathBuf::from(format!("{path}/.metadata_never_index")),
            class: Classification::Dependency,
            reason: "test".into(),
            ts_unix: 1_700_000_000,
            source: "sweep".into(),
        }
    }

    #[test]
    fn round_trip_append_and_read() {
        let dir = std::env::temp_dir().join(format!("sbg-ledger-{}", std::process::id()));
        let path = dir.join("ledger.jsonl");
        let _ = fs::remove_dir_all(&dir);
        let ledger = Ledger::new(&path);

        assert!(ledger.read_all().unwrap().is_empty());
        ledger.append(&entry("/a/node_modules")).unwrap();
        ledger.append(&entry("/b/target")).unwrap();

        let all = ledger.read_all().unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].path, PathBuf::from("/a/node_modules"));
        assert!(ledger.contains(&PathBuf::from("/b/target")).unwrap());
        assert!(!ledger.contains(&PathBuf::from("/c/dist")).unwrap());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn skips_corrupt_line_and_blanks() {
        let dir = std::env::temp_dir().join(format!("sbg-ledger-corrupt-{}", std::process::id()));
        let path = dir.join("ledger.jsonl");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            &path,
            "{\"path\":\"/a\",\"marker\":\"/a/m\",\"class\":\"dependency\",\"reason\":\"r\",\"ts_unix\":1,\"source\":\"sweep\"}\n\nNOT JSON\n{\"path\":\"/b\",\"marker\":\"/b/m\",\"class\":\"build\",\"reason\":\"r\",\"ts_unix\":2,\"source\":\"sweep\"}\n",
        )
        .unwrap();

        let ledger = Ledger::new(&path);
        let all = ledger.read_all().unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].path, PathBuf::from("/a"));
        assert_eq!(all[1].path, PathBuf::from("/b"));

        let _ = fs::remove_dir_all(&dir);
    }
}
