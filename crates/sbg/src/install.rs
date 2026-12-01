//! Installing and removing the user-level `resweep` `LaunchAgent` (no root).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::config::{self, Config};

/// launchd label / reverse-DNS identifier.
pub const LABEL: &str = "com.zachhandley.spotlightd-be-gone";

fn bin_dest() -> PathBuf {
    config::home().join(".local/bin/spotlightd-be-gone")
}

fn agent_plist_path() -> PathBuf {
    config::home().join(format!("Library/LaunchAgents/{LABEL}.plist"))
}

fn log_path() -> PathBuf {
    config::state_dir().join("resweep.log")
}

/// Generate the `LaunchAgent` plist XML.
#[must_use]
pub fn plist_xml(bin: &str, config_path: &str, interval_secs: u64, log: &str) -> String {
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
        <string>resweep</string>
        <string>--config</string>
        <string>{config_path}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>StartInterval</key>
    <integer>{interval_secs}</integer>
    <key>ProcessType</key>
    <string>Background</string>
    <key>LowPriorityIO</key>
    <true/>
    <key>StandardOutPath</key>
    <string>{log}</string>
    <key>StandardErrorPath</key>
    <string>{log}</string>
</dict>
</plist>
"#
    )
}

/// Install the binary into `~/.local/bin`, write a default config if absent,
/// install the `LaunchAgent`, and load it. All user-level — no sudo.
pub fn install(config_path: &Path) -> Result<()> {
    let cfg = Config::load(config_path)?;

    // 1. Copy the running binary into ~/.local/bin.
    let current = std::env::current_exe().context("locating current executable")?;
    let dest = bin_dest();
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).context("creating ~/.local/bin")?;
    }
    // Skip the self-copy if we're already running from the destination.
    if current != dest {
        fs::copy(&current, &dest)
            .with_context(|| format!("copying {} -> {}", current.display(), dest.display()))?;
    }

    // 2. Ensure state + log + config dirs exist.
    fs::create_dir_all(config::state_dir()).context("creating state dir")?;
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent).context("creating config dir")?;
    }

    // 3. Write a default config if none exists (never clobber a user's).
    if !config_path.exists() {
        fs::write(config_path, Config::default().to_toml()?)
            .with_context(|| format!("writing default config {}", config_path.display()))?;
    }

    // 4. Write the LaunchAgent plist.
    let plist = agent_plist_path();
    if let Some(parent) = plist.parent() {
        fs::create_dir_all(parent).context("creating LaunchAgents dir")?;
    }
    fs::write(
        &plist,
        plist_xml(
            &dest.to_string_lossy(),
            &config_path.to_string_lossy(),
            cfg.sweep_interval_secs,
            &log_path().to_string_lossy(),
        ),
    )
    .with_context(|| format!("writing {}", plist.display()))?;

    // 5. Load it.
    load(&plist)?;

    println!("installed and loaded {LABEL} (user agent — no root)");
    println!("  binary  : {}", dest.display());
    println!("  config  : {}", config_path.display());
    println!("  log     : {}", log_path().display());
    println!(
        "  resweep : every {}h via launchd",
        cfg.sweep_interval_secs / 3600
    );
    Ok(())
}

/// Unload and remove the `LaunchAgent` (leaves the binary, config, and markers).
pub fn uninstall() -> Result<()> {
    let plist = agent_plist_path();
    if plist.exists() {
        unload(&plist);
        fs::remove_file(&plist).with_context(|| format!("removing {}", plist.display()))?;
    }
    println!("unloaded and removed {LABEL}");
    println!("(binary, config, and existing markers were left in place)");
    Ok(())
}

fn current_uid() -> Option<String> {
    let out = Command::new("id").arg("-u").output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn load(plist: &Path) -> Result<()> {
    if let Some(uid) = current_uid() {
        let boot = Command::new("launchctl")
            .arg("bootstrap")
            .arg(format!("gui/{uid}"))
            .arg(plist)
            .status();
        if matches!(boot, Ok(s) if s.success()) {
            return Ok(());
        }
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
    if let Some(uid) = current_uid() {
        let _ = Command::new("launchctl")
            .arg("bootout")
            .arg(format!("gui/{uid}/{LABEL}"))
            .status();
    }
    let _ = Command::new("launchctl")
        .arg("unload")
        .arg("-w")
        .arg(plist)
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plist_xml_includes_resweep_and_interval() {
        let xml = plist_xml("/bin/sbg", "/cfg.toml", 7200, "/log.txt");
        assert!(xml.contains("resweep"));
        assert!(xml.contains("--config"));
        assert!(xml.contains("<integer>7200</integer>"));
        assert!(xml.contains(LABEL));
    }
}
