mod support;

use std::fs;

use sbg_core::{Ledger, MARKER_NAME};
use spotlightd_be_gone::orchestration;

#[test]
fn dry_run_leaves_disk_clean() {
    let base = support::fixture_tree("sbg-comp-dry");
    support::plant_node_modules(&base);
    let state_dir = base.join("state");
    fs::create_dir_all(&state_dir).unwrap();
    let cfg = support::isolated_config(&state_dir, &base);

    let stats = orchestration::sweep(&cfg, std::slice::from_ref(&base), true).unwrap();
    assert!(stats.would > 0);
    assert_eq!(stats.marked, 0);
    assert!(!base.join("proj/node_modules").join(MARKER_NAME).exists());
    assert!(Ledger::new(&cfg.ledger_path).read_all().unwrap().is_empty());

    let _ = std::fs::remove_dir_all(&base);
}
