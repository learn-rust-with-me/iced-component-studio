# Phase 002 — Form Controls (planning only)

**Status:** READY FOR REVIEW, implementation BLOCKED until Phase 001 T011/T012 are completed and approved. The candidate source and committed lockfile remain the baseline. No code changes, new dependencies, new branch or release are authorized by this planning document.

## Goals

Extend `studio-ui` from 8 to 14 reusable components/patterns (6 additions). Gallery must expose live preview, applicable editable properties, accurate Rust usage and reset. Keep consumer-owned State/Message, tokenized native Iced 0.14 widget styles, system fonts, both themes, compact layout and CPU baseline. No Spec Kit, web framework or runtime scripting.

## Planned work

| ID | Scope | Iced 0.14 direction | Acceptance |
|---|---|---|---|
| F002-01 | Select | `pick_list`, generic caller-owned options and selected value, visible label, optional placeholder | empty options, no selection, selection changes, disabled behavior if supported by native API; document any limitation |
| F002-02 | Radio Group | `radio`, shared selected value, caller-defined Copy/Eq options | exclusive selection, correct message, labels and empty option case |
| F002-03 | Switch | `toggler`, caller-owned bool, optional toggle handler | on/off, disabled state, visible label, exactly one event per action |
| F002-04 | Textarea | `text_editor`, caller-owned `Content` and Action/perform flow | multiline text, editing, wrapping, focus and Vietnamese IME; no hidden state or unnecessary clones |
| F002-05 | Validation field/pattern | compose labeled native fields with pure validation and explicit helper/error text | empty/invalid/valid transitions; no color-only error; validation result deterministic, no app-specific policy in library |
| F002-06 | Tooltip | native `tooltip` with bounded placement, concise supplementary help | hover placement near edges; no essential instructions available only on hover; document keyboard support limits |

Native API existence verified at Iced tag [0.14.0](https://github.com/iced-rs/iced/tree/0.14.0/widget/src): pick_list.rs, radio.rs, toggler.rs, text_editor.rs and tooltip.rs. The API signatures above are design direction, not implemented or tested wrappers. Check exact signatures and disabled/focus capabilities before writing each wrapper; preserve backwards compatibility with Phase 001.

## Implementation sequence

- F002-A: add library modules and pure validation/state regression tests; independent consumer example; no dependency changes by default.
- F002-B: extend catalog, property model and snippet generation with escaping tests, compact/wide layout, meaningful selection and reset tests.
- F002-C: review UI UX Pro Max guidance for forms, validation and accessible labels; apply only relevant recommendations in DESIGN.md and the canonical JSON; no remote assets.
- F002-D: locked Windows/Linux CPU check/test/build, optional GPU compile, strict Clippy, Rustfmt; require the complete Phase 001 regression set and all new tests. Perform actual Desktop UAT for new controls and rerun affected Phase 001 scenarios; do not equate compile with runtime.
- F002-E: record exact-head evidence, update README/ROADMAP and request approval. Do not merge main or publish/release without approval.

Out of scope: form builder drag/drop, external schema engine, async network validation, custom accessibility framework or dependency upgrades unless separately justified and approved.
