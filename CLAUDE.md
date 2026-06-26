# CLAUDE.md — spotlightd-be-gone

## Purpose
macOS CLI that stops Spotlight indexing junk directories (deps, build artifacts,
caches, `.git`) via `.metadata_never_index` markers. It remembers the roots it
swept so `resweep` can re-walk them as new junk appears. **User-level — no root,
no daemon watching Spotlight.** An optional user LaunchAgent runs `resweep` on a
schedule.

## Stack
- Rust, edition 2024, rust-version 1.96 (pinned in `rust-toolchain.toml`).
- Virtual workspace under `crates/`. `unsafe_code = "forbid"`; clippy
  pedantic + nursery at `warn`, and CI runs `clippy -D warnings`.
- Deps managed with `cargo add` only — never hand-edit `Cargo.toml` dependency
  tables. Deliberately lean: clap, serde, toml, anyhow, serde_json, globset.

## Layout
- `crates/sbg-core/` — pure, I/O-light, fully unit-tested:
  - `classify.rs` — `Classification` enum + `classify(path, &Rules) -> Verdict`.
    Order: protect globs → structural basename/segment heuristics → junk globs.
  - `rules.rs` — compiled `globset` sets (`junk`, `protect`).
  - `ledger.rs` — append-only JSONL of every exclusion.
  - `roots.rs` — `RootRegistry`: remembered sweep roots, JSON-persisted,
    normalised so no root is nested inside another.
- `crates/sbg/` — the `spotlightd-be-gone` binary:
  - `main.rs` — clap CLI: `sweep [paths] | resweep | status | list | unmark |
    forget | install | uninstall`. `run_over` walks roots and tolerates
    per-directory errors (counts failures, never aborts the sweep).
  - `config.rs` — TOML config + user-level path helpers (`home`, `state_dir`,
    `default_config_path`). State under `~/.local/state/spotlightd-be-gone/`.
  - `sweep.rs` — std::fs depth-first walk that **prunes** at junk/protected dirs.
  - `marker.rs` — create/remove markers + ledger writes; on create, calls
    `gitignore::ensure_excluded` (best-effort).
  - `gitignore.rs` — find the enclosing repo (resolving `.git`-file `gitdir:`
    indirection for worktrees/submodules) and add the marker name to
    `.git/info/exclude` once. Never touches a tracked `.gitignore`.
  - `install.rs` — generates the user LaunchAgent plist (runs `resweep` on
    `StartInterval`) and loads it via `launchctl` — no sudo.
- `packaging/launchd/…plist` — reference copy of the generated LaunchAgent.

## Operating rules
- Workspace-green before any commit: `make ci` (= `fmt-check` + `clippy -D
  warnings` + `test`).
- Everything is user-level. No `/etc`, `/var`, `/usr/local`, or root launchd.
- `protect_globs` must always beat every other classification — keep the protect
  check first in `classify`.
- Test fixtures: classifier/sweep tests must NOT base under `$TMPDIR`
  (`/var/folders`, which the classifier treats as `tmp` and prunes) — base under
  `CARGO_MANIFEST_DIR/target`. The git tests are the opposite: base under
  `$TMPDIR` so the fixture isn't inside this repo's own `.git`.

## Gotcha worth remembering
Markers dropped into `.git/` (or any repo subdir) are kept out of `git status`
via `.git/info/exclude`, never a tracked `.gitignore`. The marker only tells
Spotlight to skip the tree — it never affects git, builds, or any tool.
