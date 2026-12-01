# Client assessment report

- **baseline_revision:** no-git:697b62048777
- **tier:** source_static

## Understand

_Evidence-backed conclusions are separated from consultant decisions in CAM findings._

## Trust

_Evidence-backed conclusions are separated from consultant decisions in CAM findings._

## Protect

_Evidence-backed conclusions are separated from consultant decisions in CAM findings._

## Change

_Evidence-backed conclusions are separated from consultant decisions in CAM findings._

## Decide

_Evidence-backed conclusions are separated from consultant decisions in CAM findings._

## Domains (20)

- **1** — `sampled`: README
- **2** — `investigated`: crates
- **3** — `investigated`: structure
- **4** — `deferred`: launchd
- **5** — `sampled`: cli
- **6** — `deferred`: spotlight
- **7** — `deferred`: ofsm
- **8** — `sampled`: no-git
- **9** — `investigated`: tests
- **10** — `deferred`: verify
- **11** — `investigated`: config
- **12** — `deferred`: ci
- **13** — `deferred`: telemetry
- **14** — `excluded`: cost
- **15** — `sampled`: security
- **16** — `investigated`: deps
- **17** — `investigated`: tied
- **18** — `sampled`: meta-hub
- **19** — `sampled`: queues
- **20** — `consultant_required`: priorities

## Findings register

| Finding | Claim / note |
|---------|----------------|
| finding:CL-SBG-001 | User-level `.metadata_never_index` exclusions (Declared) |
| finding:CL-SBG-002 | Sweep pruning (Derived) |
| finding:CL-SBG-003 | Protect globs win (Derived) |
| finding:CL-SBG-004 | Unit tests in tree (Derived) |
| finding:CL-SBG-005 | `cargo test --workspace` **Observed** — 19/19 on rustc 1.96.0 (2026-12-01) |
| finding:CL-TIED-001 | Empty product TIED indexes (Declared) |
| finding:CL-TIED-002 | Linked methodology hub (Derived) |
| finding:domain-20-consultant | **Consultant:** prioritize REQ authoring vs ship |

## Meta-assessment

- publish_gaps: 2 — `comprehension:req_implementation_status_requires_tied_verify`, `evidence_gap:CL-SBG-005:Observed` (Observed test run under `source_static` charter tier)

## Implementation status boundary

REQ and IMPL **status** in `tied-project/` indexes are authoritative only after **`tied_verify`** (or the project verification-gated update step). This report and EDPC claims do not sign off **Implemented** or **Complete** unless a `tied_verify` receipt appears in the traceability appendix.

## Traceability appendix

- inventory_v1: `tied-bundle/working/REQ-TIED_EDPC_COMPREHENSION/evidence/inventory.v1.json`
- cargo_test_v1: `tied-bundle/working/REQ-TIED_EDPC_COMPREHENSION/evidence/cargo-test-workspace-receipt.v1.json`