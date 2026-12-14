# Iced Component Studio

Thư viện component Rust + Iced 0.14 dùng lại được và desktop gallery để thử nghiệm giao diện. Phiên bản ứng viên 0.1.0. Không phụ thuộc backend; mặc định render bằng CPU, tùy chọn WGPU.

## CURRENT DEVELOPMENT PLAN

- Phase 001 scope and task checklist: `docs/PHASE-001.md`.
- Repository: `learn-rust-with-me/iced-component-studio` (public, existing LICENSE retained).
- Development branch: `001-component-foundation`; base branch: `main`.
- Checkpoint: `PHASE001_OPERATOR_HARNESS_ADDED — ACTUAL_UAT_PENDING` (2026-12-14).
- GitHub repository access verified (ID 1495737430, push permission true). Base commit: `2dccb95fe32a3e492c63bb253ad398c0251d95c7`. Import the Phase 001 bootstrap candidate without changing main or creating a release.
- T001–T007: source/docs authored and CI configuration prepared; no build acceptance claimed. T008: cancelled (process dependency removed by owner). T009/T010: PASS at accepted CI candidate; T011 desktop UAT NOT RUN; T012 final approval pending.
- UI/UX tooling: upstream UI UX Pro Max v2.15.0 pinned as a development-only submodule. Project-local Codex setup and smoke checks are provided; installation, idempotence and searches passed on both OSes at c4e2923. See `docs/UI-UX-PRO-MAX.md`.
- Exact-head baseline c4e2923: UI UX Tooling Smoke PASS (4/4 jobs); Rust CPU check, tests (8 per runner), build and GPU check PASS, strict Clippy FAIL (unused Theme import), Rustfmt skipped. See `docs/VALIDATION.md`.
- Native upgrade candidate: tokenized control/layout sizes, indigo accent, native states and explicit status, adaptive gallery panels, editable properties and matching snippets. No new Cargo dependency. Removed unused import; added regression tests.
- Cargo.lock: exact verified baseline artifact imported (331 packages; Git blob `2b92afbe98c00d5f8f0e9380ea0f3fcd08a2eeb5`). Read-only handoff run 49204189601 passed; Rustfmt output for all seven Rust source files imported. Temporary handoff workflow removed.
- Upgrade candidate bf290e8: CPU check, 11/11 tests, CPU executable build and GPU compile passed on both OSes in push run 49204189524. Strict Clippy found a new float-literal fallback warning in slider step; use `1.0_f32` (no lint suppression).
- Locked CI at 6a83c53: both lockfile jobs verified the expected SHA-256; UI UX Tooling Smoke PR run 49204339053 PASS (2/2).
- Accepted CI candidate: `8896b3d7c5177671c812ff50aa9a7569b9eb14b1`. Exact-head Push run 49204508224, PR proposed-merge run 49204516198, UI UX smoke run 49204516229: 3/3 workflows, 8/8 jobs, 44/44 executions of 11 distinct tests; strict Clippy and Rustfmt PASS. Proposed-merge tree identical to candidate. Evidence: [docs/evidence/phase001-ci-8896b3d.md](docs/evidence/phase001-ci-8896b3d.md).
- Previous handoff b72ea46 revalidated: runs 49205006372, 49205010943, 49205010954, 3/3 workflows and 8/8 jobs PASS. [Operator handoff evidence](docs/evidence/phase001-operator-handoff-b72ea46.md). Candidate unchanged; new harness CI must be verified separately.
- Next: verify the operator harness CI, then use the one-command Windows/Linux runners in [docs/UAT.md](docs/UAT.md) on actual desktops. Fill each generated UAT report and submit sanitized evidence. T011/T012 and [Phase 002](docs/PHASE-002.md) remain gated.
- Do not merge main, create a release or publish crates before acceptance and approval. See `docs/BOOTSTRAP.md`, `docs/VALIDATION.md` and `ROADMAP.md`.

## Chạy thử

