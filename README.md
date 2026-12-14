# Iced Component Studio

Thư viện component Rust + Iced 0.14 dùng lại được và desktop gallery để thử nghiệm giao diện. Phiên bản ứng viên 0.1.0. Không phụ thuộc backend; mặc định render bằng CPU, tùy chọn WGPU.

## CURRENT DEVELOPMENT PLAN

- Active feature: `specs/001-component-foundation`.
- Repository: `learn-rust-with-me/iced-component-studio` (public, existing LICENSE retained).
- Development branch: `001-component-foundation`; base branch: `main`.
- Checkpoint: `PHASE001_SOURCE_IMPORT — CI_AND_SPEC_KIT_ACCEPTANCE_PENDING` (2026-12-14).
- GitHub repository access verified (ID 1495737430, push permission true). Base commit: `2dccb95fe32a3e492c63bb253ad398c0251d95c7`. Import the Phase 001 bootstrap candidate without changing main or creating a release.
- T001–T007: source/docs authored and CI configuration prepared; no build acceptance claimed. T008–T012: pending.
- Next: inspect exact-head CI for the import commit, obtain compiler diagnostics and shared Cargo.lock artifact, fix source/formatting, commit Cargo.lock and rerun Windows/Linux CI. Initialize official Spec Kit (Codex), record version and run consistency analysis. Perform actual desktop UAT before acceptance.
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

## Spec Kit (Codex CLI)

Các tài liệu SDD được soạn theo cấu trúc Spec Kit, nhưng CLI chính thức chưa được cài/chạy trong môi trường tạo ZIP. Sao lưu các file `.specify/` hiện có trước khi bootstrap để tránh ghi đè constitution và feature state. Cài `uv`, sau đó chạy từ thư mục dự án:

```bash
uv tool install specify-cli
specify version
specify init --here --force --non-interactive --integration codex --integration-options="--skills"
specify check
```

Khôi phục constitution/feature state nếu bootstrap thay đổi, xác minh `specify check` và active feature. Nếu phiên bản CLI sử dụng option khác, kiểm tra `specify init --help`. Trong Codex, chạy các skill theo thứ tự, đọc và giữ nguyên yêu cầu trước khi implement:

1. `$speckit-constitution` (review constitution đã soạn)
2. `$speckit-specify` (review feature 001)
3. `$speckit-plan`
4. `$speckit-tasks`
5. `$speckit-analyze`
6. `$speckit-implement` (hoàn thiện các task chưa nghiệm thu)
7. `$speckit-converge`

Tài liệu chính thức: https://github.github.com/spec-kit/quickstart.html

## Kiểm thử và nghiệm thu

```bash
cargo fmt --all
cargo check --workspace --all-targets
cargo test --workspace --all-targets
cargo check --workspace --all-targets --all-features
cargo clippy --workspace --all-targets --all-features
```

Chưa có Cargo.lock vì chưa chạy Cargo trong môi trường tạo gói. CI bootstrap tạo lockfile một lần nếu chưa tồn tại, lưu artifact `shared-cargo-lock`, và cả hai hệ điều hành dùng cùng lockfile với `--locked`. Commit Cargo.lock vào nhánh feature, chạy lại CI tại exact HEAD; CI bootstrap chưa đủ điều kiện nghiệm thu khi lockfile chưa được commit. Các gate Clippy và rustfmt nghiêm ngặt; chạy `cargo fmt --all` và xử lý lỗi/cảnh báo trước khi nghiệm thu. Kiểm tra thủ công theo `docs/UAT.md`; không coi compile/CI là UAT. Xem `docs/VALIDATION.md` và `ROADMAP.md`.
