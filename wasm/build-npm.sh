#!/usr/bin/env bash
# Builds the wasm module and puts it in wasm/js, the folder that npm publishes.
# Run it from any folder. It needs the Rust target wasm32-unknown-unknown.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

cargo build --locked --release --target wasm32-unknown-unknown -p ricemath-xprec-fft-wasm
cp target/wasm32-unknown-unknown/release/ricemath_xprec_fft_wasm.wasm wasm/js/xprec_fft.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/

# The package version must equal the version of Cargo.toml.
cargo_version="$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)"
grep -q "\"version\": \"${cargo_version}\"" wasm/js/package.json
echo "built wasm/js/xprec_fft.wasm for version ${cargo_version}"
