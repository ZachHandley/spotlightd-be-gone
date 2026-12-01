---
handoff_kind: non-tied-plan
request_token: N/A
slug: sbg-test-coverage
prompt_type: non-tied-close
date: 2026-12-01
---

# Session handoff — sbg-test-coverage

## Plan execution steps

### Required

- [x] **phase-1-lib-extract** — `lib.rs` + `orchestration.rs`; thin `main.rs`
- [x] **phase-2-sbg-core-units** — ledger, classify Tmp, roots empty file tests
- [x] **phase-3-sbg-units** — marker, config load, sweep protected/symlink, install plist, orchestration stats
- [x] **phase-4-composition** — four tests under `crates/sbg/tests/`
- [x] **phase-5-e2e-macos** — `cli_smoke.rs` + dev-dependencies
- [x] **phase-6-verify** — `cargo test --workspace` on rustc 1.96: **40 passed** (17 sbg-core + 17 lib + 4 composition + 2 E2E)

### Optional

- [ ] **ci-workflow** — add `.github/workflows/rust.yml` (sponsor decision; not in current scope)

### Recommendations

- Prefer rustup 1.96 on PATH in shell profile over Homebrew rust for this repo.
- Run `cargo test -p spotlightd-be-gone mark_updates_git_info_exclude -- --include-ignored` when validating git integration locally.

## Changelog (this slug)

| Date | prompt_type | Summary |
|------|-------------|---------|
| 2026-12-01 | non-tied-plan | Initial gap analysis (Cursor plan `sbg_missing_tests_plan`) |
| 2026-12-01 | non-tied-refine | Materialized `PLAN.md` / `test-strategy.md`; resolved fixture, git, symlink, orchestration naming |
| 2026-12-01 | non-tied-build | Lib extract + 20 new tests; 40 pass on rustc 1.96.0 |
| 2026-12-01 | non-tied-close | Hygiene N/A; scoped traceable commit; close-out handoff |

## Resume prompt

Sequence complete. Optional: add CI workflow or run full-repo initial commit for remaining untracked product files.