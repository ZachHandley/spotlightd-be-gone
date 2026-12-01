mod support;

use std::process::Command;

use sbg_core::{Classification, Ledger, MARKER_NAME, Verdict};
use spotlightd_be_gone::marker;

fn git_available() -> bool {
    Command::new("git")
        .arg("--version")
        .status()
        .is_ok_and(|s| s.success())
}

#[test]
fn mark_updates_git_info_exclude() {
    if !git_available() {
        eprintln!("skipping: git not on PATH");
        return;
    }

    let base = support::fixture_tree("sbg-comp-git");
    std::fs::create_dir_all(base.join("pkg")).unwrap();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&base)
            .status()
            .unwrap()
            .success()
    );

    let pkg = base.join("pkg");
    let ledger_path = base.join("ledger.jsonl");
    let ledger = Ledger::new(&ledger_path);
    let verdict = Verdict {
        class: Classification::Build,
        reason: "test".into(),
    };
    marker::mark(&pkg, &verdict, "sweep", &ledger, true).unwrap();

    let exclude = base.join(".git/info/exclude");
    let text = std::fs::read_to_string(exclude).unwrap();
    assert!(text.contains(MARKER_NAME));

    let _ = std::fs::remove_dir_all(&base);
}
