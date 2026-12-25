# Contributing

Thanks for helping build the VELTRIXAE contracts. Everything here targets **Stellar Testnet**. Please follow the [code of conduct](CODE_OF_CONDUCT.md).

## Set up

Install Rust with [rustup](https://rustup.rs). The first command below downloads the pinned toolchain and the `wasm32v1-none` target from `rust-toolchain.toml`.

```sh
make build      # compile both contracts to WASM
make test       # run the contract tests
make fmt-check  # check formatting
make lint       # correctness lints
```

You do not need a wallet, a funded account or a deployment. The tests run both contracts locally with mock tokens, accounts and ledger times.

## Where things are

| Path | What it holds |
| --- | --- |
| `contracts/amm` | The liquidity pool: swaps, deposits, withdrawals and share accounting |
| `contracts/testnet-aggregator` | The forwarder that checks a route and calls the pool |
| `tools/spec-tool` | Offline contract interface inspection |
| `vendor` | Patched Stellar crates. Read [vendor/README.md](vendor/README.md) before changing them |

## Picking up an issue

- Comment on the issue, or apply in the [Drips Wave app](https://www.drips.network/wave/stellar) if it carries the `Stellar Wave` label. Please wait to be assigned before you start.
- Work through the acceptance criteria. If one looks wrong or unclear, ask on the issue first.
- Open a draft pull request early if you want feedback, and mark it ready when the checks pass.
- If you can no longer finish, say so on the issue so someone else can take it.
- You may use AI tools, but you must understand, test and be able to explain every line you submit.

## Pull requests

- Branch from `main` and keep each pull request to one change.
- Explain why, list the tests you ran, and name any effect on the contract interface, storage or security.
- Add a test that fails without your change.
- Use `Closes #N` when the pull request resolves an issue.
- Never commit secret keys or wallet seeds. Report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).
