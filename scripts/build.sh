#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --target wasm32v1-none --release
artifact=target/wasm32v1-none/release/veltrixae_testnet_aggregator.wasm
if [[ "${1:-}" != "--no-opt" ]] && command -v stellar > /dev/null; then
  stellar contract optimize --wasm "$artifact" --wasm-out "${artifact%.wasm}.optimized.wasm"
fi
