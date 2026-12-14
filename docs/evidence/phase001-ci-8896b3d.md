# Phase 001 — locked CI acceptance evidence

Date: 2026-12-14 (GitHub logs UTC).
Repository: learn-rust-with-me/iced-component-studio.
Development branch: 001-component-foundation.
Candidate: `8896b3d7c5177671c812ff50aa9a7569b9eb14b1`.
Candidate Git tree: `b4704de6610547f0661fb0586da1e6122ef66449`.
Main/base: `2dccb95fe32a3e492c63bb253ad398c0251d95c7` (unchanged).
PR #1: open, draft. GitHub's synthetic proposed-merge commit `68b8ba336f589d1aed11f05afec32aef182d8e40` has parents main and candidate, and exactly the candidate Git tree. No real merge occurred.

## Workflow and job evidence

All three workflow API records report completed/success and head_sha equal to the candidate. The push build jobs checked out the candidate itself; the PR build jobs checked out the synthetic proposed merge whose tree was verified identical. All eight job API records report completed/success. Full logs for all eight jobs were inspected; build logs recorded checkout SHA and test results, lock jobs recorded SHA-256, smoke jobs confirmed installation, idempotence and design-system search.

| Workflow (run) | Job | Result |
|---|---|---|
| [Push CI 49204508224](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204508224) | [151369531062 — shared lock](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204508224/job/151369531062) | PASS |
| same | [151369651390 — Linux](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204508224/job/151369651390) | PASS |
| same | [151369651455 — Windows](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204508224/job/151369651455) | PASS |
| [PR CI 49204516198](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204516198) | [151369556794 — shared lock](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204516198/job/151369556794) | PASS |
| same | [151369684103 — Linux](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204516198/job/151369684103) | PASS |
| same | [151369684108 — Windows](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204516198/job/151369684108) | PASS |
| [UI UX smoke PR 49204516229](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204516229) | [151369556735 — Windows](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204516229/job/151369556735) | PASS |
| same | [151369556971 — Linux](https://github.com/learn-rust-with-me/iced-component-studio/actions/runs/49204516229/job/151369556971) | PASS |

Each of four Rust validation jobs passed CPU check, workspace all-targets tests (6 Gallery + 5 studio-ui; example harness 0 tests), CPU Gallery executable build, all-features/GPU compile check, strict Clippy `-D warnings` and Rustfmt check. Independent consumer example compiled through all-targets. Eleven distinct unit tests, 44 successful executions, no failures or ignored tests; not a desktop interaction test. Rust/Cargo 1.100.1 recorded in lock jobs. No Rust compilation errors in the reviewed validation logs. GitHub runner warning: Node.js 20 action versions checkout@v4 and download-artifact@v4 are deprecated and forced to Node.js 24; non-blocking, track action maintenance separately rather than changing the accepted candidate.

## Lockfile and toolchain

- Cargo.lock Git blob `2b92afbe98c00d5f8f0e9380ea0f3fcd08a2eeb5`, unchanged from independently verified baseline artifact.
- SHA-256 recorded by both lockfile jobs: `ada45c95a6bdaa1098632bdaaeba887a5f2e0573e63f9541c4b98c65c0ac4b0f`.
- Both matrices required tracked lockfile and used locked Cargo commands; no dependency change.
- Iced 0.14.0; UI UX Pro Max v2.15.0 pinned upstream `a38d04c3d5c298c851dbe5e6ee1965ee3de42cb5`. Both smoke logs confirmed correct pin, reinstall no-op and Minimalism & Swiss Style design result.
- Original unused Theme import and slider float-literal fallback warning fixed; strict gates passed without suppressing the warnings.

## Decision

T009 PASS and T010 PASS for the candidate above. UI UX tooling PASS. The CI evidence is tied to the candidate and identical proposed-merge tree, not an assertion about an unexecuted future commit. This evidence/handoff update changes documentation only; any later documentation HEAD has separate CI status, even if all code, lockfile, workflows, and submodule Git blobs are unchanged.

T011 actual desktop UAT: NOT RUN (Windows/Linux; GPU compile does not prove GPU launch). T012 final foundation acceptance: pending operator evidence and owner approval. See [UAT](../UAT.md), [blank report](../UAT-REPORT-TEMPLATE.md), [Phase 002 planning](../PHASE-002.md). No WCAG certification, no merge main, no release, no publication and no Phase 002 implementation.
