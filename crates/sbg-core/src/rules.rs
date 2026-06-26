//! Glob rule sets compiled once and matched against directory paths.

use std::path::Path;

use anyhow::{Context, Result};
use globset::{Glob, GlobSet, GlobSetBuilder};

/// Compiled glob sets: `junk` are directories worth excluding, `protect` are
/// directories that must never be touched even if they match a junk glob.
pub struct Rules {
    junk: GlobSet,
    protect: GlobSet,
}

impl Rules {
    /// Compile both glob sets from raw pattern strings.
    pub fn new(junk_globs: &[String], protect_globs: &[String]) -> Result<Self> {
        Ok(Self {
            junk: build(junk_globs).context("building junk globs")?,
            protect: build(protect_globs).context("building protect globs")?,
        })
    }

    /// True if `path` matches a protect glob (never exclude these).
    #[must_use]
    pub fn is_protected(&self, path: &Path) -> bool {
        self.protect.is_match(path)
    }

    /// True if `path` matches a user-configured junk glob.
    #[must_use]
    pub fn is_junk_glob(&self, path: &Path) -> bool {
        self.junk.is_match(path)
    }
}

fn build(patterns: &[String]) -> Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for pat in patterns {
        let glob = Glob::new(pat).with_context(|| format!("invalid glob: {pat}"))?;
        builder.add(glob);
    }
    builder.build().context("compiling glob set")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn rules() -> Rules {
        Rules::new(
            &["**/node_modules".into(), "**/target".into()],
            &["/Users/zach/Documents/**".into()],
        )
        .unwrap()
    }

    #[test]
    fn junk_glob_matches() {
        let r = rules();
        assert!(r.is_junk_glob(&PathBuf::from("/Users/zach/p/node_modules")));
        assert!(r.is_junk_glob(&PathBuf::from("/a/b/c/target")));
        assert!(!r.is_junk_glob(&PathBuf::from("/Users/zach/p/src")));
    }

    #[test]
    fn protect_glob_matches() {
        let r = rules();
        assert!(r.is_protected(&PathBuf::from("/Users/zach/Documents/work/node_modules")));
        assert!(!r.is_protected(&PathBuf::from("/Users/zach/code/node_modules")));
    }

    #[test]
    fn invalid_glob_errors() {
        assert!(Rules::new(&["[".into()], &[]).is_err());
    }
}
