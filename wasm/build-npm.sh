#!/usr/bin/env bash
# Builds the WebAssembly module and fills wasm/js/ for `npm pack` or `npm publish`.
# The copied files are git-ignored: a built .wasm is never committed.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm wasm/js/ht-hx.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/ht-hx.wasm and the licence files are in place"
