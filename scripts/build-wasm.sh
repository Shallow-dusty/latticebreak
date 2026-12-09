#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="$ROOT_DIR/web/public/wasm"
mkdir -p "$OUT_DIR"

echo "[1/3] Building sim-wasm (wasm32-unknown-unknown + SIMD128)..."
(cd "$ROOT_DIR" && cargo build --release --target wasm32-unknown-unknown -p sim-wasm)

RAW_WASM="$ROOT_DIR/target/wasm32-unknown-unknown/release/sim_wasm.wasm"
TARGET_WASM="$OUT_DIR/latticebreak_sim.wasm"
cp "$RAW_WASM" "$TARGET_WASM"

if command -v wasm-opt >/dev/null 2>&1; then
  echo "[2/3] Optimizing with wasm-opt -O3 --enable-simd..."
  wasm-opt -O3 --enable-simd "$TARGET_WASM" -o "$TARGET_WASM"
else
  echo "[2/3] wasm-opt not installed — skipping optional Binaryen pass (raw build is already <150KB)."
fi

RAW_KB=$(du -k "$TARGET_WASM" | awk '{print $1}')
GZIP_BYTES=$(gzip -c "$TARGET_WASM" | wc -c | tr -d ' ')
GZIP_KB=$(awk "BEGIN {printf \"%.1f\", $GZIP_BYTES / 1024}")
echo "[3/3] Done -> $TARGET_WASM (raw: ${RAW_KB} KB, gzip: ${GZIP_KB} KB)"
