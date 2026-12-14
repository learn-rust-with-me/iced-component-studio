# Tasks: 001 Component Foundation

Source implementation candidate (checked means file authored, NOT acceptance):
- [x] T001 Establish Cargo workspace and two packages (FR-001, FR-009).
- [x] T002 Define canonical design tokens, token generator and themes (FR-006).
- [x] T003 Implement 8 generic-message components and numeric bounds (FR-001/002/007).
- [x] T004 Implement catalog/search, preview and property controls (FR-003/004).
- [x] T005 Implement snippets, clipboard and reset (FR-005/008).
- [x] T006 Author unit tests and consumer example (AC-01–06).
- [x] T007 Author shared-lockfile CI and UAT checklist (AC-07).

Acceptance gates (must be executed; no fabricated PASS):
- [ ] T008 Initialize official Spec Kit integration locally; verify active feature and run consistency analysis.
- [ ] T009 Generate Cargo.lock, format, compile, test, clippy, fix failures, commit lockfile; CI already configured to use --locked.
- [ ] T010 Run exact-head Windows/Linux CI on a committed Cargo.lock with CPU tests and GPU compile checks.
- [ ] T011 Perform desktop UAT incl. clipboard, all variants, keyboard/focus and Vietnamese IME on both systems.
- [ ] T012 Record evidence, run Spec Kit converge and approve v0.1 acceptance; no release before approval.

Repository creation and access blocker resolved on 2026-12-14. Import candidate on feature branch; T008–T012 remain pending. See `docs/BOOTSTRAP.md`.
