# Test strategy — sbg-test-coverage

## Layers

| Layer | Location | Runs on |
|-------|----------|---------|
| Unit | `#[cfg(test)]` in `sbg-core`, `sbg` modules | all platforms |
| Composition | `crates/sbg/tests/*.rs` | all platforms (git test optional) |
| E2E | `crates/sbg/tests/cli_smoke.rs` | **macOS only** |

## Fixture conventions

- **Sweep trees:** under `{CARGO_MANIFEST_DIR}/target/sbg-sweep-test-{pid}` — never bare `temp_dir()` root (classifier marks `/var/folders` as `Tmp` and breaks prune expectations).
- **State files:** `tempfile::TempDir` for config, ledger, and roots paths referenced by a generated TOML config.
- **Git:** init inside temp fixture; skip with `#[ignore = "requires git on PATH"]` when `git --version` fails.

## Isolation

Composition and E2E pass `--config` with paths confined to `TempDir` so `~/.config` and `~/.local/state` are never touched.

## Toolchain gate

Workspace `rust-version = "1.96"`. Before CI exists locally:

```bash
export PATH="$HOME/.rustup/toolchains/1.96.0-aarch64-apple-darwin/bin:$PATH"
cargo test --workspace
```

Homebrew `cargo` (rustc 1.93) must not be used for this gate.

## Security / safety

- No `sudo`, no real LaunchAgent load in tests.
- No deletion outside fixture roots.
- `auto_apply` in tests only with isolated ledger/roots paths.

## Test inventory (planned)

### sbg-core (add 3)

1. `ledger::skips_corrupt_line_and_blanks`
2. `classify::tmp_and_var_folders`
3. `roots::load_empty_file`

### sbg unit (add ~10)

1. `marker` — WouldMark, Marked, AlreadyMarked, unmark
2. `config::load_missing_and_invalid`
3. `sweep::protected_not_descended`
4. `sweep::skips_symlink_dirs` (unix)
5. `install::plist_xml_includes_resweep_and_interval`
6. `orchestration::dry_run_increments_would`
7. `orchestration::apply_writes_marker_and_registry`

### composition (add 4)

1. `sweep_pipeline_dry_run`
2. `sweep_pipeline_apply`
3. `unmark_reversal`
4. `gitignore_after_mark`

### e2e macOS (add 2–3)

1. `cli_help`
2. `cli_sweep_dry_run_fixture`

## RED / GREEN discipline

- Add failing test → run cargo test → implement minimal code → rerun.
- Phase 1 (lib extract) is refactor-only; tests must not fail before new RED tests land.