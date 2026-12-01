//! Sweep orchestration: root selection, `run_over`, and command handlers.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyhow::Result;
use sbg_core::{Ledger, RootRegistry, Rules};

use crate::config::Config;
use crate::marker::{self, Outcome};

/// Counts from walking roots and attempting exclusions.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Markers written this run.
    pub marked: u32,
    /// Would write when `apply` is false.
    pub would: u32,
    /// Already had a marker.
    pub already: u32,
    /// Per-directory errors.
    pub failed: u32,
}

impl Stats {
    /// Total directories that would be or were newly excluded this run.
    #[must_use]
    pub const fn new_exclusions(self) -> u32 {
        self.marked + self.would
    }
}

/// Walk every root and exclude what it finds, tolerating per-directory errors.
#[must_use]
pub fn run_over(roots: &[PathBuf], rules: &Rules, ledger: &Ledger, apply: bool) -> Stats {
    let mut stats = Stats::default();
    for root in roots {
        for hit in crate::sweep::collect(root, rules) {
            match marker::mark(&hit.dir, &hit.verdict, "sweep", ledger, apply) {
                Ok(Outcome::Marked) => {
                    stats.marked += 1;
                    let _ = writeln!(
                        io::stdout(),
                        "excluded  {}  [{}] {}",
                        hit.dir.display(),
                        hit.verdict.class.as_str(),
                        hit.verdict.reason
                    );
                }
                Ok(Outcome::WouldMark) => {
                    stats.would += 1;
                    let _ = writeln!(
                        io::stdout(),
                        "would     {}  [{}] {}",
                        hit.dir.display(),
                        hit.verdict.class.as_str(),
                        hit.verdict.reason
                    );
                }
                Ok(Outcome::AlreadyMarked) => stats.already += 1,
                Err(e) => {
                    stats.failed += 1;
                    let _ = writeln!(io::stderr(), "skip      {}  ({e})", hit.dir.display());
                }
            }
        }
    }
    stats
}

fn report(stats: &Stats, apply: bool) {
    if apply {
        let _ = writeln!(
            io::stdout(),
            "\n{} newly excluded, {} already excluded, {} failed",
            stats.marked,
            stats.already,
            stats.failed
        );
    } else {
        let _ = writeln!(
            io::stdout(),
            "\n{} would be excluded, {} already excluded (dry-run)",
            stats.would,
            stats.already
        );
    }
}

/// Resolve sweep roots: explicit paths, else registry, else config defaults.
#[must_use]
pub fn resolve_sweep_roots(
    cfg: &Config,
    paths: &[PathBuf],
    registry: &RootRegistry,
) -> Vec<PathBuf> {
    if !paths.is_empty() {
        paths.iter().map(|p| canonicalize(p)).collect::<Vec<_>>()
    } else if registry.is_empty() {
        cfg.roots.clone()
    } else {
        registry.list()
    }
}

/// Sweep directories and optionally remember roots when applying.
pub fn sweep(cfg: &Config, paths: &[PathBuf], dry_run: bool) -> Result<Stats> {
    let rules = Rules::new(&cfg.junk_globs, &cfg.protect_globs)?;
    let ledger = Ledger::new(&cfg.ledger_path);
    let mut registry = RootRegistry::load(&cfg.roots_path)?;

    let roots = resolve_sweep_roots(cfg, paths, &registry);
    let apply = cfg.auto_apply && !dry_run;
    let stats = run_over(&roots, &rules, &ledger, apply);
    report(&stats, apply);

    if apply {
        let mut changed = false;
        for root in &roots {
            changed |= registry.add(root.clone());
        }
        if changed {
            registry.save(&cfg.roots_path)?;
        }
    }
    Ok(stats)
}

/// Re-sweep every remembered root (or config defaults).
pub fn resweep(cfg: &Config, dry_run: bool) -> Result<Stats> {
    let rules = Rules::new(&cfg.junk_globs, &cfg.protect_globs)?;
    let ledger = Ledger::new(&cfg.ledger_path);
    let registry = RootRegistry::load(&cfg.roots_path)?;

    let roots = if registry.is_empty() {
        let _ = writeln!(
            io::stdout(),
            "no remembered roots; falling back to config defaults"
        );
        cfg.roots.clone()
    } else {
        registry.list()
    };
    let _ = writeln!(io::stdout(), "resweeping {} root(s)", roots.len());

    let apply = cfg.auto_apply && !dry_run;
    let stats = run_over(&roots, &rules, &ledger, apply);
    report(&stats, apply);
    Ok(stats)
}

