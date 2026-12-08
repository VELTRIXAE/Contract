#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --target wasm32v1-none --release
if [[ "${1:-}" != "--no-opt" ]] && command -v stellar > /dev/null; then
  for contract in veltrixae_amm veltrixae_testnet_aggregator; do
    artifact="target/wasm32v1-none/release/$contract.wasm"
    stellar contract optimize --wasm "$artifact" --wasm-out "${artifact%.wasm}.optimized.wasm"
  done
fi
