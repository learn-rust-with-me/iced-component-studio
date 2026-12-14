# Desktop UAT — Phase 001 (operator handoff)

**Candidate:** `8896b3d7c5177671c812ff50aa9a7569b9eb14b1` (check the README accepted-candidate pointer before executing if a newer source fix supersedes this candidate).
**Status:** NOT RUN on Windows and Linux. This document and the blank report are preparation, not runtime evidence. A CI pass or a screenshot alone is not a desktop pass.

## One-command operator harness (recommended)

From an updated checkout of branch `001-component-foundation` containing the harness, with Git and Rust via rustup and native build prerequisites already installed (see README):

Windows PowerShell:
```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\uat-windows.ps1
```

Linux graphical desktop:
```bash
bash scripts/uat-linux.sh
```

Add `-Gpu` (Windows) or `--gpu` (Linux) only on a GPU-capable machine to include forced WGPU launch. The process-scoped Windows execution-policy argument does not change machine policy. Read the manual matrix below before launching; complete Gallery cases, close Gallery, then complete Consumer and close it. GPU mode additionally opens the GPU Gallery. The harness prints `UAT_ROOT` and evidence directory, creates a separate local clone at the fixed accepted SHA, installs the pinned Rust toolchain if needed (requires network and disk), builds with `--locked`, records executable hashes, system metadata and per-command logs/exit codes, and preserves before/after SHA and tracked status. It never switches or modifies your development checkout. It does not install system packages, run as administrator, initialize the optional UI UX submodule, collect private clipboard contents, take screenshots, upload anything, or mark UAT PASS. If the candidate is missing from a shallow checkout, fetch full history first (`git fetch --unshallow` when appropriate). If prerequisites fail, retain the logs and stop.

The `evidence` directory contains `session.txt`, `commands.tsv`, `system.txt`, before/after source/lock checks, build and runtime logs, executable digests, and `UAT-REPORT.md` copied from the blank template. The CPU Gallery hash is recorded before the optional GPU build may replace its executable. Complete the report and add sanitized screenshots/measurements after actual testing. Copy only the evidence folder to a persistent location before cleaning the temp directory; do not send the candidate checkout, target folder, or private log data. Temporary build output can be large. A failed or interrupted run may lack after-checks; do not treat that as successful integrity verification. Build exit 0 or harness exit 0 alone is not UAT PASS.

For development and CI, use `-PreflightOnly` / `--preflight-only` for source checks, or `-BuildOnly` / `--build-only` for actual builds without launching any application. These modes must leave all ten manual cases NOT RUN. The separate Operator Harness Validation workflow tests the missing-candidate guard and actual CPU/consumer/WGPU builds on both OSes without simulating a human.

The detailed manual commands below remain available for troubleshooting and individual case reruns.

## 1. Prerequisites and exact source (manual alternative)

Use a fresh checkout on a real Windows desktop and a real Linux desktop (X11 or Wayland). An SSH-only/headless server can build but cannot complete this UAT. Install Git, Rust via rustup, and Windows MSVC C++ Build Tools or Linux native dependencies from README. The reference CI toolchain is 1.100.1; record any difference. UI UX Pro Max/Python is optional for developers and unnecessary for running the app. Keep all logs and screenshots outside the repository. Do not enter private documents, credentials or personal clipboard contents.

Windows PowerShell (run each line in order; stop on a nonzero exit code):

```powershell
git clone --branch 001-component-foundation https://github.com/learn-rust-with-me/iced-component-studio.git iced-studio-uat
cd iced-studio-uat
$Candidate = '8896b3d7c5177671c812ff50aa9a7569b9eb14b1'
git checkout --detach $Candidate
if ($LASTEXITCODE -ne 0 -or (git rev-parse HEAD) -ne $Candidate) { throw 'Wrong candidate' }
if ((Get-FileHash Cargo.lock -Algorithm SHA256).Hash.ToLowerInvariant() -ne 'ada45c95a6bdaa1098632bdaaeba887a5f2e0573e63f9541c4b98c65c0ac4b0f') { throw 'Lockfile mismatch' }
git status --porcelain --untracked-files=no
rustup toolchain install 1.100.1 --profile minimal
rustc +1.100.1 -Vv
cargo +1.100.1 -V
$env:ICED_BACKEND = 'tiny-skia'
cargo +1.100.1 run --locked -p component-gallery
```

Linux graphical desktop (run in bash; stop on error):

```bash
set -e
git clone --branch 001-component-foundation https://github.com/learn-rust-with-me/iced-component-studio.git iced-studio-uat
cd iced-studio-uat
candidate=8896b3d7c5177671c812ff50aa9a7569b9eb14b1
git checkout --detach "$candidate"
test "$(git rev-parse HEAD)" = "$candidate"
echo 'ada45c95a6bdaa1098632bdaaeba887a5f2e0573e63f9541c4b98c65c0ac4b0f  Cargo.lock' | sha256sum -c -
test -z "$(git status --porcelain --untracked-files=no)"
rustup toolchain install 1.100.1 --profile minimal
rustc +1.100.1 -Vv
cargo +1.100.1 -V
ICED_BACKEND=tiny-skia cargo +1.100.1 run --locked -p component-gallery
```

PowerShell must also show an empty tracked-status listing before running. Record checkout SHA, lock SHA, OS/build, desktop session, scale, GPU and driver where present, Rust version, commands, exit status and observed results using [UAT-REPORT-TEMPLATE.md](UAT-REPORT-TEMPLATE.md). Stop if the pinned source or lock hash fails; do not regenerate Cargo.lock.

