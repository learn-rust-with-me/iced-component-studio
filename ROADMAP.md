# Roadmap

| Phase | Scope | Gate |
|---|---|---|
| 001 | Foundation: 8 components, tokens, gallery, clipboard | Native UI/UX upgrade authored; verified lockfile and Rustfmt imported; exact-head CI and UAT pending |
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
- UI/UX design tooling: UI UX Pro Max v2.15.0 pinned; optional project-local installer and separate Windows/Linux smoke workflow authored. Install/search verified on both OSes (4/4 jobs); native polish candidate uses Swiss/minimal guidance. Do not relax release gates.
- T009–T010: baseline build/test passed; unused Theme import removed, verified Cargo.lock and Rustfmt output imported; native upgrade push CPU build/test (11/11 per OS) and GPU compile passed, Clippy float-literal warning remediated with explicit f32 slider step; verify strict exact-head CI on the remediated HEAD.
- T011–T012: physical desktop UAT, evidence and approval pending.
- Start at README CURRENT DEVELOPMENT PLAN and `docs/PHASE-001.md`. No merge, release or crate publication without acceptance.
