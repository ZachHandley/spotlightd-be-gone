# Test strategy — original-developer-mirror

Documentation accuracy gates (not product RED tests).

## Scope

Validate [`docs/DEVELOPER_MIRROR.md`](../../../../docs/DEVELOPER_MIRROR.md) against the repo **after** `@non-tied-build` authors it.

## Gates

| ID | Gate | Pass criterion |
|----|------|----------------|
| G-001 | Toolchain | `export PATH="$HOME/.rustup/toolchains/1.96.0-aarch64-apple-darwin/bin:$PATH"` then `make ci` exits 0 |
| G-002 | Test count | Doc states **40** workspace tests; `cargo test --workspace --quiet` matches (17+17+6 runnable integration; no failures) |
| G-003 | Git Layer A | `git log --oneline origin/main` includes `56e9dec` and `9ebbc9d`; §6 narrative matches `9ebbc9d` stat (removed `spotlight.rs`, `watch.rs`, `fsusage.rs`) |
| G-004 | Git Layer B | §7 mentions `lib.rs`, `orchestration.rs`, `crates/sbg/tests/`; `git diff --stat origin/main` file list is consistent (no invented paths) |
| G-005 | TIED honesty | Doc states product `requirements.yaml` empty; does not claim Implemented REQ tokens |
| G-006 | EDPC map | Appendix table lists CL-SBG-001…005, CL-TIED-001…002; CL-SBG-005 cites 40/40 not 19 |
| G-007 | Mermaid | Six diagrams present; node IDs without spaces; no `click` directives |
| G-008 | Links | Relative links from `docs/` to README, `crates/`, and `tied-project/non-tied-plans/sbg-test-coverage/PLAN.md` resolve |
| G-009 | README pointer | README contains link to `docs/DEVELOPER_MIRROR.md` |

## Manual sponsor check (recommended)

- Original developer (or stand-in) reads §1–§8 without opening `tied-bundle/docs/AGENTS.md` and can explain what changed in Layer B.

## Security

- No secrets or machine-specific paths in the mirror doc except documented defaults (`~/.config`, `~/.local`).

## Evidence artifact

On pass, append to `evidence/session-handoff.md` § Verification or write `evidence/doc-verify-receipt.md` with date, `make ci` result, and test count.