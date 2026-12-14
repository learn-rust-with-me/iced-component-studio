# Phase 001 — Component Foundation
**Phase**: 001-component-foundation | **Status**: locked CI accepted at 8896b3d; desktop UAT and final approval pending

## User stories
- US1 (P1): As a Rust developer, I can import eight reusable controls in a separate Iced app without importing the Gallery.
- US2 (P1): As a developer, I can search the catalog, select a component, change supported properties, and interact with a preview.
- US3 (P1): As a developer, I can copy Rust usage for the selected component to integrate it in my application.
- US4 (P2): As a designer, I can switch light/dark themes and reset preview properties.

## Functional requirements
- FR-001: Eight components: action button, labeled text input, checkbox, range slider, progress, badge, card, alert.
- FR-002: Button has 4 semantic variants, 3 sizes and disabled behavior; caller message is optional.
- FR-003: Gallery filters by case-insensitive name/category and shows an empty-result state.
- FR-004: Gallery exposes applicable properties and visible preview state; no persistent storage in v0.1.
- FR-005: Clipboard copies Rust usage; examples requiring caller state/message identify this context; no claim that a fragment is a standalone program.
- FR-006: Light/dark themes use one canonical token JSON file, with Rust constants generated during build.
- FR-007: Percentage inputs are finite and bounded at 0–100; non-finite values become zero.
- FR-008: Reset restores preview state while preserving selected component, search, theme and compact pane.
- FR-009: CPU-only is the default; optional GPU compile path is supported.
- FR-010: Native responsive gallery uses three panes at sufficient width and compact Catalog/Preview/Inspector navigation otherwise; all eight previews have editable applicable properties and matching Rust usage.

## Acceptance scenarios
- AC-01: Build the separate consumer example and exercise checkbox + button; disabled action must not change counter.
- AC-02: Search `feedback` yields progress, badge, alert. Empty/no-match query is handled.
- AC-03: Select button, choose Danger/Large, disable it; preview changes, counter cannot increment, snippet contains correct variant, size and `None`.
- AC-04: Slider and checkbox update state; progress clamps invalid values; explicit labels remain visible.
- AC-05: Copy and paste the displayed Rust usage into an editor; compare clipboard to snippet; validate in a consumer.
- AC-06: Switch theme; test text contrast, visual controls, keyboard navigation and focus in both themes; reset preserves selection/theme.
- AC-07: Run CI on Windows/Linux; check optional GPU configuration; manual desktop launch on both OSes.

## Scope decisions
Local-first, no database, no web UI, no drag/drop builder, no code-file export beyond snippets, no external publishing, no screen-reader conformance claim. Initial window target 1180 x 760, requested minimum 720 x 520. Adaptive native layout is a candidate until runtime UAT.

## Development checklist
Source implementation candidate (checked means file authored, NOT acceptance):
- [x] T001 Establish Cargo workspace and two packages (FR-001, FR-009).
- [x] T002 Define canonical design tokens, token generator and themes (FR-006).
- [x] T003 Implement 8 generic-message components and numeric bounds (FR-001/002/007).
- [x] T004 Implement catalog/search, preview and property controls (FR-003/004).
- [x] T005 Implement snippets, clipboard and reset (FR-005/008).
- [x] T006 Author unit tests and consumer example (AC-01–06).
- [x] T007 Author shared-lockfile CI and UAT checklist (AC-07).

Acceptance gates (must be executed; no fabricated PASS):
- T008 — Cancelled by owner; process tooling no longer required.
- [x] T009 Compile, test, Clippy, Rustfmt and committed locked graph: PASS at candidate 8896b3d.
- [x] T010 Exact-head Windows/Linux CI and identical proposed-merge tree: PASS (3/3 workflows, 8/8 jobs).
- [ ] T011 Perform desktop UAT incl. clipboard, all variants, keyboard/focus and Vietnamese IME on both systems. One-command operator harness prepared; build-only CI does not close this gate.
- [ ] T012 Record evidence, review acceptance checklist and approve v0.1 acceptance; no release before approval.

Repository creation and access blocker resolved on 2026-12-14. Import candidate on feature branch; T009/T010 accepted for candidate 8896b3d. T011/T012 remain pending. See [CI evidence](evidence/phase001-ci-8896b3d.md), [operator UAT](UAT.md) and [Phase 002 plan](PHASE-002.md).
