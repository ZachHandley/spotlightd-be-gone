//! User-level configuration, loaded from a TOML file with sensible defaults.
//! Nothing here requires root: state lives under the user's home.

use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// `$HOME`, or `/` if somehow unset.
#[must_use]
pub fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

/// Base directory for persisted state (`$XDG_STATE_HOME` or `~/.local/state`).
#[must_use]
pub fn state_dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map_or_else(|| home().join(".local/state"), PathBuf::from)
        .join("spotlightd-be-gone")
}

/// Default config path (`$XDG_CONFIG_HOME` or `~/.config`).
#[must_use]
pub fn default_config_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map_or_else(|| home().join(".config"), PathBuf::from)
        .join("spotlightd-be-gone/config.toml")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Default roots used when `sweep` is run with no path arguments and no
    /// roots have been remembered yet.
    pub roots: Vec<PathBuf>,
    /// If false, only report what would be excluded (write nothing).
    pub auto_apply: bool,
    /// Interval the scheduled `resweep` `LaunchAgent` runs at (seconds).
    pub sweep_interval_secs: u64,
    /// Directories worth excluding (glob patterns) on top of the structural
    /// heuristics.
    pub junk_globs: Vec<String>,
    /// Directories that must never be excluded (glob patterns). Always win.
    pub protect_globs: Vec<String>,
    /// Append-only JSONL ledger of exclusions.
    pub ledger_path: PathBuf,
    /// JSON registry of remembered sweep roots.
    pub roots_path: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        let home = home();
        let state = state_dir();
        Self {
            roots: vec![home.clone()],
            auto_apply: true,
            sweep_interval_secs: 6 * 60 * 60,
            junk_globs: default_junk_globs(),
            protect_globs: vec![
                format!("{}/Documents/**", home.display()),
                format!("{}/Desktop/**", home.display()),
            ],
            ledger_path: state.join("ledger.jsonl"),
            roots_path: state.join("roots.json"),
        }
    }
}

impl Config {
    /// Load config from `path`. A missing file yields defaults; a present but
    /// malformed file is a hard error.
    pub fn load(path: &std::path::Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading config {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("parsing config {}", path.display()))
    }

    /// Serialize to a TOML string.
    pub fn to_toml(&self) -> Result<String> {
        toml::to_string_pretty(self).context("serializing config")
    }
}

fn default_junk_globs() -> Vec<String> {
    [
        "**/node_modules",
        "**/target",
        "**/.venv",
        "**/__pycache__",
        "**/dist",
        "**/build",
        "**/.next",
        "**/.nuxt",
        "**/.turbo",
        "**/.parcel-cache",
        "**/.cargo-target",
        "**/DerivedData",
        "**/.gradle",
        "**/.dart_tool",
        "**/.pytest_cache",
        "**/.mypy_cache",
        "**/.cache",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_globs_and_user_paths() {
        let c = Config::default();
        assert!(!c.roots.is_empty());
        assert!(c.junk_globs.iter().any(|g| g.contains("node_modules")));
        assert!(c.auto_apply);
        // state paths are under the user's home, never /var or /etc
        assert!(!c.ledger_path.starts_with("/var"));
        assert!(!c.ledger_path.starts_with("/etc"));
    }

    #[test]
    fn toml_round_trips() {
        let c = Config::default();
        let text = c.to_toml().unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back.junk_globs, c.junk_globs);
        assert_eq!(back.sweep_interval_secs, c.sweep_interval_secs);
    }

    #[test]
    fn load_missing_and_invalid() {
        let dir = std::env::temp_dir().join(format!("sbg-cfg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let missing = dir.join("nope.toml");
        let defaults = Config::load(&missing).unwrap();
        assert_eq!(defaults.auto_apply, Config::default().auto_apply);

        let bad = dir.join("bad.toml");
        std::fs::write(&bad, "not = [valid").unwrap();
        assert!(Config::load(&bad).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
