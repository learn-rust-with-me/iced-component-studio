# Roadmap

| Phase | Scope | Gate |
|---|---|---|
| 001 | Foundation: 8 components, tokens, gallery, clipboard | Source imported; committed lockfile, exact-head CI and UAT pending |
| 002 | Form controls: select, radio, switch, textarea, validation, tooltip | Independent component tests |
| 003 | Layout and navigation: sidebar, tabs, accordion, breadcrumb, split pane | Layout/keyboard UAT |
| 004 | Data display: table, pagination, tree, virtual list, empty state | Performance/regression |
| 005 | Feedback: dialog, drawer, toast, loading, skeleton, confirmation | Focus/overlay UAT |
| 006 | Design studio: editable tokens, theme presets, code export, component metadata | Round-trip export and consumer compile |
| 007 | Production hardening: accessibility, security audit, package and visual regression | Evidence-based release approval |

Avoid implementing later phases before foundation is accepted. Use small cohesive changes and update the README checkpoint.

## Current handoff (2026-12-14)

- Repository access verified; Phase 001 imported on branch `001-component-foundation`, retain main and existing LICENSE.
- T001–T007: implementation candidate and CI configuration authored, not build-accepted.
- T008: cancelled by owner; no external process tooling required.
- UI/UX design tooling: UI UX Pro Max v2.15.0 pinned; optional project-local installer and separate Windows/Linux smoke workflow authored. Verify install/search and record evidence; use its guidance for Phase 001 polish and future phases without changing release gates.
- T009–T010: shared lockfile CI prepared; inspect exact-head jobs, fix diagnostics, commit Cargo.lock, then verify actual compile, test, formatting, Clippy and exact-head Windows/Linux CI.
- T011–T012: physical desktop UAT, evidence and approval pending.
- Start at README CURRENT DEVELOPMENT PLAN and `docs/PHASE-001.md`. No merge, release or crate publication without acceptance.
