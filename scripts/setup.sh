#!/usr/bin/env bash
# Clone upstream rmk-rs/rmk at the pinned commit and apply the local patch.
# upstream rmk-rs/rmk를 고정 커밋으로 받아 로컬 패치를 적용한다.
#   Usage / 사용법: ./scripts/setup.sh
#   Optional env / 선택 환경변수: RMK_REPO_URL=<git url or local path>
set -euo pipefail

RMK_COMMIT="e90ceaf7"
RMK_REPO_URL="${RMK_REPO_URL:-https://github.com/rmk-rs/rmk.git}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
RMK_DIR="$ROOT/rmk"
PATCH_FILE="$ROOT/rmk-patch/0001-corne-34key.patch"

if [ ! -f "$PATCH_FILE" ]; then
    echo "Error: patch file not found: $PATCH_FILE" >&2
    exit 1
fi

if [ -d "$RMK_DIR" ]; then
    echo "Error: $RMK_DIR already exists. Remove it first if you want a clean setup." >&2
    exit 1
fi

echo "Cloning RMK from $RMK_REPO_URL ..."
git clone "$RMK_REPO_URL" "$RMK_DIR"

echo "Checking out commit $RMK_COMMIT ..."
git -C "$RMK_DIR" checkout "$RMK_COMMIT"

echo "Applying patch $(basename "$PATCH_FILE") ..."
git -C "$RMK_DIR" apply --check "$PATCH_FILE"
git -C "$RMK_DIR" apply "$PATCH_FILE"

echo "Setup complete: $RMK_DIR @ $(git -C "$RMK_DIR" rev-parse --short HEAD) + patch applied."

# RP2040 USB remote wakeup: upstream embassy-rp 0.10.0 returns Unsupported, so vendor the crate and patch it.
# RP2040 USB 원격 깨우기: upstream embassy-rp 0.10.0은 Unsupported를 반환하므로 크레이트를 받아 패치한다.
EP_DIR="$ROOT/embassy-rp-0.10.0"
if [ ! -d "$EP_DIR" ]; then
    # Fetch the crate from a scratch project, since the real crates carry the patch entry that needs this directory.
    TMP="$(mktemp -d)"
    mkdir -p "$TMP/src" && touch "$TMP/src/lib.rs"
    printf '[package]\nname = "fetch"\nversion = "0.0.0"\nedition = "2021"\n[dependencies]\nembassy-rp = "=0.10.0"\n' > "$TMP/Cargo.toml"
    (cd "$TMP" && cargo fetch)
    rm -rf "$TMP"
    SRC="$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/embassy-rp-0.10.0 | head -n1)"
    cp -r "$SRC" "$EP_DIR"
    chmod -R u+w "$EP_DIR"
    patch -d "$EP_DIR" -p1 < "$ROOT/embassy-rp-patch/0001-usb-remote-wakeup.patch"
    echo "embassy-rp-0.10.0 patched (USB remote wakeup)."
fi
