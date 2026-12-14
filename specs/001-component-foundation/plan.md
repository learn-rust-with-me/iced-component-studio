# Implementation Plan: Component Foundation

## Technical context
Rust stable, edition 2024, Iced 0.14.0, Cargo workspace. Tiny-Skia baseline, optional `gpu` feature adds WGPU. No service or network at runtime. Target Windows/Linux. Spec Kit integration intended for Codex.

## Architecture
- `crates/studio-ui`: public components, theme and compile-time tokens. No gallery dependencies.
- `apps/component-gallery`: search registry, app state, messages, preview, properties and clipboard.
- `crates/studio-ui/examples/consumer.rs`: independently runnable integration example.
- `design-tokens.json` (inside studio-ui): canonical token schema; `build.rs` generates typed constants.
- CI: Windows and Ubuntu; CPU tests and all-features compile checks. CI is not physical UAT.

## Constitution check
Library-first, tokens and ownership implemented by design. Accessibility and portability are targets until the documented acceptance scenarios execute. No release.

## Verification
`cargo fmt --all`; `cargo check --workspace --all-targets`; `cargo test --workspace --all-targets`; `cargo check --workspace --all-targets --all-features`; `cargo clippy --workspace --all-targets --all-features`; manual UAT checklist. Generate and commit Cargo.lock on first verified build, then adopt `--locked` in CI.
