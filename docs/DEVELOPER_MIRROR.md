# Developer mirror — spotlightd-be-gone

This document is for **you** as the original author of spotlightd-be-gone (Zach Handley and collaborators). It describes what the tool does today, how the repository is structured, what changed in two distinct phases, and how a **TIED mirror** reads your work—without asking you to learn TIED YAML or agent methodology.

For install, commands, and day-to-day usage, keep using the [README](../README.md).

---

## 1. Preface

**What this is:** a single maintainer brief with diagrams so you can see the whole system and what happened after your user-level redesign landed on `origin/main`.

**What “TIED mirror” means here:** a structured way to *read* a codebase—intent → structure → behavior → evidence → planning folders. It does **not** mean this CLI has been rewritten into formal requirements documents. The product TIED index [`tied-project/requirements.yaml`](../tied-project/requirements.yaml) is intentionally empty (`{}`).

**What this is not:** a replacement README, an AGENTS.md assignment, or a claim that every design choice was re-derived from new REQ tokens.

---

## 2. What you built

macOS Spotlight has no glob-based “ignore these paths” API. The supported knob is an empty **marker** file named `.metadata_never_index` inside each directory that should not be indexed.

Your tool:

1. Walks trees under sweep roots with a **prune walk**—it does not descend into directories already classified as junk or protected (so huge `node_modules` trees are cheap to handle).
2. Classifies each directory (dependencies, build artifacts, caches, VCS internals, etc.).
3. Creates markers and appends to a **ledger** (JSONL) so exclusions are auditable and reversible.
4. Remembers **roots** so `resweep` can catch new junk later—optionally on a schedule via a user **LaunchAgent** (no root, no sudo).
5. When a marker sits inside a git work tree, adds the marker name to `.git/info/exclude` only—never a tracked `.gitignore`.

Trust model: everything runs as the logged-in user. No `/etc`, no privileged Spotlight daemons, no watcher that reacts to indexing events in real time (that was an earlier design direction—see Layer A below).

---

## 3. Project map

Rust workspace (edition 2024, MSRV **1.96** in `rust-toolchain.toml`):

| Crate | Role |
|-------|------|
| `sbg-core` | Pure logic: classify, compiled globs, ledger, root registry |
| `sbg` (`spotlightd-be-gone`) | CLI binary + library: config, walk, markers, git exclude, LaunchAgent install |

On disk (defaults):

| Path | Holds |
|------|--------|
| `~/.config/spotlightd-be-gone/config.toml` | `junk_globs`, `protect_globs`, `auto_apply`, default roots, interval |
| `~/.local/state/spotlightd-be-gone/ledger.jsonl` | Exclusion history |
| `~/.local/state/spotlightd-be-gone/roots.json` | Remembered sweep roots |
| `~/Library/LaunchAgents/com.zachhandley.spotlightd-be-gone.plist` | Optional scheduled `resweep` |

**Fig 1 — modules and data flow**

```mermaid
flowchart TB
  subgraph bin [spotlightd_be_gone_bin]
    Main[main.rs_clap]
  end
  subgraph lib [sbg_crate_lib]
    Orch[orchestration]
    SweepMod[sweep]
    MarkerMod[marker]
    CfgMod[config]
    GitMod[gitignore]
    InstMod[install]
  end
  subgraph core [sbg_core]
    Classify[classify]
    RulesMod[rules]
    LedgerMod[ledger]
    RootsMod[roots]
  end
  subgraph disk [user_paths]
    ConfigFile["~/.config/.../config.toml"]
    LedgerFile["~/.local/state/.../ledger.jsonl"]
    RootsFile["~/.local/state/.../roots.json"]
  end
  Main --> Orch
  Orch --> SweepMod
  Orch --> MarkerMod
  Orch --> RootsMod
  SweepMod --> Classify
  SweepMod --> RulesMod
  MarkerMod --> LedgerMod
  MarkerMod --> GitMod
  CfgMod --> ConfigFile
  LedgerMod --> LedgerFile
  RootsMod --> RootsFile
  Main --> InstMod
```

`main.rs` keeps **status**-only macOS integration (`mdutil` output); other commands delegate to the library.

---

## 4. How a sweep runs

At a high level, `sweep` loads config, compiles glob sets, resolves which roots to walk, then for each classified hit either previews or writes a marker.

**Fig 2 — sweep sequence**

