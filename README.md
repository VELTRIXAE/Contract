# VELTRIXAE Contracts

[![CI](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml/badge.svg)](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE-APACHE)

[VELTRIXAE](https://veltrixae.com) builds trading tools on Stellar. This repository contains the [single-pair AMM](contracts/amm/README.md), the [Testnet route forwarder](contracts/testnet-aggregator/README.md), and an offline WASM interface inspection tool.

The forwarder targets the pool configured in its constructor. This release targets Testnet. Mainnet requires independent review of the actual deployment artifacts and resolution of the [dependency findings](docs/DEPENDENCY_SECURITY.md).

## Build and test

Install Rust with rustup. The toolchain file pins the compiler and WASM target.

```sh
make build
make test
make fmt-check
make lint
```

See [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md).
