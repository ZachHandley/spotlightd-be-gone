//! Directory classification.
//!
//! Pure, filesystem-free: given a path and the compiled [`Rules`], decide what
//! kind of directory it is and whether Spotlight should be told to skip it.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::rules::Rules;

/// What a directory is, for the purpose of deciding whether to exclude it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Classification {
    /// Third-party dependencies (`node_modules`, `.venv`, `vendor`, …).
    Dependency,
    /// Build output / artifacts (`target`, `dist`, `build`, `__pycache__`, …).
    Build,
    /// Caches (`.cache`, anything under a `Caches` directory).
    Cache,
    /// Temporary directories (`tmp`, `/var/folders`, …).
    Tmp,
    /// Version-control internals (`.git`).
    Vcs,
    /// Matched a user-configured junk glob but no structural category.
    Configured,
    /// Explicitly protected; must never be excluded.
    Protected,
    /// Nothing matched; leave it alone.
    Unknown,
}

impl Classification {
    /// Whether a directory of this class should get a Spotlight exclusion marker.
    #[must_use]
    pub const fn should_noindex(self) -> bool {
        matches!(
            self,
            Self::Dependency | Self::Build | Self::Cache | Self::Tmp | Self::Vcs | Self::Configured
        )
    }

    /// Lower-case, stable string form (used in logs and the ledger).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dependency => "dependency",
            Self::Build => "build",
            Self::Cache => "cache",
            Self::Tmp => "tmp",
            Self::Vcs => "vcs",
            Self::Configured => "configured",
            Self::Protected => "protected",
            Self::Unknown => "unknown",
        }
    }
}

/// The outcome of classifying a single directory.
#[derive(Debug, Clone)]
pub struct Verdict {
    /// The category assigned.
    pub class: Classification,
    /// Human-readable justification (shown in logs / `--dry-run`).
    pub reason: String,
}

impl Verdict {
    fn new(class: Classification, reason: impl Into<String>) -> Self {
        Self {
            class,
            reason: reason.into(),
        }
    }
}

/// Classify `path` using protect globs first, then structural heuristics, then
/// the user's junk globs as a fallback.
#[must_use]
pub fn classify(path: &Path, rules: &Rules) -> Verdict {
    // Protection always wins.
    if rules.is_protected(path) {
        return Verdict::new(Classification::Protected, "matched a protect glob");
    }

    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();

    // Structural classification by directory basename.
    match name {
        "node_modules" | ".venv" | "venv" | "site-packages" | "vendor" | "Pods"
        | "bower_components" => {
            return Verdict::new(
                Classification::Dependency,
                format!("dependency directory `{name}`"),
            );
        }
        "target" | "dist" | "build" | "out" | ".next" | ".nuxt" | ".turbo" | ".parcel-cache"
        | ".cargo-target" | "DerivedData" | "__pycache__" | ".pytest_cache" | ".mypy_cache"
        | ".gradle" | ".dart_tool" => {
            return Verdict::new(
                Classification::Build,
                format!("build/artifact directory `{name}`"),
            );
        }
        ".cache" => {
            return Verdict::new(Classification::Cache, "cache directory `.cache`");
        }
        ".git" => {
            return Verdict::new(Classification::Vcs, "git internals `.git`");
        }
        _ => {}
    }

    // Path-segment heuristics.
    let full = path.to_string_lossy();
    if full.contains("/Library/Caches/") || full.contains("/Caches/") {
        return Verdict::new(Classification::Cache, "lives under a Caches directory");
    }
    if full.contains("/.git/") {
        return Verdict::new(Classification::Vcs, "lives under a .git directory");
    }
    let lower = name.to_ascii_lowercase();
    if lower == "tmp" || lower == "temp" || full.contains("/var/folders/") {
        return Verdict::new(Classification::Tmp, "temporary directory");
    }

    // Fall back to the user's explicit junk globs.
    if rules.is_junk_glob(path) {
        return Verdict::new(Classification::Configured, "matched a junk glob");
    }

    Verdict::new(Classification::Unknown, "no rule matched")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn rules() -> Rules {
        Rules::new(
            &["**/node_modules".into(), "**/weird-cache".into()],
            &["/Users/zach/Documents/**".into()],
        )
        .unwrap()
    }

    fn verdict(p: &str) -> Verdict {
        classify(&PathBuf::from(p), &rules())
    }

    #[test]
    fn dependencies_are_excluded() {
        let v = verdict("/Users/zach/proj/node_modules");
        assert_eq!(v.class, Classification::Dependency);
        assert!(v.class.should_noindex());
    }

    #[test]
    fn rust_target_is_build() {
        assert_eq!(
            verdict("/Users/zach/proj/target").class,
            Classification::Build
        );
    }

    #[test]
    fn caches_detected_by_path_segment() {
        assert_eq!(
            verdict("/Users/zach/Library/Caches/com.foo/blobs").class,
            Classification::Cache
        );
    }

    #[test]
    fn git_internals_detected() {
        assert_eq!(verdict("/Users/zach/proj/.git").class, Classification::Vcs);
        assert_eq!(
            verdict("/Users/zach/proj/.git/objects").class,
            Classification::Vcs
        );
    }

    #[test]
    fn configured_glob_fallback() {
        let v = verdict("/Users/zach/proj/weird-cache");
        assert_eq!(v.class, Classification::Configured);
        assert!(v.class.should_noindex());
    }

    #[test]
    fn protected_beats_everything() {
        // node_modules under Documents must NOT be excluded.
        let v = verdict("/Users/zach/Documents/proj/node_modules");
        assert_eq!(v.class, Classification::Protected);
        assert!(!v.class.should_noindex());
    }

    #[test]
    fn source_dirs_are_unknown() {
        let v = verdict("/Users/zach/proj/src");
        assert_eq!(v.class, Classification::Unknown);
        assert!(!v.class.should_noindex());
    }

    #[test]
    fn tmp_and_var_folders() {
        assert_eq!(verdict("/Users/zach/proj/tmp").class, Classification::Tmp);
        assert_eq!(verdict("/var/folders/zz/abc/T").class, Classification::Tmp);
    }
}