## 2. Manual matrix

Repeat on both OSes, with Tiny-Skia first. Save evidence per row. Mark each row PASS only after all its applicable steps succeed, FAIL for a defect, BLOCKED with reason for missing prerequisites, or NOT RUN. Do not silently skip a failed or unsupported keyboard/accessibility capability. A supported-platform gap requires remediation or explicit scope review before final approval.

| ID | Operator steps | Expected result | Initial |
|---|---|---|---|
| U01 | Launch at 1180×760; resize to around 720×520 and back; test normal and enlarged display scaling (record actual settings) | Wide view contains catalog/preview/inspector; compact mode exposes all three panes; no essential clipped or unreachable controls; selection and edited values survive | NOT RUN |
| U02 | Search `feedback`, then `BUTTON`, then an impossible query; clear search | 3 feedback results, 1 Button result, explicit no-match message, then 8 total | NOT RUN |
| U03 | Button: edit label, exercise all 4 variants and 3 sizes, hover/press/release; click enabled once, disable and click, enable again | Visible state changes; counter increments only while enabled; verify rendered target sizes against 44/48/56 logical px (not assumed from padding); no clipped label | NOT RUN |
| U04 | Text Input: edit field label/placeholder/value; type Vietnamese using an installed IME (e.g. “Tiếng Việt có dấu”), select and edit text; toggle checkbox from preview and inspector; move slider to 0 and 100 | Text and composition retained, focused field ring visible, checkbox stays synchronized, slider value and bounds correct | NOT RUN |
| U05 | Progress at 0, 65 and 100; Badge all 4 variants; edit Card title/body and Alert detail/status; switch Light/Dark | Percentage and completion text correct; meaningful status readable without color; edited content reflected in preview; no clipping | NOT RUN |
| U06 | Edit and copy Rust usage for each of the 8 components; paste into a plain editor and compare with displayed text, including quotes and Vietnamese text; validate each snippet in a scratch consumer view with matching State/Message | Clipboard contents match; escaped literals valid; consumer expressions compile with the documented context; no unsupported claim of copy success from the request label alone | NOT RUN |
| U07 | Navigate catalog, theme, preview and inspector by Tab/Shift+Tab; activate controls by keyboard (Enter/Space, arrows where applicable); inspect focus on both themes | Logical navigation, visible focus, operable native controls, disabled actions cannot be triggered; report missing support as a defect | NOT RUN |
| U08 | Capture representative Light/Dark states; measure foreground/background and essential control/focus contrast; test screen reader where available | Normal text ≥4.5:1 and essential UI/focus indicators target ≥3:1 where applicable; text status not color-only; document assistive-technology limitations. No automatic WCAG certification | NOT RUN |
| U09 | Exercise CPU launch and clean exit; if a suitable GPU exists, run forced WGPU command below and exercise theme/preview/resize; record adapter/driver evidence | CPU works; WGPU actually runs on identified hardware, not silent CPU fallback; record optional GPU as separate sub-result | NOT RUN |
| U10 | Launch independent consumer example below; verify initially disabled Save, enable, click, disable and click; Gallery reset after changing theme, search, selection and compact pane | Consumer works without Gallery; counter follows enabled state; reset restores preview defaults but preserves theme, search, selection and pane | NOT RUN |

## 3. Renderer and independent consumer checks

Close Gallery before switching renderer. In the same checkout, run the consumer example on Tiny-Skia:

Windows:
```powershell
$env:ICED_BACKEND = 'tiny-skia'
cargo +1.100.1 run --locked -p studio-ui --example consumer
# GPU-capable machine only: no fallback list
$env:ICED_BACKEND = 'wgpu'
cargo +1.100.1 run --locked -p component-gallery --features gpu
Remove-Item Env:ICED_BACKEND -ErrorAction SilentlyContinue
git status --porcelain --untracked-files=no
```

Linux:
```bash
ICED_BACKEND=tiny-skia cargo +1.100.1 run --locked -p studio-ui --example consumer
# GPU-capable machine only: no fallback list
ICED_BACKEND=wgpu cargo +1.100.1 run --locked -p component-gallery --features gpu
git status --porcelain --untracked-files=no
```

Do not count the WGPU feature flag alone as a GPU result. Iced 0.14's fallback compositor accepts `ICED_BACKEND`; a single `wgpu` preference is rejected by Tiny-Skia rather than silently falling back. Confirm the actual GPU adapter/driver (Windows Task Manager GPU engine / dxdiag or Linux system/driver tools); software adapters do not prove hardware acceleration. Missing GPU or driver is BLOCKED for GPU runtime, not a CPU failure. Record both exit codes and any crash. Use a separate scratch copy for editing snippets; the original candidate must remain clean. Recheck lockfile SHA after the run.

Upstream implementation references: [renderer fallback](https://github.com/iced-rs/iced/blob/0.14.0/renderer/src/fallback.rs), [WGPU selection](https://github.com/iced-rs/iced/blob/0.14.0/wgpu/src/window/compositor.rs), [Tiny-Skia selection](https://github.com/iced-rs/iced/blob/0.14.0/tiny_skia/src/window/compositor.rs).

## 4. Evidence and gate

Fill a separate copy of the report per OS. Include screenshots of the tested states (redact sensitive content), clipboard comparisons, exit status and reproducible steps for every defect. Submit only sanitized evidence. Missing cases remain NOT RUN/BLOCKED. T011 requires review of actual evidence on both desktops, including any documented scope decisions on optional GPU and accessibility gaps; T012 requires owner approval. No merge, release or Phase 002 implementation before the foundation gate is closed.
