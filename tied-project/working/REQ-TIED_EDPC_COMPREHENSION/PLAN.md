# EDPC engagement — spotlightd-be-gone

**Request token:** `REQ-TIED_EDPC_COMPREHENSION`  
**Pattern:** meta-hub (`tied-project/` + product roots)  
**Tier:** `source_static` · **production_touch:** `none`  
**Baseline:** `no-git:bd5a41da7bee` (inventory content hash; tree is not a git clone)

## Investigation question

How does the Rust product (`crates/`) implement macOS Spotlight exclusion, and how does that relate to the linked TIED client shell (`tied-project/`, `tied-bundle/`)?

## Workflows executed

| Id | Status | Notes |
|----|--------|-------|
| **A** Commission | Done | Charter + access matrix under `evidence/edpc/` |
| **B** Baseline | Done | EASAR `inventory.v1.json` (local working root) |
| **C** Deep slice | Done | Static read + claims ledger (rev-2: CL-SBG-005 Observed) |
| **D** Failure / ops | Deferred | `production_touch: none`; no OFSM bundle |
| **E** Change impact | N/A | `source_change` not authorized |
| **F** Publish | Done | `edpc-publish-manifest.v1.json` |
| **H** Client assessment | Done | CAM + rendered Markdown |

## Bounded product surface

- `crates/sbg` — CLI, filesystem, launchd  
- `crates/sbg-core` — classify, rules, ledger, roots  
- `README.md`, `config.example.toml`, `install.sh`

## Out of scope (this engagement)

- Live Spotlight or launchd observation  
- `cargo test` / compile (tier `source_static`)  
- Product REQ/ARCH/IMPL authoring in TIED