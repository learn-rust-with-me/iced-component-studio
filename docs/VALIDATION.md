# Validation evidence (source package and repository import)

## Executed checks during source-package preparation
- Parsed all three Cargo TOML manifests; both workspace members exist.
- Parsed canonical token JSON; required groups, color format and size range checked.
- Independently calculated base text contrast (token values only): Light 14.68:1; Dark 15.36:1. Both exceed 4.5:1; this does not establish rendered UI accessibility.
- Parsed workflow YAML and verified Windows/Linux matrix.
- Verified eight public component definitions and matching Gallery usage by source inspection.
- Source package ZIP integrity passed; original Rust source and manifest content preserved in bootstrap ZIP.

## 2026-12-14 repository import
- Previous repository lookup returned HTTP 404; repository creation was not exposed by the connector. This historical blocker has been resolved: repository ID 1495737430, push permission true, main base commit `2dccb95fe32a3e492c63bb253ad398c0251d95c7`.
- The supplied bootstrap ZIP is the source for this import. Preserve the existing LICENSE and extend existing gitignore rules rather than discard them. Update README, ROADMAP, BOOTSTRAP, VALIDATION and task checkpoint for repository access.
- Workflow resolves a single shared Cargo.lock artifact, uses locked checks on both OSes and explicitly builds the CPU gallery executable; includes strict rustfmt and Clippy gates.
- Current environment has no Cargo or gh executable. No compiler diagnostics obtained locally and no compile fixes verified during import.
- Rust compile, formatting, tests, Clippy, exact-head CI, GPU launch, clipboard runtime and physical Windows/Linux UAT remain unaccepted until evidence is collected. No release before acceptance.

Reference APIs reviewed during source preparation: Iced 0.14.0 docs. See README and ROADMAP for the next checkpoint.

## Process simplification (2026-12-14)
- Owner requested removal of Spec Kit. Its setup and convergence requirements are cancelled, not passed.
- Requirements and acceptance criteria are consolidated in `docs/PHASE-001.md`. Rust source, Cargo manifests, design tokens, CI and manual UAT checklist are preserved unchanged. Build acceptance still requires evidence.

## UI/UX tooling integration (2026-12-14)
- Upstream: nextlevelbuilder/ui-ux-pro-max-skill, tag v2.15.0, commit `a38d04c3d5c298c851dbe5e6ee1965ee3de42cb5` (MIT); pinned via Git submodule, not a Rust dependency.
- The Codex destination and upstream search CLI were inspected at that ref. A project-local installer copies tracked release assets, preserves the upstream license, and adapts only the Claude-specific search path to the documented Codex directory. No global install, remote font fetch, runtime scripting or changes to the Rust component implementation.
- Separate Windows/Linux smoke workflow authored for submodule checkout, local install and search commands. Actual execution and design-system search output remain pending evidence; no rendered UI acceptance claimed. Phase 001 Rust CI and UAT gates remain unchanged.

## Exact-head baseline c4e2923844cb826eb0d38cee032dfc54cf35652f

- UI UX Tooling Smoke: push run 49202951982 (jobs 151364519566 Linux, 151364519952 Windows) and PR run 49202956508 (jobs 151364532433 Linux, 151364532745 Windows): 4/4 success. Logs confirm pinned installation, idempotence, UX and design-system searches, tracked sources untouched. The search returned Minimalism & Swiss Style, indigo, strong type hierarchy and readable contrast; FAQ/landing-page pattern and web font recommendations rejected for native desktop.
- Component Studio CI: push run 49202951986 and PR run 49202956503: lockfile jobs success, four validation jobs failed solely at strict Clippy (unused import Theme in app main.rs:6); all four CPU check, 8 tests, CPU build, GPU compile steps passed; Rustfmt skipped. No full CI acceptance yet.
- Both lockfile artifacts (16712944408 and 16712294444) have archive digest sha256:45a0408c121e603af073fbd3fc7036df961498d96e02d7ef9a1ba17184e2c054. Downloaded first archive and independently verified digest; extracted Cargo.lock SHA-256 ada45c95a6bdaa1098632bdaaeba887a5f2e0573e63f9541c4b98c65c0ac4b0f, Git blob 2b92afbe98c00d5f8f0e9380ea0f3fcd08a2eeb5, 331 packages, Iced 0.14.0. Pending commit of exact bytes.
- Native upgrade source candidate: remove unused Theme import, adopt tokenized dimensions, indigo accent, native control styling, editable preview fields, responsive three-pane/compact UI, additional regression tests. Source inspection only at this point. A temporary read-only CI handoff emits verified public lockfile and Rustfmt output; remove after importing those exact blobs. Existing strict CI and UAT gates remain. No physical UAT performed.

