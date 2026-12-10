#!/usr/bin/env bash
set -euo pipefail
# Build an isolated preview only; main's existing Go build is unchanged.
cd "$(dirname "$0")/../.."
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
fi
export PATH="$HOME/.cargo/bin:$PATH"
rustup toolchain install 1.85.1 --profile minimal
rustup target add wasm32-unknown-unknown --toolchain 1.85.1
rustup toolchain install stable --profile minimal
(
  cd engine
  cargo +1.85.1 build --locked --release --lib --target wasm32-unknown-unknown
  cargo +1.85.1 run --locked --release --bin city-dressing -- ../internal/web/engine_assets/ocean-drive.glb
)
cp engine/target/wasm32-unknown-unknown/release/life_engine.wasm internal/web/engine_assets/
(
  cd tools/render-smoke
  # Render may preserve the previously patched registry source across builds.
  # Re-extract only the pinned crate from the existing checksum-verified cache.
  for source in "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/wgpu-0.19.4; do
    if [ -d "$source" ]; then rm -rf -- "$source"; fi
  done
  cargo +1.85.1 fetch --locked --target wasm32-unknown-unknown
  rustc +1.85.1 --edition=2021 patch_webgpu.rs -o /tmp/life-webgpu-patch
  sources=( "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/wgpu-0.19.4/src/backend/webgpu.rs )
  test "${#sources[@]}" = 1
  /tmp/life-webgpu-patch "${sources[0]}"
  cargo +1.85.1 build --locked --release --lib --target wasm32-unknown-unknown
  cargo +stable install wasm-bindgen-cli --version 0.2.130 --locked
  wasm-bindgen --target web --no-typescript --out-name renderer \
    --out-dir ../../internal/web/engine_assets \
    target/wasm32-unknown-unknown/release/life_render_smoke.wasm
  test ! -d ../../internal/web/engine_assets/snippets
)
REQUIRE_ENGINE_WASM=1 REQUIRE_RUST_PREVIEW=1 REQUIRE_RUST_DRESSING=1 go test -count=1 ./...
go build -o life ./cmd/life
