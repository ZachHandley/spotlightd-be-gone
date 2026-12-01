mod support;

use std::path::Path;

use sbg_core::{Classification, Ledger, MARKER_NAME, Verdict};
use spotlightd_be_gone::{marker, orchestration};

#[test]
fn unmark_removes_marker_and_records_source() {
    let base = support::fixture_tree("sbg-comp-unmark");
    support::plant_node_modules(&base);
    let nm = base.join("proj/node_modules");
    let state = base.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let cfg = support::isolated_config(&state, &base);
    let ledger = Ledger::new(&cfg.ledger_path);

    let verdict = Verdict {
        class: Classification::Dependency,
        reason: "test".into(),
    };
    marker::mark(&nm, &verdict, "sweep", &ledger, true).unwrap();
    assert!(nm.join(MARKER_NAME).exists());

    assert!(orchestration::unmark_path(&cfg, Path::new(&nm)).unwrap());
    assert!(!nm.join(MARKER_NAME).exists());

    let entries = ledger.read_all().unwrap();
    assert!(entries.iter().any(|e| e.source == "unmark"));

    let _ = std::fs::remove_dir_all(&base);
}
