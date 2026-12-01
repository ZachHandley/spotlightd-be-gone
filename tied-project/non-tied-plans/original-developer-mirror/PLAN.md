# PLAN — original-developer-mirror

**Slug:** `original-developer-mirror`  
**Track:** non-TIED (`tied_tokens_new: []`)  
**Restated goal:** One document at [`docs/DEVELOPER_MIRROR.md`](../../../../docs/DEVELOPER_MIRROR.md) for the **original author** of spotlightd-be-gone: full product picture, two-layer change story (their redesign + test/TIED follow-on), and a gentle **TIED mirror** with six Mermaid figures—without teaching full TIED YAML.

**Handoff:** `@non-tied-build` — author doc + README pointer; then `@non-tied-close`.

---

## Refinement log (2026-12-01, `@non-tied-refine`)

| Topic | Resolution |
|-------|------------|
| Deliverable path | [`docs/DEVELOPER_MIRROR.md`](../../../../docs/DEVELOPER_MIRROR.md); discoverability via short README subsection (build phase) |
| Change baseline | **Both layers:** Layer A = upstream commits `56e9dec` → `9ebbc9d`; Layer B = lib/orchestration, 40 tests, fmt/clippy/`make ci`, `tied-project/` scaffold |
| Audience / tone | Maintainer brief for Zach Handley (workspace authors); no REQ/ARCH/IMPL tokens in prose; TIED = interpretive lens only |
| Product REQ stack | Explicitly **none** — [`tied-project/requirements.yaml`](../../../requirements.yaml) is `{}` |
| README overlap | Product commands stay in README; mirror doc summarizes + links README, does not duplicate install/usage verbatim |
| EDPC claims | Translate `CL-SBG-001`…`005` and `CL-TIED-001`…`002` to modules/tests; **CL-SBG-005 test count → 40/40** (supersedes EDPC report’s 19/19) |
| tied-bundle depth | One topology diagram only; no AGENTS.md homework for the original dev |
| Forensic detail | Link to [`sbg-test-coverage/PLAN.md`](../sbg-test-coverage/PLAN.md) in appendix, not inlined |
| Build artifacts | Create `docs/` directory in build; no product code in this slug |

**Still open (non-blocking):**

- Whether to email/export PDF is sponsor choice; markdown in-repo is canonical.

---

## Locked outline — `docs/DEVELOPER_MIRROR.md`

Section order is **frozen** for `@non-tied-build` (do not reorder without another refine).

| § | Heading | Purpose |
|---|---------|---------|
| 1 | Preface | Audience, what “TIED mirror” means here, what this doc is not |
| 2 | What you built | Problem, `.metadata_never_index`, prune walk, user-level trust model |
| 3 | Project map | **Fig 1** — crate/module + on-disk state |
| 4 | How a sweep runs | **Fig 2** — sequence: config → rules → collect → mark → ledger/roots |
| 5 | How directories are classified | **Fig 3** — protect → structural → junk globs |
| 6 | Layer A — your redesign | Timeline `56e9dec` → `9ebbc9d`; removed watcher/root vs kept markers/ledger/LaunchAgent |
| 7 | Layer B — follow-on work | **Fig 4** — thin `main` + `orchestration`; **Fig 5** — test pyramid 19→40; fmt/clippy/ci note |
| 8 | TIED mirror | Table: Intent / Structure / Behavior / Evidence / Meta → repo locations |
| 9 | What lives under `tied-project/` | **Fig 6** — product vs client vs methodology bundle |
| 10 | Verify today | rustup 1.96 PATH + `make ci` |
| 11 | Appendix | File map, glossary (below), EDPC finding map, links |

---

## Frozen glossary (use consistently)

| Term | Meaning |
|------|---------|
| **Marker** | Empty file `.metadata_never_index` in a directory; tells Spotlight not to index that tree |
| **Prune walk** | Depth-first walk that does not descend into already-classified junk/protected dirs |
| **Ledger** | Append-only JSONL log of exclusions under user state dir |
| **Root registry** | JSON list of remembered sweep roots for `resweep` |
| **Protect glob** | Config pattern that wins over all other classifications |
| **Junk glob** | Extra exclude patterns beyond structural heuristics |
| **TIED mirror** | Traceability *reading* of the repo (intent → structure → behavior → evidence); not a claim that product YAML REQs exist |
| **Layer A** | Original product arc on `origin/main` through user-level redesign |
| **Layer B** | Test extraction, integration tests, CI hygiene, `tied-project/` layout |

---

## Mermaid inventory (six figures)

