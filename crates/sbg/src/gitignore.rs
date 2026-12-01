//! Keep marker files out of `git status` by registering them in the enclosing
//! repository's `.git/info/exclude` (a local, untracked ignore list — we never
//! touch a tracked `.gitignore`).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sbg_core::MARKER_NAME;

/// Find the git repository directory (`.git`) that contains `start`, resolving
/// the `gitdir:` indirection used by worktrees and submodules.
///
/// Returns the actual git directory, or `None` if `start` is not inside a repo.
#[must_use]
pub fn git_dir_for(start: &Path) -> Option<PathBuf> {
    for ancestor in start.ancestors() {
        let dot_git = ancestor.join(".git");
        if dot_git.is_dir() {
            return Some(dot_git);
        }
        if dot_git.is_file() {
            // `.git` file: contains `gitdir: <path>` (absolute or relative).
            let content = fs::read_to_string(&dot_git).ok()?;
            let rel = content.strip_prefix("gitdir:")?.trim();
            let resolved = if Path::new(rel).is_absolute() {
                PathBuf::from(rel)
            } else {
                ancestor.join(rel)
            };
            return Some(resolved);
        }
    }
    None
}

/// Ensure the marker filename is ignored by the repo containing `marked_dir`.
///
/// Returns the path of the `info/exclude` that now covers it, or `None` if
/// `marked_dir` is not inside a git repository.
pub fn ensure_excluded(marked_dir: &Path) -> Result<Option<PathBuf>> {
    let Some(git_dir) = git_dir_for(marked_dir) else {
        return Ok(None);
    };
    let info_dir = git_dir.join("info");
    let exclude = info_dir.join("exclude");

    let existing = fs::read_to_string(&exclude).unwrap_or_default();
    if existing.lines().any(|l| l.trim() == MARKER_NAME) {
        return Ok(Some(exclude)); // already covered
    }

    fs::create_dir_all(&info_dir).with_context(|| format!("creating {}", info_dir.display()))?;
    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str("# added by spotlightd-be-gone\n");
    updated.push_str(MARKER_NAME);
    updated.push('\n');
    fs::write(&exclude, updated).with_context(|| format!("writing {}", exclude.display()))?;
    Ok(Some(exclude))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_repo_and_writes_exclude_once() {
        // Base in $TMPDIR, which is NOT inside any git repo (unlike the crate
        // dir, which lives in spotlightd-be-gone's own repo).
        let base = std::env::temp_dir().join(format!("sbg-git-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let repo = base.join("repo");
        fs::create_dir_all(repo.join(".git/info")).unwrap();
        let nm = repo.join("node_modules");
        fs::create_dir_all(&nm).unwrap();

        // not a repo -> None
        assert!(ensure_excluded(&base).unwrap().is_none());

        // inside repo -> writes exclude
        let ex = ensure_excluded(&nm).unwrap().unwrap();
        let body = fs::read_to_string(&ex).unwrap();
        assert!(body.lines().any(|l| l == MARKER_NAME));

        // idempotent: second call doesn't duplicate
        ensure_excluded(&nm).unwrap();
        let body2 = fs::read_to_string(&ex).unwrap();
        assert_eq!(body2.matches(MARKER_NAME).count(), 1);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn resolves_gitdir_file_indirection() {
        let base = std::env::temp_dir().join(format!("sbg-gitfile-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let real_git = base.join("realgit");
        fs::create_dir_all(real_git.join("info")).unwrap();
        let wt = base.join("worktree");
        fs::create_dir_all(wt.join("target")).unwrap();
        fs::write(wt.join(".git"), format!("gitdir: {}\n", real_git.display())).unwrap();

        let resolved = git_dir_for(&wt.join("target")).unwrap();
        assert_eq!(resolved, real_git);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn ensure_excluded_idempotent() {
        let base = std::env::temp_dir().join(format!("sbg-git-idem-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join(".git/info")).unwrap();
        fs::write(base.join(".git/info/exclude"), "").unwrap();
        let marked = base.join("pkg");

        let p1 = ensure_excluded(&marked).unwrap().expect("exclude path");
        let p2 = ensure_excluded(&marked).unwrap().expect("exclude path");
        assert_eq!(p1, p2);
        let text = fs::read_to_string(p1).unwrap();
        assert_eq!(text.matches(MARKER_NAME).count(), 1);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn ensure_excluded_none_outside_repo() {
        let dir = std::env::temp_dir().join(format!("sbg-nogit-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        assert!(ensure_excluded(&dir).unwrap().is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