/// Snapshot for status output (no mdutil).
#[derive(Debug)]
pub struct StatusSnapshot {
    pub remembered_roots: Vec<PathBuf>,
    pub exclusions_recorded: usize,
    pub auto_apply: bool,
    pub ledger_path: PathBuf,
}

/// Count remembered roots and ledger exclusions (excludes unmark rows).
pub fn status_snapshot(cfg: &Config) -> Result<StatusSnapshot> {
    let registry = RootRegistry::load(&cfg.roots_path).unwrap_or_default();
    let entries = Ledger::new(&cfg.ledger_path).read_all().unwrap_or_default();
    let exclusions = entries.iter().filter(|e| e.source != "unmark").count();
    Ok(StatusSnapshot {
        remembered_roots: registry.list(),
        exclusions_recorded: exclusions,
        auto_apply: cfg.auto_apply,
        ledger_path: cfg.ledger_path.clone(),
    })
}

/// List ledger entries.
pub fn list_exclusions(cfg: &Config) -> Result<Vec<sbg_core::LedgerEntry>> {
    Ledger::new(&cfg.ledger_path).read_all()
}

/// Remove marker at `path`.
pub fn unmark_path(cfg: &Config, path: &Path) -> Result<bool> {
    let ledger = Ledger::new(&cfg.ledger_path);
    marker::unmark(path, &ledger)
}

/// Forget a remembered root.
pub fn forget_root(cfg: &Config, path: &Path) -> Result<bool> {
    let mut registry = RootRegistry::load(&cfg.roots_path)?;
    let target = canonicalize(path);
    if registry.remove(&target) {
        registry.save(&cfg.roots_path)?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Best-effort canonicalisation; falls back to the path as given.
#[must_use]
pub fn canonicalize(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    use sbg_core::Rules;

    use crate::config::Config;

    fn tree_fixture(label: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("{label}-{}", std::process::id()))
    }

    fn isolated_config(state: &Path, sweep_root: &Path) -> Config {
        Config {
            roots: vec![sweep_root.to_path_buf()],
            auto_apply: true,
            sweep_interval_secs: 3600,
            junk_globs: vec!["**/node_modules".into(), "**/target".into()],
            protect_globs: vec![],
            ledger_path: state.join("ledger.jsonl"),
            roots_path: state.join("roots.json"),
        }
    }

    #[test]
    fn dry_run_increments_would_not_marked() {
        let tree = tree_fixture("sbg-orch-dry");
        let state_home = tree_fixture("sbg-orch-dry-state");
        let _ = fs::remove_dir_all(&tree);
        let _ = fs::remove_dir_all(&state_home);
        fs::create_dir_all(state_home.join("state")).unwrap();
        fs::create_dir_all(tree.join("proj/node_modules")).unwrap();
        let state_dir = state_home.join("state");
        let cfg = isolated_config(&state_dir, &tree);
        let rules = Rules::new(&cfg.junk_globs, &cfg.protect_globs).unwrap();
        let ldb = Ledger::new(&cfg.ledger_path);

        let stats = run_over(std::slice::from_ref(&tree), &rules, &ldb, false);
        assert!(stats.would > 0);
        assert_eq!(stats.marked, 0);
        assert!(
            !tree
                .join("proj/node_modules/.metadata_never_index")
                .exists()
        );

        let _ = fs::remove_dir_all(&tree);
        let _ = fs::remove_dir_all(&state_home);
    }

    #[test]
    fn apply_writes_marker_and_registry() {
        let tree = tree_fixture("sbg-orch-apply");
        let state_home = tree_fixture("sbg-orch-apply-state");
        let _ = fs::remove_dir_all(&tree);
        let _ = fs::remove_dir_all(&state_home);
        fs::create_dir_all(state_home.join("state")).unwrap();
        fs::create_dir_all(tree.join("proj/node_modules")).unwrap();
        let state_dir = state_home.join("state");
        let cfg = isolated_config(&state_dir, &tree);

        let stats = sweep(&cfg, std::slice::from_ref(&tree), false).unwrap();
        assert!(stats.marked > 0);
        assert!(
            tree.join("proj/node_modules/.metadata_never_index")
                .exists()
        );

        let reg = RootRegistry::load(&cfg.roots_path).unwrap();
        assert!(!reg.is_empty());

        let _ = fs::remove_dir_all(&tree);
        let _ = fs::remove_dir_all(&state_home);
    }
}
