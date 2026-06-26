//! Installing and removing the root LaunchDaemon.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::config::Config;

/// launchd label / reverse-DNS identifier.
pub const LABEL: &str = "com.zachhandley.spotlightd-be-gone";
/// Where the binary is installed.
pub const BIN_DEST: &str = "/usr/local/bin/spotlightd-be-gone";
/// Where logs are written.
pub const LOG_DIR: &str = "/var/log/spotlightd-be-gone";

fn plist_path() -> PathBuf {
    PathBuf::from(format!("/Library/LaunchDaemons/{LABEL}.plist"))
}

fn require_root() -> Result<()> {
    if !nix::unistd::geteuid().is_root() {
        bail!("this command must run as root; re-run with sudo");
    }
    Ok(())
}

/// Generate the LaunchDaemon plist XML.
#[must_use]
pub fn plist_xml(bin: &str, config: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{bin}</string>
        <string>watch</string>
        <string>--config</string>
        <string>{config}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict>
        <key>SuccessfulExit</key>
        <false/>
    </dict>
    <key>ThrottleInterval</key>
    <integer>10</integer>
    <key>ProcessType</key>
    <string>Background</string>
    <key>StandardOutPath</key>
    <string>{LOG_DIR}/watch.log</string>
    <key>StandardErrorPath</key>
    <string>{LOG_DIR}/watch.err.log</string>
</dict>
</plist>
"#
    )
}

/// Install the binary, default config, log dir, and LaunchDaemon, then load it.
pub fn install(config_path: &Path) -> Result<()> {
    require_root()?;

    // 1. Copy the running binary into place.
    let current = std::env::current_exe().context("locating current executable")?;
    fs::create_dir_all("/usr/local/bin").ok();
    fs::copy(&current, BIN_DEST)
        .with_context(|| format!("copying {} -> {BIN_DEST}", current.display()))?;

    // 2. Ensure runtime directories exist.
    fs::create_dir_all(LOG_DIR).context("creating log dir")?;
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent).context("creating config dir")?;
    }
    fs::create_dir_all("/var/lib/spotlightd-be-gone").context("creating state dir")?;

    // 3. Write a default config if none exists (never clobber a user's).
    if !config_path.exists() {
        let cfg = Config::default();
        fs::write(config_path, cfg.to_toml()?)
            .with_context(|| format!("writing default config {}", config_path.display()))?;
    }

    // 4. Write the plist.
    let plist = plist_path();
    fs::write(&plist, plist_xml(BIN_DEST, &config_path.to_string_lossy()))
        .with_context(|| format!("writing {}", plist.display()))?;

    // 5. Load it (bootstrap; fall back to legacy load).
    load(&plist)?;
    println!("installed and loaded {LABEL}");
    println!("  binary : {BIN_DEST}");
    println!("  config : {}", config_path.display());
    println!("  logs   : {LOG_DIR}/watch.log");
    Ok(())
}

/// Unload and remove the LaunchDaemon (leaves binary, config, and markers).
pub fn uninstall() -> Result<()> {
    require_root()?;
    let plist = plist_path();
    if plist.exists() {
        unload(&plist);
        fs::remove_file(&plist).with_context(|| format!("removing {}", plist.display()))?;
    }
    println!("unloaded and removed {LABEL}");
    println!("(binary, config, and existing markers were left in place)");
    Ok(())
}

fn load(plist: &Path) -> Result<()> {
    let boot = Command::new("launchctl")
        .arg("bootstrap")
        .arg("system")
        .arg(plist)
        .status();
    if matches!(boot, Ok(s) if s.success()) {
        return Ok(());
    }
    let legacy = Command::new("launchctl")
        .arg("load")
        .arg("-w")
        .arg(plist)
        .status()
        .context("launchctl load")?;
    if !legacy.success() {
        bail!("launchctl could not load {}", plist.display());
    }
    Ok(())
}

fn unload(plist: &Path) {
    let _ = Command::new("launchctl")
        .arg("bootout")
        .arg(format!("system/{LABEL}"))
        .status();
    let _ = Command::new("launchctl")
        .arg("unload")
        .arg("-w")
        .arg(plist)
        .status();
}
