# Roadmap

| Phase | Scope | Gate |
|---|---|---|
| 001 | Foundation: 8 components, tokens, gallery, clipboard | CI accepted at 8896b3d; actual desktop UAT and final approval pending |
| 002 | Form controls: select, radio, switch, textarea, validation, tooltip | Planned in docs/PHASE-002.md; gated by Phase 001 T011/T012 |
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
- T009/T010: PASS at `8896b3d7c5177671c812ff50aa9a7569b9eb14b1`; 3/3 workflows and 8/8 jobs, 11 tests per Rust validation job; all gates passed. Evidence: `docs/evidence/phase001-ci-8896b3d.md`. No source or dependency change needed.
- T011: actual desktop UAT NOT RUN on both OSes. Handoff b72ea46 CI 3/3 workflows, 8/8 jobs PASS. One-command operator harnesses and separate build-only verification workflow added; verify harness CI and execute physical desktop checks.
- T012: review actual evidence and obtain owner approval. Phase 002 plan prepared only; no implementation until gate closure.
- Maintenance follow-up: update deprecated Node.js 20 action versions in a separately validated change; non-blocking runner warning for the accepted candidate.
- Start at README CURRENT DEVELOPMENT PLAN and `docs/PHASE-001.md`. No merge, release or crate publication without acceptance.
