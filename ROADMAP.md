# Roadmap

| Phase | Scope | Gate |
|---|---|---|
| 001 | Foundation: 8 components, tokens, gallery, clipboard | Source import; official Spec Kit, committed lockfile, exact-head CI and UAT pending |
| 002 | Form controls: select, radio, switch, textarea, validation, tooltip | Independent component tests |
| 003 | Layout and navigation: sidebar, tabs, accordion, breadcrumb, split pane | Layout/keyboard UAT |
| 004 | Data display: table, pagination, tree, virtual list, empty state | Performance/regression |
| 005 | Feedback: dialog, drawer, toast, loading, skeleton, confirmation | Focus/overlay UAT |
| 006 | Design studio: editable tokens, theme presets, code export, component metadata | Round-trip export and consumer compile |
| 007 | Production hardening: accessibility, security audit, package and visual regression | Evidence-based release approval |

Avoid implementing later phases before foundation is accepted. Use one Spec Kit feature per cohesive delivery.

## Current handoff (2026-12-14)

- Repository access verified; import Phase 001 candidate on branch `001-component-foundation`, retain main and existing LICENSE.
- T001–T007: implementation candidate and CI configuration authored, not build-accepted.
- T008: official Spec Kit bootstrap and consistency analysis pending.
- T009–T010: shared lockfile CI prepared; inspect exact-head jobs, fix diagnostics, commit Cargo.lock, then verify actual compile, test, formatting, Clippy and exact-head Windows/Linux CI.
- T011–T012: physical desktop UAT, evidence and approval pending.
- Start at README CURRENT DEVELOPMENT PLAN and `docs/BOOTSTRAP.md`. No merge, release or crate publication without acceptance.