| ID | § | Type | Content |
|----|---|------|---------|
| Fig 1 | 3 | `flowchart TB` | `main` → `orchestration` → `sweep`/`marker`; `sweep` → `sbg-core` classify/rules; side nodes config, gitignore, install; state paths `~/.config`, `~/.local/state` |
| Fig 2 | 4 | `sequenceDiagram` | Actor User, CLI, Config, Rules, Sweep, Marker, Ledger, Roots; dry-run vs apply alt |
| Fig 3 | 5 | `flowchart TD` | classify path: protect? → structural? → junk glob? → Unknown vs Excluded classes |
| Fig 4 | 7 | `flowchart LR` | Before: fat `main.rs` → After: `main` dispatch + `lib` + `orchestration.rs` |
| Fig 5 | 7 | block or table | Test counts: 17 `sbg-core` + 17 lib unit + 6 integration (incl. 2 cli_smoke) = **40** |
| Fig 6 | 9 | `flowchart TB` | `crates/` product; `tied-project/` client plans/indexes; `tied-bundle/` read-only methodology |

**Mermaid rules:** no spaces in node IDs; quote edge labels if they contain special chars; no `click`; no theme/colors.

---

## EDPC finding map (human appendix)

| Finding | One-line claim | Your code / evidence |
|---------|----------------|----------------------|
| CL-SBG-001 | User-level marker exclusions | `marker.rs`, README |
| CL-SBG-002 | Sweep pruning | `sweep.rs` `collect` |
| CL-SBG-003 | Protect globs win | `sbg-core/classify.rs`, tests `protected_beats_everything`, `protected_not_descended` |
| CL-SBG-004 | Unit tests in tree | `#[cfg(test)]` modules |
| CL-SBG-005 | Workspace tests pass | **40/40** `cargo test --workspace` (rustc 1.96); `make ci` |
| CL-TIED-001 | Empty product TIED indexes | `tied-project/requirements.yaml` `{}` |
| CL-TIED-002 | Linked methodology hub | `tied-bundle/` (read-only in client) |

---

## Layer A narrative bullets (build copy source)

- **56e9dec:** earlier design with Spotlight watching (`spotlight.rs`, `watch.rs`, `fsusage.rs`).
- **9ebbc9d:** pivot to **user-level only** — drop watcher/root integration; add **remembered roots**, **resweep** LaunchAgent, **gitignore** via `.git/info/exclude`, expanded `main` command set aligned with README today.

---

## Layer B narrative bullets (build copy source)

- [`crates/sbg/src/lib.rs`](../../../../crates/sbg/src/lib.rs) + [`orchestration.rs`](../../../../crates/sbg/src/orchestration.rs); [`main.rs`](../../../../crates/sbg/src/main.rs) = clap + dispatch (+ status `mdutil` only).
- Integration: [`crates/sbg/tests/`](../../../../crates/sbg/tests/) — `cli_smoke`, sweep pipelines, git exclude, unmark.
- Hygiene: `cargo fmt`, `clippy -D warnings`, `make ci` green on **1.96**.
- Meta: [`non-tied-plans/sbg-test-coverage/`](../sbg-test-coverage/) records the test wave; this slug records the **developer-facing mirror**.

---

## Build phases (`@non-tied-build`)

### Phase 1 — Author document

- Write full `docs/DEVELOPER_MIRROR.md` per locked outline and figures.
- Add README subsection (suggested title: **Documentation for maintainers**) linking to the mirror doc.

### Phase 2 — Verification

- Run gates in [`test-strategy.md`](test-strategy.md).
- Record results in `evidence/session-handoff.md` and optional `evidence/doc-verify-receipt.md`.

### Phase 3 — Close (`@non-tied-close`)

- Check off plan execution steps; optional scoped commit message (docs + plan folder only).

---

## Forbidden

- Product code/test changes in refine/build for **this slug** unless fixing factual errors found during verification (escalate to sponsor).
- Project REQ/ARCH/IMPL YAML; TIED verify with update.

---

## References

- Upstream story: [`README.md`](../../../../README.md), [`CLAUDE.md`](../../../../CLAUDE.md)
- Test wave: [`../sbg-test-coverage/evidence/close-out-handoff.md`](../sbg-test-coverage/evidence/close-out-handoff.md)
- EDPC: [`../../working/REQ-TIED_EDPC_COMPREHENSION/evidence/edpc/client-assessment-report.md`](../../working/REQ-TIED_EDPC_COMPREHENSION/evidence/edpc/client-assessment-report.md)