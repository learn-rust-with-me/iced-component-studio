#!/usr/bin/env bash
# Phase 001 operator harness. No admin actions, upload or automatic manual PASS.
set -Eeuo pipefail
candidate=8896b3d7c5177671c812ff50aa9a7569b9eb14b1
lock_sha=ada45c95a6bdaa1098632bdaaeba887a5f2e0573e63f9541c4b98c65c0ac4b0f
toolchain=1.100.1
mode=desktop
gpu=no
while (($#)); do
    case "$1" in
        --preflight-only|--build-only)
            if [[ "$mode" != desktop ]]; then echo 'Choose one non-desktop mode.' >&2; exit 2; fi
            mode="$1"; mode="${mode#--}";;
        --gpu) gpu=yes;;
        *) echo "Unknown argument: $1" >&2; exit 2;;
    esac
    shift
done
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
root="$(mktemp -d "${TMPDIR:-/tmp}/iced-studio-uat.XXXXXXXX")"
evidence="$root/evidence"
work="$root/candidate"
mkdir -p "$evidence"
echo "UAT_ROOT=$root"
echo "Evidence: $evidence"
printf 'candidate=%s\nexpected_lock_sha256=%s\nmode=%s\ngpu_requested=%s\n' "$candidate" "$lock_sha" "$mode" "$gpu" > "$evidence/session.txt"
cp "$repo/docs/UAT-REPORT-TEMPLATE.md" "$evidence/UAT-REPORT.md"
printf 'step\texit_code\n' > "$evidence/commands.tsv"
finish() {
    local rc=$?
    printf 'harness_exit=%s\n' "$rc" >> "$evidence/session.txt"
    echo "Evidence (review/redact before sharing): $evidence"
    echo 'Manual UAT status is NOT RUN until filled from actual observations.'
}
trap finish EXIT
run() {
    local step="$1"; shift
    echo "=== $step ==="
    local rc
    if "$@" 2>&1 | tee "$evidence/$step.log"; then rc=0; else rc=$?; fi
    printf '%s\t%s\n' "$step" "$rc" >> "$evidence/commands.tsv"
    return "$rc"
}
run candidate-present git -C "$repo" cat-file -e "$candidate^{commit}"
run clone git clone --no-local --no-checkout --no-tags -c core.autocrlf=false "$repo" "$work"
cd "$work"
run checkout git checkout --detach "$candidate"
verify() {
    local phase="$1" actual dirty
    actual="$(git rev-parse HEAD)"
    printf '%s\n' "$actual" > "$evidence/head-$phase.txt"
    [[ "$actual" == "$candidate" ]]
    sha256sum Cargo.lock > "$evidence/lock-$phase.sha256"
    printf '%s  Cargo.lock\n' "$lock_sha" | sha256sum -c -
    dirty="$(git status --porcelain --untracked-files=no)"
    printf '%s' "$dirty" > "$evidence/git-status-$phase.txt"
    [[ -z "$dirty" ]]
}
verify before
{
    date -u '+UTC %Y-%m-%dT%H:%M:%SZ'
    uname -srmo
    if [[ -r /etc/os-release ]]; then grep '^PRETTY_NAME=' /etc/os-release || true; fi
    printf 'session_type=%s\n' "${XDG_SESSION_TYPE:-unknown}"
    if command -v lspci >/dev/null; then lspci -nn | grep -Ei 'VGA|3D controller|Display controller' || true; fi
} > "$evidence/system.txt"
if [[ "$mode" == preflight-only ]]; then
    verify after
    echo 'No build or desktop launch requested.' >> "$evidence/session.txt"
    exit 0
fi
if [[ "$mode" == desktop && -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" ]]; then
    echo 'No graphical desktop detected. Run from a graphical session, or use --build-only.' >&2
    exit 3
fi
command -v rustup >/dev/null || { echo 'Install Rust via rustup first (README prerequisites).' >&2; exit 4; }
export CARGO_TARGET_DIR="$work/target"
run toolchain rustup toolchain install "$toolchain" --profile minimal
run rustc rustc "+$toolchain" -Vv
run cargo cargo "+$toolchain" -V
run build-cpu cargo "+$toolchain" build --locked -p component-gallery
cpu="$CARGO_TARGET_DIR/debug/component-gallery"
sha256sum "$cpu" > "$evidence/gallery-cpu.sha256"
run build-consumer cargo "+$toolchain" build --locked -p studio-ui --example consumer
consumer="$CARGO_TARGET_DIR/debug/examples/consumer"
sha256sum "$consumer" > "$evidence/consumer-cpu.sha256"
if [[ "$mode" == desktop ]]; then
    echo 'Perform U01-U09 CPU checks in Gallery; close it when done.'
    run gallery-cpu env ICED_BACKEND=tiny-skia "$cpu"
    echo 'Perform U10 in the consumer; close it when done.'
    run consumer-cpu env ICED_BACKEND=tiny-skia "$consumer"
fi
if [[ "$gpu" == yes ]]; then
    run build-gpu cargo "+$toolchain" build --locked -p component-gallery --features gpu
    sha256sum "$cpu" > "$evidence/gallery-wgpu.sha256"
    if [[ "$mode" == desktop ]]; then
        echo 'Forced WGPU; record actual adapter/driver evidence, not just exit code.'
        run gallery-wgpu env ICED_BACKEND=wgpu "$cpu"
    fi
fi
verify after
if [[ "$mode" == build-only ]]; then
    echo 'Build-only: no desktop executable launched.' >> "$evidence/session.txt"
else
    echo 'Launch commands completed; manual cases still require operator evidence.' >> "$evidence/session.txt"
fi
echo 'Fill evidence/UAT-REPORT.md and add redacted screenshots, measurements and reproduction steps.'
