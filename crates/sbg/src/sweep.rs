//! Proactive tree sweep: walk roots, classify each directory, and exclude junk.
//!
//! The walk prunes: once a directory is classified as excludable (or protected)
//! it is not descended into, so the enormous `node_modules`/`target` trees are
//! never walked — only their top directory is touched.

use std::fs;
use std::path::{Path, PathBuf};

use sbg_core::{Rules, Verdict, classify};

/// A directory the sweep decided to act on.
pub struct Hit {
    pub dir: PathBuf,
    pub verdict: Verdict,
}

/// Walk `root` depth-first, returning every directory that should be excluded.
/// Symlinked directories are never followed.
#[must_use]
pub fn collect(root: &Path, rules: &Rules) -> Vec<Hit> {
    let mut stack = vec![root.to_path_buf()];
    let mut hits = Vec::new();

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            // `file_type` on a DirEntry does not follow symlinks, so symlinked
            // directories report as symlinks (not dirs) and are skipped here.
            let Ok(ft) = entry.file_type() else { continue };
            if !ft.is_dir() {
                continue;
            }
            let path = entry.path();
            let verdict = classify(&path, rules);
            match verdict.class {
                c if c.should_noindex() => hits.push(Hit { dir: path, verdict }),
                sbg_core::Classification::Protected => {} // don't act, don't descend
                _ => stack.push(path),                    // ordinary dir: descend
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_finds_and_prunes() {
        // Base on real disk under the crate dir, NOT $TMPDIR: macOS temp lives
        // under /var/folders, which the classifier (correctly) treats as Tmp
        // and would prune before reaching the planted fixtures.
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("sbg-sweep-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        // base/proj/node_modules/deep/more  and base/proj/src
        fs::create_dir_all(base.join("proj/node_modules/deep/more")).unwrap();
        fs::create_dir_all(base.join("proj/src")).unwrap();
        fs::create_dir_all(base.join("proj/target/debug")).unwrap();

        let rules = Rules::new(&["**/node_modules".into(), "**/target".into()], &[]).unwrap();
        let hits = collect(&base, &rules);

        let dirs: Vec<_> = hits.iter().map(|h| h.dir.clone()).collect();
        assert!(dirs.contains(&base.join("proj/node_modules")));
        assert!(dirs.contains(&base.join("proj/target")));
        // pruned: must not descend into node_modules/deep
        assert!(!dirs.iter().any(|d| d.to_string_lossy().contains("deep")));
        // src is ordinary, not a hit
        assert!(!dirs.contains(&base.join("proj/src")));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn protected_not_descended() {
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("sbg-sweep-protect-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("proj/secret/node_modules")).unwrap();
        fs::create_dir_all(base.join("proj/src")).unwrap();

        let rules = Rules::new(&["**/node_modules".into()], &["**/secret/**".into()]).unwrap();
        let hits = collect(&base, &rules);
        assert!(hits.is_empty());

        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn skips_symlink_dirs() {
        use std::os::unix::fs::symlink;

        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("sbg-sweep-symlink-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("real/node_modules")).unwrap();
        fs::create_dir_all(base.join("proj")).unwrap();
        symlink(base.join("real/node_modules"), base.join("proj/link_nm")).unwrap();

        let rules = Rules::new(&["**/node_modules".into()], &[]).unwrap();
        let hits = collect(&base, &rules);
        let paths: Vec<_> = hits
            .iter()
            .map(|h| h.dir.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert!(paths.contains(&"node_modules".to_string()));
        assert!(!paths.iter().any(|p| p == "link_nm"));

        let _ = fs::remove_dir_all(&base);
    }
}
