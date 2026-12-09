#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.cargo/bin:$PATH"

"$ROOT_DIR/scripts/build-wasm.sh"

echo "[pack-itch] Building Vite production bundle..."
(cd "$ROOT_DIR/web" && npm run build)

ZIP_PATH="$ROOT_DIR/dist/latticebreak-itch.zip"
mkdir -p "$ROOT_DIR/dist"
rm -f "$ZIP_PATH"
(cd "$ROOT_DIR/web/dist" && zip -r "$ZIP_PATH" . >/dev/null)

ZIP_KB=$(du -k "$ZIP_PATH" | awk '{print $1}')
echo "[pack-itch] Ready for itch.io upload -> $ZIP_PATH (${ZIP_KB} KB)"
echo "[pack-itch] Note: Do NOT enable SharedArrayBuffer on itch.io (single-threaded + SIMD128 works on Safari/Chrome/Firefox)."
