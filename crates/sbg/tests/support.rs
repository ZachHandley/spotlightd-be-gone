#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use spotlightd_be_gone::config::Config;

#[must_use]
pub fn fixture_tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    base
}

pub fn plant_node_modules(base: &Path) {
    fs::create_dir_all(base.join("proj/node_modules")).unwrap();
}

#[must_use]
pub fn isolated_config(dir: &Path, sweep_root: &Path) -> Config {
    Config {
        roots: vec![sweep_root.to_path_buf()],
        auto_apply: true,
        sweep_interval_secs: 3600,
        junk_globs: vec!["**/node_modules".into(), "**/target".into()],
        protect_globs: vec![],
        ledger_path: dir.join("ledger.jsonl"),
        roots_path: dir.join("roots.json"),
    }
}

pub fn write_config_file(cfg: &Config, path: &Path) {
    fs::write(path, cfg.to_toml().unwrap()).unwrap();
}
