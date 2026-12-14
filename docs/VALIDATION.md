# Validation evidence (source package and repository import)

## Executed checks during source-package preparation
- Parsed all three Cargo TOML manifests; both workspace members exist.
- Parsed canonical token JSON; required groups, color format and size range checked.
- Independently calculated base text contrast (token values only): Light 14.68:1; Dark 15.36:1. Both exceed 4.5:1; this does not establish rendered UI accessibility.
- Parsed workflow YAML and verified Windows/Linux matrix.
- Verified eight public component definitions and matching Gallery usage by source inspection.
- Source package ZIP integrity passed; original Rust source and manifest content preserved in bootstrap ZIP.

## 2026-12-14 repository import
- Previous repository lookup returned HTTP 404; repository creation was not exposed by the connector. This historical blocker has been resolved: repository ID 1495737430, push permission true, main base commit `2dccb95fe32a3e492c63bb253ad398c0251d95c7`.
- The supplied bootstrap ZIP is the source for this import. Preserve the existing LICENSE and extend existing gitignore rules rather than discard them. Update README, ROADMAP, BOOTSTRAP, VALIDATION and task checkpoint for repository access.
- Workflow resolves a single shared Cargo.lock artifact, uses locked checks on both OSes and explicitly builds the CPU gallery executable; includes strict rustfmt and Clippy gates.
- Current environment has no Cargo or gh executable. No compiler diagnostics obtained locally and no compile fixes verified during import.
- Rust compile, formatting, tests, Clippy, exact-head CI, GPU launch, clipboard runtime and physical Windows/Linux UAT remain unaccepted until evidence is collected. No release before acceptance.

Reference APIs reviewed during source preparation: Iced 0.14.0 docs. See README and ROADMAP for the next checkpoint.

## Process simplification (2026-12-14)
- Owner requested removal of Spec Kit. Its setup and convergence requirements are cancelled, not passed.
- Requirements and acceptance criteria are consolidated in `docs/PHASE-001.md`. Rust source, Cargo manifests, design tokens, CI and manual UAT checklist are preserved unchanged. Build acceptance still requires evidence.

## UI/UX tooling integration (2026-12-14)
- Upstream: nextlevelbuilder/ui-ux-pro-max-skill, tag v2.15.0, commit `a38d04c3d5c298c851dbe5e6ee1965ee3de42cb5` (MIT); pinned via Git submodule, not a Rust dependency.
- The Codex destination and upstream search CLI were inspected at that ref. A project-local installer copies tracked release assets, preserves the upstream license, and adapts only the Claude-specific search path to the documented Codex directory. No global install, remote font fetch, runtime scripting or changes to the Rust component implementation.
- Separate Windows/Linux smoke workflow authored for submodule checkout, local install and search commands. Actual execution and design-system search output remain pending evidence; no rendered UI acceptance claimed. Phase 001 Rust CI and UAT gates remain unchanged.
