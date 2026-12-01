//! Registry of remembered sweep roots.
//!
//! Persisted as JSON so `resweep` can re-walk them later. Paths are normalised:
//! de-duplicated, sorted, and any root nested inside another is dropped so we
//! never walk the same tree twice.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// The persisted set of sweep roots.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct RootRegistry {
    roots: BTreeSet<PathBuf>,
}

impl RootRegistry {
    /// Load the registry from `path`; a missing file yields an empty registry.
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)
            .with_context(|| format!("reading roots {}", path.display()))?;
        if text.trim().is_empty() {
            return Ok(Self::default());
        }
        serde_json::from_str(&text).with_context(|| format!("parsing roots {}", path.display()))
    }

    /// Persist the registry to `path`, creating parent directories.
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("creating state dir {}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(self).context("serializing roots")?;
        fs::write(path, text).with_context(|| format!("writing roots {}", path.display()))
    }

    /// Add `root`, then collapse so no remembered root is nested inside another.
    /// Returns true if the set changed.
    pub fn add(&mut self, root: impl Into<PathBuf>) -> bool {
        let root = root.into();
        let before = self.roots.clone();
        self.roots.insert(root);
        self.normalise();
        self.roots != before
    }

    /// Remove `root` if present. Returns true if it was there.
    pub fn remove(&mut self, root: &Path) -> bool {
        self.roots.remove(root)
    }

    /// The remembered roots, outermost-first.
    #[must_use]
    pub fn list(&self) -> Vec<PathBuf> {
        self.roots.iter().cloned().collect()
    }

    /// Whether the registry has no roots.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Drop any root that is a descendant of another remembered root.
    fn normalise(&mut self) {
        let all: Vec<PathBuf> = self.roots.iter().cloned().collect();
        self.roots.retain(|candidate| {
            !all.iter()
                .any(|other| other != candidate && candidate.starts_with(other))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_dedups_nested_roots() {
        let mut r = RootRegistry::default();
        assert!(r.add("/Users/z/code"));
        // a nested path is absorbed, not stored separately
        assert!(!r.add("/Users/z/code/proj"));
        assert_eq!(r.list(), vec![PathBuf::from("/Users/z/code")]);
        // an outer path replaces a previously-stored inner one
        assert!(r.add("/Users/z"));
        assert_eq!(r.list(), vec![PathBuf::from("/Users/z")]);
    }

    #[test]
    fn save_load_round_trip() {
        let dir = std::env::temp_dir().join(format!("sbg-roots-{}", std::process::id()));
        let path = dir.join("roots.json");
        let _ = fs::remove_dir_all(&dir);

        let mut r = RootRegistry::default();
        r.add("/a/b");
        r.add("/c");
        r.save(&path).unwrap();

        let back = RootRegistry::load(&path).unwrap();
        assert_eq!(
            back.list(),
            vec![PathBuf::from("/a/b"), PathBuf::from("/c")]
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn remove_works() {
        let mut r = RootRegistry::default();
        r.add("/a");
        assert!(r.remove(Path::new("/a")));
        assert!(r.is_empty());
    }

    #[test]
    fn load_empty_file() {
        let dir = std::env::temp_dir().join(format!("sbg-roots-empty-{}", std::process::id()));
        let path = dir.join("roots.json");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "   \n").unwrap();

        let r = RootRegistry::load(&path).unwrap();
        assert!(r.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
