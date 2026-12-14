# Design system

Canonical source: `crates/studio-ui/design-tokens.json`. `build.rs` generates `studio_ui::tokens` at build time. `studio_theme(Mode::Light/Dark)` maps tokens to Iced semantic palettes. Iced extended palette handles widget state colors; visual contrast still requires rendered testing.

Layout: top header, searchable left navigation (232 logical px), flex preview, properties/code inspector (340 logical px). Native responsive body uses three panels at available width >= 1040, and Catalog/Preview/Inspector navigation below that threshold. Initial window 1180×760, requested minimum 720×520. Actual layout and scaling are still subject to desktop UAT.

Components: Button, Text Input, Checkbox, Slider, Progress, Badge, Card, Alert. Button variants Primary/Secondary/Success/Danger; sizes Small/Medium/Large; disabled by omitting message. Caller owns all state. Semantic status must include meaningful words, not only color.

Accessibility: 4.5:1 base text target; keyboard/focus, control contrast, screen-reader behavior and IME are pending manual verification. Native Iced widgets are preferred; WCAG conformance is not certified.

## UI UX Pro Max design guidance
Development-time research is available from the pinned upstream tool; see `docs/UI-UX-PRO-MAX.md`. Adopt a desktop-oriented, restrained visual style and clear navigation, preview and inspector hierarchy. Preserve existing theme and component behavior while refining UI. Use semantic tokens for states, sizes and spacing, visible focus and labels, readable contrast, keyboard navigation, and testing at supported window sizes and display scaling. Favor native widget behavior; motion is optional, nonessential and reduced when possible. Apply suggestions only after validating them against Iced 0.14 and the existing token schema. Do not use a second token system or claim the tool's guidance is a rendered audit.

## Applied professional upgrade (candidate)

Evidence: UI UX Tooling Smoke run 49202951982, Linux job 151364519566, and matching Windows/PR jobs at c4e2923. Upstream suggested Minimalism & Swiss Style, clear hierarchy, high readability, indigo, and visible focus. Its FAQ landing-page pattern, CSS snippets and remote font recommendation are not appropriate to a native component gallery and were not adopted. Use system sans-serif and mono only for code/values, no remote fonts. Canonical JSON adds `control` and `layout` dimensions; keeps semantic success/danger colors and adopts indigo primary in both modes. Iced native extended palette derives surfaces. Button target heights are 44/48/56 (padding-based; verify rendered hit areas); native pressed/disabled styles, visible text input focus ring, labeled checkbox, slider bounds, progress completion text, subtle semantic badge/alert surfaces and consistent panel/card radius. Actual keyboard focus coverage, contrast and physical appearance require UAT. No web runtime, animation framework or added Cargo dependency.