```mermaid
sequenceDiagram
  participant User
  participant CLI as main_CLI
  participant Orch as orchestration
  participant Cfg as config
  participant Rules as Rules_globset
  participant Walk as sweep_collect
  participant Mark as marker
  participant Led as ledger
  participant Reg as root_registry

  User->>CLI: sweep paths or defaults
  CLI->>Cfg: load TOML
  CLI->>Orch: sweep cfg paths dry_run
  Orch->>Rules: compile junk and protect
  Orch->>Reg: load remembered roots
  Orch->>Walk: collect per root
  loop each junk hit
    Orch->>Mark: mark dir apply_or_dry
    alt apply and auto_apply
      Mark->>Led: append entry
      Mark->>Mark: write marker file
    else dry_run or auto_apply false
      Mark-->>Orch: would / already
    end
  end
  alt apply
    Orch->>Reg: add roots and save
  end
  Orch-->>CLI: Stats
```

`resweep` skips explicit paths and walks the registry (or config defaults). Per-directory failures increment `failed` but do not abort the run.

---

## 5. How directories are classified

Order in `sbg-core` (protect always wins):

1. **Protect globs** → protected, never excluded.
2. **Structural heuristics** (basename and path segments): `node_modules`, `target`, `.git`, caches, tmp, etc.
3. **Junk globs** from config → `configured` when no structural label fits.

**Fig 3 — classification decision**

```mermaid
flowchart TD
  Start[path_to_dir] --> Protect{protect_glob_match}
  Protect -->|yes| ProtClass[Classification_Protected]
  Protect -->|no| Struct{structural_heuristic}
  Struct -->|match| JunkClass[dependency_build_cache_tmp_vcs_etc]
  Struct -->|no| Junk{junk_glob_match}
  Junk -->|yes| CfgClass[Classification_Configured]
  Junk -->|no| Unknown[Unknown_not_excluded]
  ProtClass --> NoMark[no_marker]
  JunkClass --> Eligible[eligible_for_marker]
  CfgClass --> Eligible
  Unknown --> NoMark
```

See the README classification table for examples users see in CLI output.

---

## 6. Layer A — your redesign

Public history on `origin/main` (two commits in this clone):

| Commit | Summary |
|--------|---------|
| `56e9dec` | Earlier approach: watch Spotlight / related integration (`spotlight.rs`, `watch.rs`, `fsusage.rs` in that tree). |
| `9ebbc9d` | **Redesign: user-level, no root, no Spotlight watcher** — markers + ledger + remembered roots + `resweep` LaunchAgent + git-aware excludes; removed watcher modules; README and install flow match the product story above. |

Layer A is **your product intent** as shipped in the upstream redesign: pragmatic, local, reversible exclusions without privileged OS hooks.

---

## 7. Layer B — follow-on work

After that baseline, this fork added **testability**, **CI hygiene**, and a **TIED client layout**—without changing what the CLI promises users.

### Thin CLI, testable library

**Fig 4 — command layering**

```mermaid
flowchart LR
  subgraph before [before_Layer_B]
    FatMain["main.rs commands plus run_over logic"]
  end
  subgraph after [after_Layer_B]
    ThinMain[main.rs clap dispatch]
    Lib[lib.rs exports]
    OrchFile[orchestration.rs Stats run_over sweep]
    ThinMain --> Lib
    Lib --> OrchFile
  end
  before -.->|refactor| after
```

New / moved pieces:

- [`crates/sbg/src/lib.rs`](../crates/sbg/src/lib.rs) — library surface for tests and embedding.
- [`crates/sbg/src/orchestration.rs`](../crates/sbg/src/orchestration.rs) — sweep/resweep, stats, list/unmark/forget helpers.
- [`crates/sbg/tests/`](../crates/sbg/tests/) — composition tests (isolated config, no writes to real `~/.config`).

Detailed test plan: [`tied-project/non-tied-plans/sbg-test-coverage/PLAN.md`](../tied-project/non-tied-plans/sbg-test-coverage/PLAN.md).

### Test pyramid (current)

**Fig 5 — automated checks**

| Layer | Count | Where |
|-------|------:|-------|
| `sbg-core` unit tests | 17 | `crates/sbg-core/src/**/*.rs` |
| `sbg` library unit tests | 17 | `crates/sbg/src/**/*.rs` |
| Integration / CLI smoke | 6 | `crates/sbg/tests/*.rs` |
| **Total** | **40** | `cargo test --workspace` |

**Fig 5 — test layers (diagram)**

```mermaid
flowchart TB
  CoreTests[sbg_core_17_unit]
  LibTests[sbg_lib_17_unit]
  IntegTests[integration_6]
  Total[40_workspace_tests]
  CoreTests --> Total
  LibTests --> Total
  IntegTests --> Total
```

Integration tests include: CLI help and dry-run smoke, sweep apply/dry-run pipelines, git `.git/info/exclude` after mark, unmark reversal.

Baseline before the test wave was **19** unit tests; Layer B roughly doubled coverage and added composition boundaries.

### Maintainability

- `cargo fmt`, `clippy -D warnings`, `make ci` (fmt + clippy + test).
- MSRV enforced: use **rustup 1.96**, not Homebrew rustc 1.93 on `PATH` (see §10).

