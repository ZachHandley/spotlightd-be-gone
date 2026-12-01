#![cfg(target_os = "macos")]

mod support;

use assert_cmd::Command as AssertCommand;
use predicates::prelude::*;
use std::fs;

#[test]
fn cli_help_succeeds() {
    AssertCommand::cargo_bin("spotlightd-be-gone")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("sweep"));
}

#[test]
fn cli_sweep_dry_run_fixture() {
    let base = support::fixture_tree("sbg-e2e-cli");
    support::plant_node_modules(&base);
    let state = base.join("state");
    fs::create_dir_all(&state).unwrap();
    let cfg = support::isolated_config(&state, &base);
    let cfg_path = state.join("config.toml");
    support::write_config_file(&cfg, &cfg_path);

    AssertCommand::cargo_bin("spotlightd-be-gone")
        .unwrap()
        .args([
            "--config",
            cfg_path.to_str().unwrap(),
            "sweep",
            "--dry-run",
            base.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("would"));

    let _ = fs::remove_dir_all(&base);
}
