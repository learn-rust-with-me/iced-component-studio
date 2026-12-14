# Design system

Canonical source: `crates/studio-ui/design-tokens.json`. `build.rs` generates `studio_ui::tokens` at build time. `studio_theme(Mode::Light/Dark)` maps tokens to Iced semantic palettes. Iced extended palette handles widget state colors; visual contrast still requires rendered testing.

Layout: top header, searchable left navigation (220 px), flex preview, properties/code inspector (350 px). Initial target 1180×760 desktop; no compact-mode guarantee.

Components: Button, Text Input, Checkbox, Slider, Progress, Badge, Card, Alert. Button variants Primary/Secondary/Success/Danger; sizes Small/Medium/Large; disabled by omitting message. Caller owns all state. Semantic status must include meaningful words, not only color.

Accessibility: 4.5:1 base text target; keyboard/focus, control contrast, screen-reader behavior and IME are pending manual verification. Native Iced widgets are preferred; WCAG conformance is not certified.

## UI UX Pro Max design guidance
Development-time research is available from the pinned upstream tool; see `docs/UI-UX-PRO-MAX.md`. Adopt a desktop-oriented, restrained visual style and clear navigation, preview and inspector hierarchy. Preserve existing theme and component behavior while refining UI. Use semantic tokens for states, sizes and spacing, visible focus and labels, readable contrast, keyboard navigation, and testing at supported window sizes and display scaling. Favor native widget behavior; motion is optional, nonessential and reduced when possible. Apply suggestions only after validating them against Iced 0.14 and the existing token schema. Do not use a second token system or claim the tool's guidance is a rendered audit.
