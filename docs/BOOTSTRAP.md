# Repository bootstrap and Phase 001 handoff

Target: `learn-rust-with-me/iced-component-studio`.
Checkpoint: `PHASE001_SOURCE_IMPORTED — CI_ACCEPTANCE_PENDING` (2026-12-14).

## 1. Repository bootstrap resolved

- Repository ID 1495737430; public; default branch main; connector reports push permission.
- Initial main commit: `2dccb95fe32a3e492c63bb253ad398c0251d95c7`. Existing README, Rust gitignore and Apache license were present.
- Retain existing LICENSE and gitignore rules. Import candidate on feature branch `001-component-foundation`.
- Do not force push, merge, create a release or publish to crates.io. Use a draft PR if base and head are verified.

## 2. Local validation

On a machine with Rust stable and native prerequisites, execute:

```bash
cargo fmt --all
cargo check --locked --workspace --all-targets
cargo test --locked --workspace --all-targets
cargo build --locked -p component-gallery
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Fix real compiler diagnostics, preserve the committed Cargo.lock unless a justified dependency change is required, and run the strict checks above. The initial verified lockfile was imported from the baseline CI artifact. See docs/VALIDATION.md for the exact artifact and SHA evidence.

## 3. Acceptance

Verify exact-head workflow and jobs on both Windows and Linux, CPU build/test, GPU compile, Clippy, rustfmt, committed Cargo.lock. Record run URLs and HEAD SHA. GPU compile is not GPU runtime acceptance. Perform physical desktop UAT (`docs/UAT.md`) and record real evidence; review the Phase 001 checklist and request approval. Never mark unexecuted tests PASS.
