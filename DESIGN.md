# Design system

Canonical source: `crates/studio-ui/design-tokens.json`. `build.rs` generates `studio_ui::tokens` at build time. `studio_theme(Mode::Light/Dark)` maps tokens to Iced semantic palettes. Iced extended palette handles widget state colors; visual contrast still requires rendered testing.

Layout: top header, searchable left navigation (220 px), flex preview, properties/code inspector (350 px). Initial target 1180×760 desktop; no compact-mode guarantee.

Components: Button, Text Input, Checkbox, Slider, Progress, Badge, Card, Alert. Button variants Primary/Secondary/Success/Danger; sizes Small/Medium/Large; disabled by omitting message. Caller owns all state. Semantic status must include meaningful words, not only color.

Accessibility: 4.5:1 base text target; keyboard/focus, control contrast, screen-reader behavior and IME are pending manual verification. Native Iced widgets are preferred; WCAG conformance is not certified.
