mod support;

use sbg_core::{Ledger, MARKER_NAME, RootRegistry};
use spotlightd_be_gone::orchestration;

#[test]
fn apply_writes_markers_ledger_and_roots() {
    let base = support::fixture_tree("sbg-comp-apply");
    support::plant_node_modules(&base);
    let state_dir = base.join("state");
    std::fs::create_dir_all(&state_dir).unwrap();
    let cfg = support::isolated_config(&state_dir, &base);

    let stats = orchestration::sweep(&cfg, std::slice::from_ref(&base), false).unwrap();
    assert!(stats.marked > 0);
    assert!(base.join("proj/node_modules").join(MARKER_NAME).exists());
    assert!(!Ledger::new(&cfg.ledger_path).read_all().unwrap().is_empty());

    let reg = RootRegistry::load(&cfg.roots_path).unwrap();
    assert!(!reg.is_empty());

    let _ = std::fs::remove_dir_all(&base);
}
