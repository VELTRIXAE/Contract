# VELTRIXAE Contracts

[![CI](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml/badge.svg)](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE-APACHE)

[VELTRIXAE](https://veltrixae.com) builds trading tools on Stellar. This repository contains the [single-pair AMM](contracts/amm/README.md), the [Testnet route forwarder](contracts/testnet-aggregator/README.md), and an offline WASM interface inspection tool.

The forwarder targets the pool configured in its constructor. This release targets Testnet. Mainnet requires independent review of the actual deployment artifacts and resolution of the [dependency findings](docs/DEPENDENCY_SECURITY.md).

## What this adds to Stellar

The AMM exposes exact-input and exact-output swaps, token-reserve reads, and liquidity share accounting. The Testnet forwarder anchors wallet authorization before invoking the configured pool. The [contract evidence guide](docs/TESTNET_EVIDENCE.md) connects these entry points and regression tests to the actual contract IDs, deployed WASM hashes, and settlement receipts.

## Build and test

Install Rust with rustup. The toolchain file pins the compiler and WASM target.

```sh
make build
make test
make fmt-check
make lint
```

See [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md).

## Verify build artifacts

CI uploads both raw WASM files and `wasm-manifest.json` in the `veltrixae-wasm`
artifact after confirming a clean rebuild on the same runner produces identical bytes.
The manifest records the source commit, Rust version, build host, target,
lockfile SHA-256, and each WASM
file's size and SHA-256. To generate it locally, run these commands from a clean
checkout using the pinned toolchain.

```sh
make build
python3 scripts/wasm-manifest.py
```

Compare the file hashes with the hashes shown in **Settings → Testnet readiness**
or the [live readiness API](https://veltrixae.com/api/aggregator/readiness) after
the corresponding backend and frontend releases. Use the manifest from the
actual deployment build. The same Rust version and target can produce
different AMM hashes on different build hosts. The manifest covers raw outputs.
Check optimized or otherwise transformed WASM separately before deployment.