Cài Rust stable (https://rustup.rs/). Ubuntu desktop cần môi trường đồ họa và các thư viện phát triển:

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libfontconfig1-dev libudev-dev
cargo run -p component-gallery
```

Windows: cài Rust MSVC và Visual Studio Build Tools (Desktop development with C++), mở PowerShell ở thư mục chứa Cargo.toml:

```powershell
cargo run -p component-gallery
```

Tùy chọn GPU (WGPU + Tiny-Skia): `cargo run -p component-gallery --features gpu`.
Ví dụ ứng dụng dùng library: `cargo run -p studio-ui --example consumer`.

## Dùng lại component

Thêm dependency đường dẫn tới library. Nếu consumer ở ngoài workspace, vẫn giữ workspace gốc của Studio vì crate kế thừa metadata/dependencies từ nó. Ví dụ:

```toml
[dependencies]
iced = { version = "=0.14.0", default-features = false, features = ["tiny-skia", "thread-pool", "x11", "wayland", "crisp"] }
studio-ui = { path = "../iced-component-studio/crates/studio-ui" }
```

Trong `view`, với `Message::Save` đã định nghĩa:

```rust
use studio_ui::{action_button, Size, Variant};

action_button("Save", Variant::Primary, Size::Medium, Some(Message::Save))
```

Trả về `Element<'_, Message>`. Truyền `None` nếu muốn disabled. Dùng `studio_theme(Mode::Light)` hoặc `Mode::Dark` trong application builder. Gallery hỗ trợ sao chép snippet; snippets là biểu thức dùng bên trong view, không phải một chương trình độc lập. Xem ví dụ hoàn chỉnh trong `crates/studio-ui/examples/consumer.rs`.

## Quy trình phát triển

Đọc checkpoint, chọn công việc tiếp theo trong ROADMAP, sửa mã Rust, thêm hoặc cập nhật test, chạy CI và ghi nhận kết quả thực tế. Không cần công cụ quản lý spec riêng. Dùng `docs/PHASE-001.md` làm checklist yêu cầu và nghiệm thu.

## Kiểm thử và nghiệm thu

```bash
cargo fmt --all
cargo check --locked --workspace --all-targets
cargo test --locked --workspace --all-targets
cargo check --locked --workspace --all-targets --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Cargo.lock đã được commit từ artifact được xác minh. CI yêu cầu lockfile được theo dõi bởi Git và cả hai nền tảng kiểm tra cùng một lockfile với `--locked`. Các gate Clippy và rustfmt nghiêm ngặt; chạy `cargo fmt --all` và xử lý lỗi/cảnh báo trước khi nghiệm thu. Kiểm tra thủ công theo `docs/UAT.md`; không coi compile/CI là UAT. Xem `docs/VALIDATION.md` và `ROADMAP.md`.

## UI UX Pro Max (tùy chọn cho thiết kế)

Công cụ hỗ trợ Codex khi thiết kế/review component; không phải thư viện Rust hay dependency runtime. Sau khi cài Git và Python 3.10+, chạy từ repository root:

```bash
git submodule update --init -- tools/ui-ux-pro-max
python -B scripts/setup_uiux.py
```

Linux có thể dùng `python3`, Windows có thể dùng `py -3`. Mở lại Codex để nhận skill `ui-ux-pro-max` trong `.agents/skills/`. Xem cách truy vấn, provenance và quy tắc áp dụng cho Iced trong `docs/UI-UX-PRO-MAX.md`. Không cần cài Node.js; Cargo build/test không cần submodule hoặc Python. Không áp dụng máy móc CSS, React hay stack web vào GUI Iced.

## Desktop UAT nhanh (Phase 001)

Sau khi checkout nhánh `001-component-foundation` mới nhất và cài Git/Rust/native build prerequisites:

Windows:
```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\uat-windows.ps1
```
Linux Desktop:
```bash
bash scripts/uat-linux.sh
```

Thêm `-Gpu` hoặc `--gpu` nếu cần kiểm thử WGPU thật. Script tự clone candidate `8896b3d` riêng, kiểm tra SHA và lockfile, build Gallery và Consumer, lần lượt mở ứng dụng; lưu log và mẫu báo cáo trong thư mục evidence được in ra. Không tự đánh dấu PASS. Xem [quy trình và checklist](docs/UAT.md).