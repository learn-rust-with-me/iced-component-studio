# Repository bootstrap and Phase 001 handoff

Target: `learn-rust-with-me/iced-component-studio`.
Checkpoint: `PHASE001_SOURCE_IMPORT — CI_AND_SPEC_KIT_ACCEPTANCE_PENDING` (2026-12-14).

## 1. Repository bootstrap resolved

- Repository ID 1495737430; public; default branch main; connector reports push permission.
- Initial main commit: `2dccb95fe32a3e492c63bb253ad398c0251d95c7`. Existing README, Rust gitignore and Apache license were present.
- Retain existing LICENSE and gitignore rules. Import candidate on feature branch `001-component-foundation`.
- Do not force push, merge, create a release or publish to crates.io. Use a draft PR if base and head are verified.

## 2. Official Spec Kit + local validation

Follow the Codex section in README.md and official installation guide https://github.github.com/spec-kit/installation.html . Commit or back up the existing candidate before `specify init --here --force`, inspect changes and retain the existing feature specifications and constitution. Record installed version and analysis output. On a machine with Rust stable and native prerequisites:

```bash
cargo fmt --all
cargo generate-lockfile
cargo check --locked --workspace --all-targets
cargo test --locked --workspace --all-targets
cargo build --locked -p component-gallery
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Fix real compiler diagnostics and commit Cargo.lock. If local Rust is unavailable, the first push can generate a shared lockfile through CI; retrieve and review artifact `shared-cargo-lock`, commit it, fix diagnostics from the job logs and rerun CI. A generated-but-uncommitted lockfile is not an acceptance result. The strict rustfmt gate can fail until initial formatting is completed.

## 3. Acceptance

Verify exact-head workflow and jobs on both Windows and Linux, CPU build/test, GPU compile, Clippy, rustfmt, committed Cargo.lock. Record run URLs and HEAD SHA. GPU compile is not GPU runtime acceptance. Perform physical desktop UAT (`docs/UAT.md`) and record real evidence; run Spec Kit converge and request approval. Never mark unexecuted tests PASS.
