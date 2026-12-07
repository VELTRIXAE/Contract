# VELTRIXAE Contracts

[![CI](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml)
[![MIT for original additions](https://img.shields.io/badge/original_additions-MIT-blue)](LICENSE)
[![Apache-2.0 declarations](https://img.shields.io/badge/derived_contract_declarations-Apache--2.0-blue)](LICENSE-APACHE)

Soroban smart contracts for the **VELTRIXAE** constant-product AMM on Stellar.
Open the [VELTRIXAE Stellar Testnet app](https://veltrixae.com) or check [live readiness](https://veltrixae.com/api/aggregator/readiness).


## What VELTRIXAE adds beyond Soroswap

- [Exact-output rounding](contracts/library/src/quotes.rs) accounts for the pair's rounded fee when computing the required input.
- [SDK and build migration](docs/UPSTREAM_COMPARISON.md#sdk-migration) consolidates upstream's mixed SDK versions on Soroban SDK 22.0.11 and targets `wasm32v1-none`.
- [Atomic Factory and Router constructors](docs/CONTRACTS.md#deployment-initialization) initialize new contracts during deployment.
- [Offline tooling](tools/spec-tool/) generates TypeScript clients and interface metadata from compiled WASM.
- [Testnet deployment verification](scripts/verify-deployment.sh) checks on-chain WASM hashes, contract linkage, and recorded receipts.
- [Regression tests](docs/TESTING.md) cover rounding, authorization, invalid paths, and state boundaries.

See the [upstream attribution](docs/UPSTREAM_ATTRIBUTION.md) and [license review](docs/LICENSING_REVIEW.md) for provenance and the unresolved library license question.


| Contract              | Crate                 | WASM                     | Role                                                |
|-----------------------|-----------------------|--------------------------|-----------------------------------------------------|
| **VELTRIXAE Factory** | `veltrixae-factory`   | `veltrixae_factory.wasm` | Creates, registers and indexes pairs; fee settings  |
| **VELTRIXAE Pair**    | `veltrixae-pair`      | `veltrixae_pair.wasm`    | One pool per token pair: reserves, swaps, LP token  |
| **VELTRIXAE Router**  | `veltrixae-router`    | `veltrixae_router.wasm`  | User entry point: swaps, multi-hop, add/remove liquidity |

Supporting crates: `veltrixae-library` (pair address derivation and quote
math), `veltrixae-factory-interface` (shared factory trait, client and errors)
and `veltrixae-test-token` (test-only token).

> **Upstream.** These contracts are derived from
> [Soroswap Core](https://github.com/soroswap/core) (Apache-2.0), commit
> `6eade00`. The constant-product invariant, fee policy and LP accounting follow upstream;
> exact-output quotes include a documented integer-rounding correction. See
> [docs/UPSTREAM_ATTRIBUTION.md](docs/UPSTREAM_ATTRIBUTION.md) for every
> modification.

> **Status.** Testnet only. **Not audited.** The upstream Soroswap code was
> audited by OtterSec in 2024; that audit does not cover the VELTRIXAE changes
> or the SDK upgrade. Read [SECURITY.md](SECURITY.md) before using these
> contracts with real value.

## Quick start

Install Git, Make, [Rustup](https://rustup.rs/), and a C linker (Xcode Command Line Tools on macOS or a standard build toolchain on Linux).

```bash
git clone https://github.com/VELTRIXAE/Contract.git
cd Contract
rustup toolchain install 1.99.1 --profile minimal --target wasm32v1-none --component rustfmt --component clippy
make build
make test
make fmt-check
make lint
```

`make test` builds the WASM before running integration tests. Use `make bindings metadata` to regenerate TypeScript clients and interface metadata. Metadata export needs `jq`. Use the [Stellar CLI](https://developers.stellar.org/docs/tools/cli) for optimization and Testnet deployment.

## Repository layout

```
contracts/
  factory/            VELTRIXAE Factory
  factory-interface/  shared factory trait, client, FactoryError
  pair/               VELTRIXAE Pair (+ embedded LP token)
  router/             VELTRIXAE Router
  library/            pair_for, reserves, quote / amount math (+ property tests)
  token/              test token used by the test suites
bindings/             generated TypeScript clients (@veltrixae/factory|pair|router)
metadata/             machine-readable contract interface (JSON)
scripts/              build, testnet deploy, pool creation, verification
deployments/          real deployment records (written by the scripts only)
tools/spec-tool/      offline bindings / metadata generator
docs/                 architecture, contract reference, deployment, testing
```

## Using the contracts

Integrators should talk to the **Router** only; the pair has no access control
on `deposit`, `swap` and `withdraw` and expects tokens to have been
transferred to it in the same transaction. The full public interface,
errors and events are in [docs/CONTRACTS.md](docs/CONTRACTS.md).

New factory/router deployments initialize atomically in constructors; see
[deployment arguments](docs/CONTRACTS.md#deployment-initialization). Existing
immutable deployments retain their original behavior.

Compatibility: existing callable function names, argument types, error codes and event topics
are identical to Soroswap Core, so existing Soroswap-compatible frontends,
aggregators and indexers work against VELTRIXAE deployments by swapping
contract IDs.

## Deployment

Testnet deployment is scripted but **never automatic**: every script that
submits transactions requires an explicit confirmation, refuses mainnet, and
reads keys only from the Stellar CLI keystore. See
[docs/DEPLOYMENT.md](docs/DEPLOYMENT.md).

An older Testnet deployment from commit `133b18d00505108c26382cb44045abab48b51882`
has public IDs and receipts preserved in the backend repository. Read-only checks
on 2026-11-21 matched its Factory, Router and uploaded Pair WASM hashes. Its
factory has zero pools. This is **not a deployment of current main**; the newer
constructor and rounding fixes are not present in those immutable contracts.
Reconciliation of the backend-reported November 2 Factory/Router deployment
against Testnet (receipts, WASM hashes and source revision) is tracked in
[docs/TESTNET_VERIFICATION.md](docs/TESTNET_VERIFICATION.md); no manifest is
published from that evidence unless verification succeeds, and mocked evidence
is never treated as success. See that document for evidence and remaining
provenance, licensing, liquidity and wallet-signing limitations.

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): how the contracts fit together
- [docs/CONTRACTS.md](docs/CONTRACTS.md): public methods, errors, events
- [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md): testnet build, deploy, verify
- [docs/TESTING.md](docs/TESTING.md): test suites and how to run them
- [docs/UPSTREAM_ATTRIBUTION.md](docs/UPSTREAM_ATTRIBUTION.md): what came from Soroswap and what changed
- [docs/TESTNET_VERIFICATION.md](docs/TESTNET_VERIFICATION.md): read-only evidence and verification blockers
- [docs/UPSTREAM_COMPARISON.md](docs/UPSTREAM_COMPARISON.md): exact upstream comparison and licensing limits
- [docs/DEPENDENCY_SECURITY.md](docs/DEPENDENCY_SECURITY.md): unresolved RustSec advisory and dependency constraints
- [docs/LICENSING_REVIEW.md](docs/LICENSING_REVIEW.md): preserved licenses and unresolved upstream conflict
- [Code of conduct](CODE_OF_CONDUCT.md): community standards and reporting
- [SECURITY.md](SECURITY.md): threat model, known limitations, reporting
- [CONTRIBUTING.md](CONTRIBUTING.md): development workflow
- [CHANGELOG.md](CHANGELOG.md): notable changes

## License

VELTRIXAE-only additions use the [MIT License](LICENSE) where applicable.
Derived contract manifests declare [Apache License 2.0](LICENSE-APACHE) and
retain [NOTICE](NOTICE). The library also retains explicit GPL-3.0 notices;
its applicable licensing remains [unresolved](docs/LICENSING_REVIEW.md).
These declarations do not establish an unambiguous grant for that library.
