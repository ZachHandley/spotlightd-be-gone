//! `spotlightd-be-gone` — exclude junk directories (node_modules, target,
//! caches, …) from macOS Spotlight indexing. User-level; no root required.
#![allow(clippy::doc_markdown)]

use std::path::PathBuf;
use std::process::Command;

use anyhow::Result;
use clap::{Parser, Subcommand};
use spotlightd_be_gone::{config, config::Config, install, orchestration};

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
        Cmd::Sweep { paths, dry_run } => {
            orchestration::sweep(&cfg, &paths, dry_run)?;
        }
        Cmd::Resweep { dry_run } => {
            orchestration::resweep(&cfg, dry_run)?;
        }
        Cmd::Status => cmd_status(&cfg)?,
        Cmd::List => cmd_list(&cfg)?,
        Cmd::Unmark { path } => cmd_unmark(&cfg, &path)?,
        Cmd::Forget { path } => cmd_forget(&cfg, &path)?,
        Cmd::Install => install::install(&config_path)?,
        Cmd::Uninstall => install::uninstall()?,
    }
    Ok(())
}

fn cmd_status(cfg: &Config) -> Result<()> {
    println!("Spotlight index status:\n{}", mdutil_status());

    let snap = orchestration::status_snapshot(cfg)?;
    println!("\nRemembered roots ({}):", snap.remembered_roots.len());
    for root in &snap.remembered_roots {
        println!("  {}", root.display());
    }

    println!(
        "\n{} exclusions recorded ({})",
        snap.exclusions_recorded,
        snap.ledger_path.display()
    );
    println!("auto_apply = {}", snap.auto_apply);
    Ok(())
}

fn cmd_list(cfg: &Config) -> Result<()> {
    let entries = orchestration::list_exclusions(cfg)?;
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

fn cmd_unmark(cfg: &Config, path: &std::path::Path) -> Result<()> {
    if orchestration::unmark_path(cfg, path)? {
        println!("removed marker from {}", path.display());
    } else {
        println!("no marker at {}", path.display());
    }
    Ok(())
}

fn cmd_forget(cfg: &Config, path: &std::path::Path) -> Result<()> {
    if orchestration::forget_root(cfg, path)? {
        println!("forgot root {}", path.display());
    } else {
        println!("{} was not a remembered root", path.display());
    }
    Ok(())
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
