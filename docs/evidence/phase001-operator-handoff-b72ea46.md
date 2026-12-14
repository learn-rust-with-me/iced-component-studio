# Phase 001 — handoff CI revalidation and operator harness

2026-12-14. Handoff `b72ea46b6a49563c07447f7e085592962a515bf6` independently verified against accepted runtime candidate `8896b3d7c5177671c812ff50aa9a7569b9eb14b1`. The handoff modified eight documentation files only; all runtime/lock/workflow Git blobs were unchanged. Proposed-merge `907bd0a8a8f6fd7b9fed114dc7e76e6c4fdfb962` has the same tree `386ac2bc1f74b5d2be0ec1cc256d7e816f77b46f` as the handoff; main unchanged.

| Run | Job IDs | Outcome |
|---|---|---|
| [49205006372](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49205006372) | 151371116470 (lock), 151371205167 (Windows), 151371205329 (Linux) | 3/3 PASS |
| [49205010943](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49205010943) | 151371132210 (lock), 151371246424 (Linux), 151371246430 (Windows) | 3/3 PASS |
| [49205010954](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49205010954) | 151371132443 (Windows), 151371132936 (Linux) | 2/2 PASS |

All eight job logs inspected. Four Rust validation jobs each passed 11 tests, CPU check/build, all-features GPU compile, strict Clippy and formatting. 44 successful test executions, no compiler errors. Both lock jobs recorded the expected SHA-256 `ada45c95a6bdaa1098632bdaaeba887a5f2e0573e63f9541c4b98c65c0ac4b0f`. UI UX Pro Max pinned install/reinstall and design-system search passed on both OSes. Node.js 20 action deprecation warning remains non-blocking.

## Operator harness change

New shell-only operator runners use a separate local clone at the accepted SHA; verify the lockfile and clean tracked source before/after, pin CI toolchain, build actual Gallery/Consumer and optional WGPU, record binary SHA-256, native command logs/exit codes and limited system metadata, and leave manual report blank. No administrator operations, automatic uploads, screenshot automation, changes to accepted source or dependency graph. A separate read-only workflow executes actual build-only mode on both OSes and checks missing-candidate rejection. Its results are not physical UAT evidence. At this commit's creation harness CI is pending.

Actual operator Windows/Linux UAT: **NOT RUN**. T011/T012 remain open. No source change needed based on available CI logs.
