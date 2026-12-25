# VELTRIXAE Contracts

[![Stellar Testnet](https://img.shields.io/badge/Stellar-Testnet-334155?logo=stellar&logoColor=white)](https://developers.stellar.org/docs/build/smart-contracts/overview)
[![Contract CI](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

**Soroban swap and liquidity contracts for Stellar Testnet.** VELTRIXAE's Rust contracts hold the XLM/VTXTEST pool, enforce swap limits and deadlines, and account for liquidity shares.

[Open the Testnet app](https://veltrixae.com/app/swap) · [View the wallet-free swap receipt](https://veltrixae.com/app/transactions/receipt?hash=58a8cf66a63408bf613cede75f6d32faa5121afc1eb1a62544ac6a683438df03) · [Contract evidence](docs/TESTNET_EVIDENCE.md)

## What VELTRIXAE adds to Stellar

- **Single-pair AMM.** The pool supports exact-input and exact-output swaps, reserve reads, deposits, and withdrawals. Its exact-output regression checks that one unit below the required input misses the target and that rejected swaps leave reserves and balances unchanged. [AMM implementation](contracts/amm/src/lib.rs)
- **Wallet-authorized forwarding.** The forwarder validates the route and deadline, requires wallet authorization, and calls the pool configured at deployment. [Forwarder implementation](contracts/testnet-aggregator/src/lib.rs)
- **Inspectable WASM.** The offline [interface inspection tool](tools/spec-tool/) and CI manifests help developers inspect contract interfaces and compare artifacts with deployed code.

## Live Testnet evidence

The [contract evidence guide](docs/TESTNET_EVIDENCE.md) lists both deployed addresses and WASM SHA-256 hashes. The hosted Freighter swap at ledger **6,247,897** settled **0.9179391 VTXTEST** for **0.01 XLM** and charged **0.010815 XLM** in network fees. The deployed artifacts come from the source revision recorded in the evidence guide. Current CI builds have their own artifact manifests.

[Reproduce the ledger checks](https://github.com/VELTRIXAE/Aggregator-and-Backend/blob/main/docs/STELLAR_EVIDENCE.md) · [Run the portable receipt example](https://github.com/VELTRIXAE/frontend/blob/main/docs/RECEIPT_INTEGRATION.md) · [Live API readiness](https://veltrixae.com/api/aggregator/readiness)

## Cross-venue Testnet swap results

On December 19, 2026, the backend regression runner checked the deployed AMM and forwarder WASM hashes before executing two swaps through the VELTRIXAE forwarder. The same runner also verified settlement on the classic Stellar DEX and the Aquarius Testnet router.

| Venue | Exact-input settlement and receipt | Exact-output settlement and receipt |
| --- | --- | --- |
| VELTRIXAE | [0.05 XLM → 4.5634779 VTXTEST](https://stellar.expert/explorer/testnet/tx/06fee8cd0a9fdc7632bdc6a590d63d74c55eef97ca4f7ea360f1ba8296c6caac) | [0.0110207 XLM → 1 VTXTEST](https://stellar.expert/explorer/testnet/tx/c7afa62d99d373fbbee1b2885041ed2ac13dfa1339bcc808766a5764fe484317) |
| Stellar DEX | [0.1 XLM → 0.2220805 USDC](https://stellar.expert/explorer/testnet/tx/5b8080c101ac007ba8a1d1976a7096c326caddee969ff32543d14064fb30c1cb) | [0.0045029 XLM → 0.01 USDC](https://stellar.expert/explorer/testnet/tx/1272d9ccad11441bf575a30c508518fb7f4bf9c158ea6ef2e6f604e2dd4dcf01) |
| Aquarius | [0.1 XLM → 289.6147822 AQUA](https://stellar.expert/explorer/testnet/tx/b2a96d1f7fb17962eb9dcfdd430cfca9d81ede83b9c143bd5260482965413197) | [0.0000333 XLM → 0.1 AQUA](https://stellar.expert/explorer/testnet/tx/61d0a129f72133a5b30a52d79dbb068aba58fb4743b009a0d293d1f149cb5a65) |

At the expiry boundary, the runner blocked all three stale quotes before signing or submission. The [regression report](https://github.com/VELTRIXAE/Aggregator-and-Backend/blob/main/docs/TESTNET_SWAP_REGRESSION.md) lists each signed limit and charged network fee, with reproduction commands and [machine-readable evidence](https://github.com/VELTRIXAE/Aggregator-and-Backend/blob/main/docs/evidence/testnet-swap-regression-2026-12-19.json).

## What this adds to Stellar

The AMM exposes exact-input and exact-output swaps, token-reserve reads, and liquidity share accounting. The Testnet forwarder anchors wallet authorization before invoking the configured pool. The [contract evidence guide](docs/TESTNET_EVIDENCE.md) connects these entry points and regression tests to the actual contract IDs, deployed WASM hashes, and settlement receipts.

## Build and test

Install Rust with rustup. The repository pins the Rust toolchain and `wasm32v1-none` target.

```sh
git clone https://github.com/VELTRIXAE/Contract.git
cd Contract
make build
make test
make fmt-check
make lint
```

## Verify build artifacts

CI builds the raw WASM files twice on the same runner, compares the bytes, and uploads them with `wasm-manifest.json` in the `veltrixae-wasm` artifact. The manifest records the source commit, Rust version, build host, target, lockfile SHA-256, and each output's size and SHA-256.

```sh
make build
python3 scripts/wasm-manifest.py
```

Use the manifest from the actual deployed build when comparing with **Settings → Testnet readiness** or the [live readiness API](https://veltrixae.com/api/aggregator/readiness). Build hosts can produce different raw WASM hashes. If a build optimizes or transforms the WASM before deployment, compare the deployed binary separately.

## Repositories and contributing

- [Aggregator and Backend](https://github.com/VELTRIXAE/Aggregator-and-Backend) verifies the deployed contracts, checks quotes, and prepares unsigned swaps.
- [Frontend](https://github.com/VELTRIXAE/frontend) connects Freighter and displays the signed limits, settled amounts, and actual fees.

See [contributing](CONTRIBUTING.md), [security](SECURITY.md), and [dependency security](docs/DEPENDENCY_SECURITY.md). The hosted contracts are a Testnet deployment. Mainnet deployment requires independent review of the intended artifacts.

## License

VELTRIXAE code is available under the [MIT License](LICENSE). The Stellar crates in [`vendor/`](vendor/README.md) keep their own Apache-2.0 licenses.
