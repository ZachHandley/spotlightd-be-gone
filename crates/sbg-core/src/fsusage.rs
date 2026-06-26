//! Parsing of `fs_usage` output and reduction to actionable directories.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::classify::classify;
use crate::rules::Rules;

/// Extract the absolute path argument from a single `fs_usage` line.
///
/// `fs_usage` columns are separated by runs of two or more spaces, and the
/// path argument is the first token beginning with `/`. We take from that
/// slash up to the next column boundary, which tolerates single spaces inside
/// a path while still stopping before the trailing elapsed-time / process
/// columns.
#[must_use]
pub fn extract_path(line: &str) -> Option<PathBuf> {
    let slash = line.find(" /").map(|i| i + 1)?;
    let rest = &line[slash..];
    let end = rest.find("  ").unwrap_or(rest.len());
    let candidate = rest[..end].trim_end();
    if candidate.len() < 2 {
        return None;
    }
    Some(PathBuf::from(candidate))
}

/// Walk up from `path` and return the nearest ancestor that should be excluded,
/// stopping early if a protected ancestor is encountered.
#[must_use]
pub fn actionable_ancestor(path: &Path, rules: &Rules) -> Option<PathBuf> {
    for ancestor in path.ancestors() {
        // Skip the filesystem root and empty components.
        if ancestor.parent().is_none() {
            break;
        }
        let verdict = classify(ancestor, rules);
        if verdict.class.should_noindex() {
            return Some(ancestor.to_path_buf());
        }
        if matches!(verdict.class, crate::Classification::Protected) {
            return None;
        }
    }
    None
}

/// Given many `fs_usage` lines, return the set of directories that should be
/// excluded, each with a hit count, sorted hottest-first.
#[must_use]
pub fn tally_hot_dirs(lines: &[String], rules: &Rules) -> Vec<(PathBuf, usize)> {
    let mut counts: HashMap<PathBuf, usize> = HashMap::new();
    for line in lines {
        if let Some(path) = extract_path(line)
            && let Some(dir) = actionable_ancestor(&path, rules)
        {
            *counts.entry(dir).or_insert(0) += 1;
        }
    }
    let mut out: Vec<(PathBuf, usize)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules::new(
            &["**/node_modules".into()],
            &["/Users/zach/Documents/**".into()],
        )
        .unwrap()
    }

    #[test]
    fn extracts_simple_path() {
        let line = "12:00:00.123456  stat64            /Users/zach/p/node_modules/x/y.js   0.000034 mdworker_shared.99";
        assert_eq!(
            extract_path(line),
            Some(PathBuf::from("/Users/zach/p/node_modules/x/y.js"))
        );
    }

    #[test]
    fn ignores_lines_without_path() {
        assert_eq!(
            extract_path("12:00:00.1  some_event   0.0001 mds_stores.1"),
            None
        );
    }

    #[test]
    fn ancestor_resolves_to_node_modules() {
        let p = PathBuf::from("/Users/zach/p/node_modules/lodash/index.js");
        assert_eq!(
            actionable_ancestor(&p, &rules()),
            Some(PathBuf::from("/Users/zach/p/node_modules"))
        );
    }

    #[test]
    fn protected_subtree_yields_nothing() {
        let p = PathBuf::from("/Users/zach/Documents/p/node_modules/x.js");
        assert_eq!(actionable_ancestor(&p, &rules()), None);
    }

    #[test]
    fn tally_groups_and_sorts() {
        let lines = vec![
            "00:00:00.1 stat64 /Users/zach/a/node_modules/x   0.1 mdworker.1".to_string(),
            "00:00:00.2 stat64 /Users/zach/a/node_modules/y   0.1 mdworker.1".to_string(),
            "00:00:00.3 stat64 /Users/zach/b/target/z   0.1 mdworker.1".to_string(),
        ];
        let r = Rules::new(&["**/node_modules".into(), "**/target".into()], &[]).unwrap();
        let hot = tally_hot_dirs(&lines, &r);
        assert_eq!(hot[0], (PathBuf::from("/Users/zach/a/node_modules"), 2));
        assert_eq!(hot[1], (PathBuf::from("/Users/zach/b/target"), 1));
    }
}
