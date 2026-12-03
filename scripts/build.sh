#!/usr/bin/env bash
# Build central and peripheral UF2 firmware images for regular or knob Corne v4.
# 일반(regular) 또는 노브(knob) Corne v4의 central·peripheral UF2 펌웨어를 빌드한다.
#   Usage / 사용법: ./scripts/build.sh regular|knob
#   Output / 결과:  build/corne_<variant>_{central,peripheral}.uf2, build/SHA256SUMS
set -euo pipefail

VARIANT="${1:-}"
if [ "$VARIANT" != "regular" ] && [ "$VARIANT" != "knob" ]; then
    echo "Usage: $0 regular|knob" >&2
    exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# Strip local build paths from the firmware image.
# 펌웨어에 로컬 빌드 경로가 남지 않게 지운다.
CARGO_HOME_DIR="${CARGO_HOME:-$HOME/.cargo}"
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/home/user --remap-path-prefix=$CARGO_HOME_DIR=/cargo --remap-path-prefix=$ROOT=/corne-rmk-34key"
CRATE_DIR="$ROOT/$VARIANT"
RMK_DIR="$ROOT/rmk"
BUILD_DIR="$ROOT/build"
TARGET_DIR="$CRATE_DIR/target/thumbv6m-none-eabi/release"

if [ ! -d "$RMK_DIR/rmk" ]; then
    echo "Error: $RMK_DIR/rmk not found. Run ./scripts/setup.sh first." >&2
    exit 1
fi

if ! command -v elf2uf2-rs >/dev/null 2>&1; then
    echo "Error: elf2uf2-rs not found. Install with: cargo install elf2uf2-rs" >&2
    exit 1
fi

echo "Building $VARIANT (central) ..."
(cd "$CRATE_DIR" && cargo build --release --bin central)

echo "Building $VARIANT (peripheral) ..."
(cd "$CRATE_DIR" && cargo build --release --bin peripheral)

mkdir -p "$BUILD_DIR"
elf2uf2-rs "$TARGET_DIR/central" "$BUILD_DIR/corne_${VARIANT}_central.uf2"
elf2uf2-rs "$TARGET_DIR/peripheral" "$BUILD_DIR/corne_${VARIANT}_peripheral.uf2"

cd "$BUILD_DIR"
if command -v sha256sum >/dev/null 2>&1; then
    sha256sum ./*.uf2 > SHA256SUMS
else
    shasum -a 256 ./*.uf2 > SHA256SUMS
fi
cat SHA256SUMS