## Read-only handoff and committed lockfile
- Candidate `bf290e8afa4186579397ef720f935e34b9546c7f`, workflow 49204189601: lock retrieval job 151368478926 and formatting job 151368478872 both completed successfully. The lock artifact was verified against the independent SHA-256 and Git blob, and the exact Cargo.lock bytes were transferred through the logs (38 contiguous chunks; blob 2b92afbe98c00d5f8f0e9380ea0f3fcd08a2eeb5). All seven tracked Rust source blobs were reconstructed and their Git SHA matched the formatted runner output. `cargo fmt --all -- --check` succeeded in the formatting job. The temporary read-only workflow is removed; no CI write permission granted.
- UI UX Tooling Smoke PR run 49204195073 (jobs 151368495830 Linux and 151368495997 Windows) success at the native upgrade candidate. Original pinned tooling unchanged.
- CI now requires a committed Cargo.lock and uses the same locked dependency graph for Windows/Linux. Full locked CI, Clippy and actual desktop UAT must still pass on the new commit. The runtime changes are not visually accepted yet.

## Slider lint remediation
- Upgrade candidate bf290e8afa4186579397ef720f935e34b9546c7f, push CI 49204189524 jobs 151368603355 (Linux) and 151368603376 (Windows): CPU check, 11/11 tests (6 gallery + 5 studio-ui), CPU executable build, GPU check passed. Strict Clippy failed on `float-literal-f32-fallback` at `.step(1.0)` in `components.rs`; the PR Linux job 151368541297 reproduced the same issue. Corrected to `.step(1.0_f32)` on the formatted committed candidate; no allow attributes or gate changes. New CI must verify.
- Locked candidate 6a83c53e9ba626a2f5457887ce4d2a32a13b9a41: both lockfile jobs (151368953839 / 151368971210) recorded the exact expected Cargo.lock SHA-256. UI UX Tooling Smoke PR run 49204339053 (jobs 151368971355 and 151368971543) PASS; logs confirm pinned install, idempotence and design-system result on both OSes. No runtime UAT performed.

## Final locked CI candidate acceptance
- Candidate `8896b3d7c5177671c812ff50aa9a7569b9eb14b1`: all three workflows 49204508224, 49204516198, 49204516229 completed/success; eight jobs passed. Four Rust jobs each passed 11 tests, CPU check/build, GPU compile, strict Clippy and Rustfmt. No additional remediation necessary. Both lockfile jobs verified the unchanged SHA. Proposed-merge tree equals candidate; no main merge.
- Detailed evidence, job links, scope and non-blocking runner warning: [phase001-ci-8896b3d](evidence/phase001-ci-8896b3d.md). T009/T010 PASS for that exact candidate. No claim for a later unexecuted documentation HEAD.
- Operator UAT and blank report prepared; all actual UAT statuses remain NOT RUN. Phase 002 native forms plan prepared only. T011/T012 pending; no merge/release.

## Operator handoff revalidation
- Exact-head b72ea46: 3/3 workflows, 8/8 jobs PASS (44 unit test executions). Proposed-merge tree identical. See [operator handoff evidence](evidence/phase001-operator-handoff-b72ea46.md).
- New native shell operator harnesses collect actual build/launch logs and hashes; separate CI build-only validation pending. No actual Windows/Linux desktop run, operator interaction or UAT PASS claimed. Candidate 8896b3d and Cargo.lock preserved.

- First operator harness workflow run 49206251300 at b345e9d failed before job creation: malformed duplicate PowerShell block in generated YAML. Repaired only the workflow and recorded this failure; validation remains pending until real jobs run.
