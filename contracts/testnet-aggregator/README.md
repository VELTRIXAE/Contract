# Testnet aggregator

This VELTRIXAE contract forwards one route through the immutable router set in
its constructor. The backend finds the route. The router handles pricing and
reserve updates. Both exact-input and exact-output calls require authorization
from the account paying for the swap and receiving its proceeds. The contract
accepts a single Soroswap route of up to three hops and holds no funds.

The implementation uses the public router and aggregator interfaces. It is
separate from the upstream multi-adapter implementation and has no administrator,
upgrade entry point, or pause control. Deploy and verify it on Testnet only.

```sh
cargo test --locked -p veltrixae-testnet-aggregator
cargo build --locked --target wasm32v1-none --release -p veltrixae-testnet-aggregator
shasum -a 256 target/wasm32v1-none/release/veltrixae_testnet_aggregator.wasm
```
