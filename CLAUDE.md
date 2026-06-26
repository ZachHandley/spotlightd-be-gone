# CLAUDE.md — spotlightd-be-gone

## Purpose
macOS daemon + CLI that stops Spotlight indexing junk directories (deps, build
artifacts, caches, `.git`) via `.metadata_never_index` markers. Beyond a static
sweep, it actively watches Spotlight's CPU and, on a spike, samples `fs_usage`
to find and exclude the directories Spotlight is actually thrashing.

## Stack
- Rust, edition 2024, rust-version 1.96 (pinned in `rust-toolchain.toml`).
- Virtual workspace under `crates/`. `unsafe_code = "forbid"`; clippy
  pedantic + nursery at `warn`, and CI runs `clippy -D warnings`.
- Deps managed with `cargo add` only — never hand-edit `Cargo.toml` dependency
  tables.

## Layout
- `crates/sbg-core/` — pure, I/O-free, fully unit-tested:
  - `classify.rs` — `Classification` enum + `classify(path, &Rules) -> Verdict`.
    Order: protect globs → structural basename/segment heuristics → junk globs.
  - `rules.rs` — compiled `globset` sets (`junk`, `protect`).
  - `fsusage.rs` — parse `fs_usage` lines → paths; `actionable_ancestor` and
    `tally_hot_dirs` reduce raw access lines to directories worth excluding.
  - `ledger.rs` — append-only JSONL of every exclusion.
- `crates/sbg/` — the `spotlightd-be-gone` binary:
  - `main.rs` — clap CLI: `watch | sweep | status | list | unmark | install | uninstall`.
  - `config.rs` — TOML config + defaults (missing file → defaults).
  - `spotlight.rs` — libproc CPU sampling of Spotlight procs, `mdutil` status,
    `fs_usage` runner (root-only). Casts are `#![allow]`ed locally.
  - `sweep.rs` — std::fs depth-first walk that **prunes** at junk/protected dirs.
  - `marker.rs` — create/remove markers + ledger writes.
  - `watch.rs` — the daemon loop (initial sweep → poll CPU → spike → fs_usage →
    classify → exclude; periodic re-sweep).
  - `install.rs` — generates the LaunchDaemon plist and bootstraps it.
- `packaging/launchd/com.zachhandley.spotlightd-be-gone.plist` — committed copy
  of what `install` writes.

## Operating rules
- Workspace-green before any commit: `make ci` (= `fmt-check` + `clippy -D
  warnings` + `test`).
- The `fs_usage` path requires root; non-root `watch` will log the failure and
  keep running the sweep side. `status`/`sweep`/`list`/`unmark` work unprivileged.
- `protect_globs` must always beat every other classification — keep the protect
  check first in `classify`.
- Tests must not base fixtures under `$TMPDIR` (macOS `/var/folders`, which the
  classifier treats as `tmp` and prunes). Base on-disk under `CARGO_MANIFEST_DIR`.

## Gotcha worth remembering
Markers dropped into `.git/` do not appear in `git status` (they live inside the
git dir, which git does not track) and never affect git itself — they only tell
Spotlight to skip the tree.
