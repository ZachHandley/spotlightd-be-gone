//! Daemon/CLI configuration, loaded from a TOML file with sensible defaults.

use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Default location of the config file when installed as a system daemon.
pub const DEFAULT_CONFIG_PATH: &str = "/etc/spotlightd-be-gone/config.toml";
/// Default location of the JSONL ledger.
pub const DEFAULT_LEDGER_PATH: &str = "/var/lib/spotlightd-be-gone/ledger.jsonl";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Roots to sweep and to confine `fs_usage`-driven exclusions to.
    pub roots: Vec<PathBuf>,
    /// If false, only log what would be excluded (monitor-only mode).
    pub auto_apply: bool,
    /// Aggregate Spotlight CPU percent that triggers an `fs_usage` sample.
    pub cpu_threshold: f64,
    /// Seconds between CPU samples in the watch loop.
    pub poll_secs: u64,
    /// How long to run `fs_usage` once a spike is detected.
    pub sample_secs: u64,
    /// How long the spike must persist before sampling (consecutive polls).
    pub sustain_secs: u64,
    /// Seconds between proactive full sweeps.
    pub sweep_interval_secs: u64,
    /// Directories worth excluding (glob patterns).
    pub junk_globs: Vec<String>,
    /// Directories that must never be excluded (glob patterns).
    pub protect_globs: Vec<String>,
    /// Where to record exclusions.
    pub ledger_path: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/Users".into());
        Self {
            roots: vec![PathBuf::from(&home)],
            auto_apply: true,
            cpu_threshold: 40.0,
            poll_secs: 5,
            sample_secs: 3,
            sustain_secs: 5,
            sweep_interval_secs: 6 * 60 * 60,
            junk_globs: default_junk_globs(),
            protect_globs: vec![format!("{home}/Documents/**"), format!("{home}/Desktop/**")],
            ledger_path: PathBuf::from(DEFAULT_LEDGER_PATH),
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

    /// Serialize to a TOML string (used by `install` to write a default config).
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
    fn defaults_have_globs_and_roots() {
        let c = Config::default();
        assert!(!c.roots.is_empty());
        assert!(c.junk_globs.iter().any(|g| g.contains("node_modules")));
        assert!(c.auto_apply);
    }

    #[test]
    fn toml_round_trips() {
        let c = Config::default();
        let text = c.to_toml().unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert!((back.cpu_threshold - c.cpu_threshold).abs() < f64::EPSILON);
        assert_eq!(back.junk_globs, c.junk_globs);
    }
}
