# VELTRIXAE Contracts

[![CI](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml/badge.svg)](https://github.com/VELTRIXAE/Contract/actions/workflows/ci.yml) [![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE-APACHE)

[VELTRIXAE](https://veltrixae.com) builds trading tools on Stellar. This repository contains the [Testnet route forwarder](contracts/testnet-aggregator/README.md) and an offline WASM interface inspection tool.

The forwarder requires a compatible router supplied at deployment. The repository ships no AMM or configured route. Mainnet release requires a reviewed replacement AMM and an independent audit.

## Build and test

Install Rust with rustup. The toolchain file pins the compiler and WASM target.

```sh
make build
make test
make fmt-check
make lint
```

See [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md).
