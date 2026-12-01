# PLAN — sbg-test-coverage

**Slug:** `sbg-test-coverage`  
**Track:** non-TIED (`tied_tokens_new: []`)  
**Restated goal:** Close unit, composition, and macOS E2E test gaps for spotlightd-be-gone, allowing minimal refactors (lib extraction) so orchestration is testable.

**Handoff:** `@non-tied-build` — RED-first, then GREEN.

---

## Refinement log (2026-12-01, `@non-tied-refine`)

| Topic | Resolution |
|-------|----------------|
| E2E platform | macOS-only (`#![cfg(target_os = "macos")]` on `cli_smoke.rs`) |
| Git composition test | Run when `git --version` succeeds; else `#[ignore = "requires git on PATH"]` on that test only |
| Symlink sweep test | `#[cfg(unix)]` only; fixture under `target/sbg-sweep-test-{pid}` (same as existing sweep test — avoid `$TMPDIR` / `Tmp` mis-classification) |
| Sweep protected branch | Fixture: `proj/secret/node_modules` with protect glob `**/secret/**`; expect **zero hits** and `src/` still reachable if we add a sibling — confirms no erroneous hits under protected tree |
| `install()` / launchctl | **Unit-test `plist_xml` only**; no `SBG_HOME` override unless build proves necessary |
| Orchestration module name | `crates/sbg/src/orchestration.rs` — public `Stats`, `run_over`, `sweep`, `resweep`, `forget_root`, `unmark_path`, `list_exclusions`, `status_snapshot` (thin wrappers over existing cmd_* logic) |
| Baseline regression | **19/19** tests pass on **rustc 1.96.0** (2026-12-01 EDPC receipt); build must not reduce count |
| Toolchain | MSRV **1.96** — use rustup cargo on PATH (Homebrew 1.93 fails MSRV check) |

**Still open (non-blocking):**

- No GitHub Actions workflow yet — local `cargo test --workspace` is the gate until sponsor adds CI.

---

## Current coverage

| Area | Count | Gap summary |
|------|-------|-------------|
| sbg-core units | 14 | ledger corrupt lines, classify `Tmp`, roots empty file |
| sbg units | 5 | marker, config::load, sweep protected/symlink, install plist_xml |
| Orchestration | 0 | logic trapped in `main.rs` |
| Composition | 0 | no `crates/sbg/tests/` |
| E2E CLI | 0 | no `assert_cmd` |

---

## Architecture (build prerequisite)

1. Add [`crates/sbg/src/lib.rs`](../../../../crates/sbg/src/lib.rs) — re-export modules + `orchestration`.
2. Move `Stats`, `run_over`, and command bodies from [`main.rs`](../../../../crates/sbg/src/main.rs) into `orchestration.rs`.
3. `main.rs` — `clap` parse + dispatch + `mdutil` for `status` only.
4. [`Cargo.toml`](../../../../crates/sbg/Cargo.toml) — implicit `lib` + `bin`; dev-deps: `tempfile`, `assert_cmd`, `predicates`.

---

## Implementation phases (build order)

### Phase 0 — Plan artifacts (done in refine)

- `PLAN.md`, `test-strategy.md`, `evidence/session-handoff.md`, `CITDP-SBG-TEST-COVERAGE.yaml`

### Phase 1 — Lib extract (no new tests yet)

- `lib.rs`, `orchestration.rs`; `cargo test` must stay green (19 tests).

### Phase 2 — Unit RED/GREEN (sbg-core first)

| Test name | Module |
|-----------|--------|
| `skips_corrupt_line_and_blanks` | `ledger.rs` |
| `tmp_and_var_folders` | `classify.rs` |
| `load_empty_file` | `roots.rs` |

### Phase 3 — Unit RED/GREEN (sbg)

| Test name | Module |
|-----------|--------|
| `mark_*` / `unmark_*` | `marker.rs` |
| `load_missing_and_invalid` | `config.rs` |
| `protected_not_descended` | `sweep.rs` |
| `skips_symlink_dirs` | `sweep.rs` (`cfg(unix)`) |
| `plist_xml_includes_resweep_and_interval` | `install.rs` |
| `dry_run_increments_would` | `orchestration.rs` |
| `apply_writes_marker_and_registry` | `orchestration.rs` |

### Phase 4 — Composition (`crates/sbg/tests/`)

| File | Assertion |
|------|-----------|
| `sweep_pipeline_dry_run.rs` | no markers; ledger empty; stats.would > 0 |
| `sweep_pipeline_apply.rs` | markers on disk; ledger lines; roots.json remembered |
| `unmark_reversal.rs` | marker removed; ledger `source: unmark` |
| `gitignore_after_mark.rs` | `.git/info/exclude` contains marker name (ignore without git) |

### Phase 5 — E2E macOS

- `cli_smoke.rs` — help, `sweep --dry-run` + temp config, stdout `would`

### Phase 6 — Verify

```bash
PATH="$HOME/.rustup/toolchains/1.96.0-aarch64-apple-darwin/bin:$PATH" \
  cargo test --workspace
```

Record pass count in `evidence/session-handoff.md` changelog.

---

## Non-goals

- launchctl install/uninstall automation tests
- Spotlight / mdutil behavioral assertions
- TIED REQ/ARCH/IMPL writes

---

## Success criteria

- All new tests implemented and passing on rustc 1.96
- Total tests ≥ **38** (19 existing + ~19 planned; exact count in handoff after build)
- `main.rs` remains a thin CLI entrypoint