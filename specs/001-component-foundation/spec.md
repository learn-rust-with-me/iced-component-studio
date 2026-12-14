# Feature Specification: Reusable Component Foundation
**Feature**: 001-component-foundation | **Status**: implementation candidate, not accepted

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
- FR-008: Reset restores preview state while preserving selected component, search and theme.
- FR-009: CPU-only is the default; optional GPU compile path is supported.

## Acceptance scenarios
- AC-01: Build the separate consumer example and exercise checkbox + button; disabled action must not change counter.
- AC-02: Search `feedback` yields progress, badge, alert. Empty/no-match query is handled.
- AC-03: Select button, choose Danger/Large, disable it; preview changes, counter cannot increment, snippet contains correct variant, size and `None`.
- AC-04: Slider and checkbox update state; progress clamps invalid values; explicit labels remain visible.
- AC-05: Copy and paste the displayed Rust usage into an editor; compare clipboard to snippet; validate in a consumer.
- AC-06: Switch theme; test text contrast, visual controls, keyboard navigation and focus in both themes; reset preserves selection/theme.
- AC-07: Run CI on Windows/Linux; check optional GPU configuration; manual desktop launch on both OSes.

## Scope decisions
Local-first, no database, no web UI, no drag/drop builder, no code-file export beyond snippets, no external publishing, no screen-reader conformance claim. Initial supported preview target: desktop window 1180 x 760 or larger; compact layout is a later feature.
