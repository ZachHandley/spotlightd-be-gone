//! `spotlightd-be-gone` — exclude junk directories (node_modules, target,
//! caches, …) from macOS Spotlight indexing. User-level; no root required.
#![allow(clippy::doc_markdown)]

mod config;
mod gitignore;
mod install;
mod marker;
mod sweep;

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::Result;
use clap::{Parser, Subcommand};
use sbg_core::{Ledger, RootRegistry, Rules};

use config::Config;
use marker::Outcome;

#[derive(Parser)]
#[command(
    name = "spotlightd-be-gone",
    version,
    about = "Exclude junk directories from macOS Spotlight indexing (no root needed)"
)]
struct Cli {
    /// Path to the TOML config file (default: ~/.config/spotlightd-be-gone/config.toml).
    #[arg(long, global = true)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Sweep the given directories (recursively) and exclude junk. With no
    /// paths, sweeps the remembered roots (or the config defaults). Swept paths
    /// are remembered for `resweep`.
    Sweep {
        /// Directories to sweep. Repeatable.
        paths: Vec<PathBuf>,
        /// Show what would be excluded without writing anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Re-sweep every remembered root (catches newly-created junk dirs).
    Resweep {
        /// Show what would be excluded without writing anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Show Spotlight index status, remembered roots, and exclusion count.
    Status,
    /// List every directory this tool has excluded.
    List,
    /// Remove the exclusion marker from a directory.
    Unmark {
        /// The directory to un-exclude.
        path: PathBuf,
    },
    /// Forget a remembered sweep root (does not remove its markers).
    Forget {
        /// The root to stop re-sweeping.
        path: PathBuf,
    },
    /// Install a user LaunchAgent that runs `resweep` on a schedule (no root).
    Install,
    /// Remove the LaunchAgent.
    Uninstall,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config_path = cli.config.unwrap_or_else(config::default_config_path);
    let cfg = Config::load(&config_path)?;

    match cli.cmd {
        Cmd::Sweep { paths, dry_run } => cmd_sweep(&cfg, paths, dry_run),
        Cmd::Resweep { dry_run } => cmd_resweep(&cfg, dry_run),
        Cmd::Status => cmd_status(&cfg),
        Cmd::List => cmd_list(&cfg),
        Cmd::Unmark { path } => cmd_unmark(&cfg, &path),
        Cmd::Forget { path } => cmd_forget(&cfg, &path),
        Cmd::Install => install::install(&config_path),
        Cmd::Uninstall => install::uninstall(),
    }
}

#[derive(Default)]
struct Stats {
    marked: u32,
    would: u32,
    already: u32,
    failed: u32,
}

/// Walk every root and exclude what it finds, tolerating per-directory errors.
fn run_over(roots: &[PathBuf], rules: &Rules, ledger: &Ledger, apply: bool) -> Stats {
    let mut stats = Stats::default();
    for root in roots {
        for hit in sweep::collect(root, rules) {
            match marker::mark(&hit.dir, &hit.verdict, "sweep", ledger, apply) {
                Ok(Outcome::Marked) => {
                    stats.marked += 1;
                    println!(
                        "excluded  {}  [{}] {}",
                        hit.dir.display(),
                        hit.verdict.class.as_str(),
                        hit.verdict.reason
                    );
                }
                Ok(Outcome::WouldMark) => {
                    stats.would += 1;
                    println!(
                        "would     {}  [{}] {}",
                        hit.dir.display(),
                        hit.verdict.class.as_str(),
                        hit.verdict.reason
                    );
                }
                Ok(Outcome::AlreadyMarked) => stats.already += 1,
                Err(e) => {
                    stats.failed += 1;
                    eprintln!("skip      {}  ({e})", hit.dir.display());
                }
            }
        }
    }
    stats
}

fn report(stats: &Stats, apply: bool) {
    if apply {
        println!(
            "\n{} newly excluded, {} already excluded, {} failed",
            stats.marked, stats.already, stats.failed
        );
    } else {
        println!(
            "\n{} would be excluded, {} already excluded (dry-run)",
            stats.would, stats.already
        );
    }
}

fn cmd_sweep(cfg: &Config, paths: Vec<PathBuf>, dry_run: bool) -> Result<()> {
    let rules = Rules::new(&cfg.junk_globs, &cfg.protect_globs)?;
    let ledger = Ledger::new(&cfg.ledger_path);
    let mut registry = RootRegistry::load(&cfg.roots_path)?;

    // Choose roots: explicit args win; else remembered roots; else config.
    let roots = if !paths.is_empty() {
        paths
            .into_iter()
            .map(|p| canonicalize(&p))
            .collect::<Vec<_>>()
    } else if registry.is_empty() {
        cfg.roots.clone()
    } else {
        registry.list()
    };

    let apply = cfg.auto_apply && !dry_run;
    let stats = run_over(&roots, &rules, &ledger, apply);
    report(&stats, apply);

    // Remember what we actually swept (only when applying for real).
    if apply {
        let mut changed = false;
        for root in &roots {
            changed |= registry.add(root.clone());
        }
        if changed {
            registry.save(&cfg.roots_path)?;
        }
    }
    Ok(())
}

fn cmd_resweep(cfg: &Config, dry_run: bool) -> Result<()> {
    let rules = Rules::new(&cfg.junk_globs, &cfg.protect_globs)?;
    let ledger = Ledger::new(&cfg.ledger_path);
    let registry = RootRegistry::load(&cfg.roots_path)?;

    let roots = if registry.is_empty() {
        println!("no remembered roots; falling back to config defaults");
        cfg.roots.clone()
    } else {
        registry.list()
    };
    println!("resweeping {} root(s)", roots.len());

    let apply = cfg.auto_apply && !dry_run;
    let stats = run_over(&roots, &rules, &ledger, apply);
    report(&stats, apply);
    Ok(())
}

#[allow(clippy::unnecessary_wraps)]
fn cmd_status(cfg: &Config) -> Result<()> {
    println!("Spotlight index status:\n{}", mdutil_status());

    let registry = RootRegistry::load(&cfg.roots_path).unwrap_or_default();
    println!("\nRemembered roots ({}):", registry.list().len());
    for root in registry.list() {
        println!("  {}", root.display());
    }

    let entries = Ledger::new(&cfg.ledger_path).read_all().unwrap_or_default();
    let exclusions = entries.iter().filter(|e| e.source != "unmark").count();
    println!(
        "\n{exclusions} exclusions recorded ({})",
        cfg.ledger_path.display()
    );
    println!("auto_apply = {}", cfg.auto_apply);
    Ok(())
}

fn cmd_list(cfg: &Config) -> Result<()> {
    let entries = Ledger::new(&cfg.ledger_path).read_all()?;
    if entries.is_empty() {
        println!("no exclusions recorded ({})", cfg.ledger_path.display());
        return Ok(());
    }
    for e in &entries {
        let missing = if e.marker.exists() {
            ""
        } else {
            "  (marker missing)"
        };
        println!(
            "{}  [{}]  via {}  — {}{missing}",
            e.path.display(),
            e.class.as_str(),
            e.source,
            e.reason
        );
    }
    Ok(())
}

fn cmd_unmark(cfg: &Config, path: &Path) -> Result<()> {
    let ledger = Ledger::new(&cfg.ledger_path);
    if marker::unmark(path, &ledger)? {
        println!("removed marker from {}", path.display());
    } else {
        println!("no marker at {}", path.display());
    }
    Ok(())
}

fn cmd_forget(cfg: &Config, path: &Path) -> Result<()> {
    let mut registry = RootRegistry::load(&cfg.roots_path)?;
    let target = canonicalize(path);
    if registry.remove(&target) {
        registry.save(&cfg.roots_path)?;
        println!("forgot root {}", target.display());
    } else {
        println!("{} was not a remembered root", target.display());
    }
    Ok(())
}

/// Best-effort canonicalisation; falls back to the path as given.
fn canonicalize(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

fn mdutil_status() -> String {
    Command::new("mdutil")
        .args(["-s", "/"])
        .output()
        .map_or_else(
            |_| "(mdutil unavailable)".into(),
            |o| String::from_utf8_lossy(&o.stdout).trim().to_string(),
        )
}
