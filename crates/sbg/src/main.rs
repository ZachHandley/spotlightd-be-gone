//! `spotlightd-be-gone` — watch macOS Spotlight and exclude junk directories
//! (node_modules, target, caches, …) from indexing.
#![allow(clippy::doc_markdown)]

mod config;
mod install;
mod marker;
mod spotlight;
mod sweep;
mod watch;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use clap::{Parser, Subcommand};
use sbg_core::{Ledger, Rules};
use tracing_subscriber::EnvFilter;

use config::{Config, DEFAULT_CONFIG_PATH};
use marker::Outcome;

#[derive(Parser)]
#[command(
    name = "spotlightd-be-gone",
    version,
    about = "Watch macOS Spotlight and exclude junk directories from indexing"
)]
struct Cli {
    /// Path to the TOML config file.
    #[arg(long, global = true, default_value = DEFAULT_CONFIG_PATH)]
    config: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run the watch daemon: sample Spotlight and exclude hot junk dirs.
    Watch,
    /// One-shot sweep of configured roots.
    Sweep {
        /// Show what would be excluded without writing any markers.
        #[arg(long)]
        dry_run: bool,
        /// Override the roots to sweep (repeatable; defaults to config).
        #[arg(long = "root")]
        roots: Vec<PathBuf>,
    },
    /// Show Spotlight index status, a live CPU sample, and marker count.
    Status,
    /// List every directory this tool has excluded.
    List,
    /// Remove the exclusion marker from a directory.
    Unmark {
        /// The directory to un-exclude.
        path: PathBuf,
    },
    /// Install the root LaunchDaemon (requires sudo).
    Install,
    /// Remove the root LaunchDaemon (requires sudo).
    Uninstall,
}

fn main() -> Result<()> {
    init_tracing();
    let cli = Cli::parse();
    let cfg = Config::load(&cli.config)?;

    match cli.cmd {
        Cmd::Watch => watch::run(&cfg),
        Cmd::Sweep { dry_run, roots } => cmd_sweep(&cfg, dry_run, roots),
        Cmd::Status => cmd_status(&cfg),
        Cmd::List => cmd_list(&cfg),
        Cmd::Unmark { path } => cmd_unmark(&cfg, &path),
        Cmd::Install => install::install(&cli.config),
        Cmd::Uninstall => install::uninstall(),
    }
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}

fn cmd_sweep(cfg: &Config, dry_run: bool, roots_override: Vec<PathBuf>) -> Result<()> {
    let rules = Rules::new(&cfg.junk_globs, &cfg.protect_globs)?;
    let ledger = Ledger::new(&cfg.ledger_path);
    let roots = if roots_override.is_empty() {
        cfg.roots.clone()
    } else {
        roots_override
    };
    let apply = cfg.auto_apply && !dry_run;

    let (mut marked, mut would, mut already) = (0u32, 0u32, 0u32);
    for root in &roots {
        for hit in sweep::collect(root, &rules) {
            match marker::mark(&hit.dir, &hit.verdict, "sweep", &ledger, apply)? {
                Outcome::Marked => {
                    marked += 1;
                    println!(
                        "excluded  {}  [{}] {}",
                        hit.dir.display(),
                        hit.verdict.class.as_str(),
                        hit.verdict.reason
                    );
                }
                Outcome::WouldMark => {
                    would += 1;
                    println!(
                        "would     {}  [{}] {}",
                        hit.dir.display(),
                        hit.verdict.class.as_str(),
                        hit.verdict.reason
                    );
                }
                Outcome::AlreadyMarked => already += 1,
            }
        }
    }

    if apply {
        println!("\n{marked} newly excluded, {already} already excluded");
    } else {
        println!("\n{would} would be excluded, {already} already excluded (dry-run)");
    }
    Ok(())
}

#[allow(clippy::unnecessary_wraps)]
fn cmd_status(cfg: &Config) -> Result<()> {
    println!("Spotlight index status:\n{}", spotlight::mdutil_status());

    let sample = spotlight::sample(Duration::from_secs(1));
    let total: f64 = sample.iter().map(|p| p.cpu_percent).sum();
    println!(
        "\nSpotlight CPU (1s sample): {total:.1}% across {} process(es)",
        sample.len()
    );
    for proc in sample.iter().take(6) {
        println!(
            "  {:>6.1}%  {} (pid {})",
            proc.cpu_percent, proc.name, proc.pid
        );
    }

    let ledger = Ledger::new(&cfg.ledger_path);
    let entries = ledger.read_all().unwrap_or_default();
    let exclusions = entries.iter().filter(|e| e.source != "unmark").count();
    println!(
        "\nLedger: {} ({exclusions} exclusion events)",
        ledger.path().display()
    );
    println!(
        "auto_apply = {}, cpu_threshold = {}%",
        cfg.auto_apply, cfg.cpu_threshold
    );
    Ok(())
}

fn cmd_list(cfg: &Config) -> Result<()> {
    let ledger = Ledger::new(&cfg.ledger_path);
    let entries = ledger.read_all()?;
    if entries.is_empty() {
        println!("no exclusions recorded ({})", ledger.path().display());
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

fn cmd_unmark(cfg: &Config, path: &std::path::Path) -> Result<()> {
    let ledger = Ledger::new(&cfg.ledger_path);
    if marker::unmark(path, &ledger)? {
        println!("removed marker from {}", path.display());
    } else {
        println!("no marker at {}", path.display());
    }
    Ok(())
}