### Meta (not user-facing)

- `tied-project/` installed for methodology and agent plans; product YAML indexes remain empty (see §9).

---

## 8. TIED mirror

TIED (in this repo) is mostly **infrastructure for structured work**, not a reinterpretation of your feature list.

| Mirror layer | Plain meaning | In your repo |
|--------------|---------------|--------------|
| Intent | Problem and user promises | README, commit `9ebbc9d` message, `config.example.toml` |
| Structure | Module boundaries | `sbg-core` vs `sbg`, [CLAUDE.md](../CLAUDE.md) layout |
| Behavior | Commands and I/O | `orchestration`, `sweep`, `marker`, `install` |
| Evidence | What we can run to gain confidence | 40 tests, `make ci` |
| Meta | How follow-on work was tracked | `tied-project/non-tied-plans/`, this document |

No product REQ/ARCH/IMPL stack has been authored for the CLI; the mirror stops at evidence + planning folders.

---

## 9. What lives under `tied-project/`

**Fig 6 — repository zones**

```mermaid
flowchart TB
  subgraph product [product_you_ship]
    Crates[crates/sbg_core_and_sbg]
    Readme[README_and_install_sh]
  end
  subgraph client [tied_project_client]
    Plans[non_tied_plans]
    EmptyIdx[empty requirements_yaml]
    Working[working_EDPC_comprehension]
  end
  subgraph methodology [tied_bundle_read_only]
    BundleDocs[methodology_docs_and_tools]
  end
  Crates --> Users[macOS_users]
  Plans --> Agents[agent_plan_artifacts]
  BundleDocs -.->|tied_install_refresh| client
```

- **`crates/`** — the tool users install and run.
- **`tied-project/non-tied-plans/`** — scoped plans (e.g. test coverage, this developer mirror); not runtime code.
- **`tied-project/requirements.yaml`** — empty on purpose for product tokens today.
- **`tied-bundle/`** — inherited methodology; refreshed by `tied-install.sh`; **not edited** for product features in normal client workflow.

---

## 10. Verify today

```bash
cd /path/to/spotlightd-be-gone
export PATH="$HOME/.rustup/toolchains/1.96.0-aarch64-apple-darwin/bin:$PATH"
make ci
```

Expect: fmt-check clean, clippy with no warnings, **40** tests passing.

Build release binary as in README:

```bash
cargo build --workspace --release
./target/release/spotlightd-be-gone sweep --dry-run .
```

---

## 11. Appendix

### File map (high signal)

| Path | Notes |
|------|--------|
| `crates/sbg-core/src/classify.rs` | Classification order |
| `crates/sbg-core/src/ledger.rs` | JSONL ledger |
| `crates/sbg-core/src/roots.rs` | Remembered roots |
| `crates/sbg/src/sweep.rs` | Pruning walk |
| `crates/sbg/src/marker.rs` | Markers + ledger rows |
| `crates/sbg/src/gitignore.rs` | `.git/info/exclude` |
| `crates/sbg/src/install.rs` | LaunchAgent plist |
| `crates/sbg/src/orchestration.rs` | Sweep orchestration |
| `crates/sbg/src/main.rs` | CLI entry |
| `Makefile` | `make ci` |

### Glossary

See [`tied-project/non-tied-plans/original-developer-mirror/PLAN.md`](../tied-project/non-tied-plans/original-developer-mirror/PLAN.md) § Frozen glossary for canonical term definitions (marker, prune walk, ledger, root registry, Layer A/B, TIED mirror).

### EDPC finding map (human-readable)

Evidence from client comprehension work; test count updated to current workspace.

| Finding | Claim | Anchored in |
|---------|-------|-------------|
| CL-SBG-001 | User-level marker exclusions | `marker.rs`, README |
| CL-SBG-002 | Sweep pruning | `sweep.rs` `collect` |
| CL-SBG-003 | Protect globs win | `classify.rs`, unit + sweep tests |
| CL-SBG-004 | Unit tests in tree | `#[cfg(test)]` modules |
| CL-SBG-005 | Workspace tests pass | **40/40**, `make ci`, rustc 1.96 |
| CL-TIED-001 | Empty product TIED indexes | `tied-project/requirements.yaml` |
| CL-TIED-002 | Linked methodology hub | `tied-bundle/` |

### Further reading

- [Test coverage plan (forensic)](../tied-project/non-tied-plans/sbg-test-coverage/PLAN.md)
- [Test wave close-out](../tied-project/non-tied-plans/sbg-test-coverage/evidence/close-out-handoff.md)
- [Developer mirror plan](../tied-project/non-tied-plans/original-developer-mirror/PLAN.md)

---

*Authored under non-TIED plan slug `original-developer-mirror`.*