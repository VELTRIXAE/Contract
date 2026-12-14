# Soroban contract evidence

VELTRIXAE’s [single-pair AMM](../contracts/amm/src/lib.rs) holds two Stellar assets, executes exact-input and exact-output swaps, and tracks liquidity shares. The [Testnet forwarder](../contracts/testnet-aggregator/src/lib.rs) checks the path and deadline, requires wallet authorization, and invokes its configured pool. This provides a small, inspectable Testnet pool for wallet, quoting, and settlement integrations.

## Inspect the deployed contracts

| Testnet contract | Address | Deployed WASM SHA-256 |
| --- | --- | --- |
| XLM/VTXTEST AMM | `CBAKANSOPQHCL6DGRM2CAFK4GCHXZOSHQGHKRWR3KWBQTNGGGCXR3HQ7` | `d742c60301948f374938e50376c5ade7727b3c82b09a19b0fa38c4f98a98d0b4` |
| Swap forwarder | `CBSQNTJMVJYWJJCIVELYWLLKO7KRR2JNJEVUZ2GIRB6O2HJRGOUYH4KW` | `a78abdf07ae12a9a91c7bbd23fd62eef6d5db8061bcb99669bcf965d26f3f1df` |

The [deployment record](https://github.com/VELTRIXAE/Aggregator-and-Backend/blob/main/docs/evidence/rebuilt-amm-testnet.json) links the deployed source revision to the upload, deployment, pool funding, and first confirmed wallet swaps. The [backend regression report](https://github.com/VELTRIXAE/Aggregator-and-Backend/blob/main/docs/TESTNET_BENCHMARK.md) links six ledger receipts covering both swap directions, both swap modes, deposit, and withdrawal. The [hosted receipt](https://veltrixae.com/app/transactions/receipt?hash=58a8cf66a63408bf613cede75f6d32faa5121afc1eb1a62544ac6a683438df03) shows a wallet-signed swap through the same forwarder settled at ledger 6,247,897.

The hashes above are from the deployed build. [Build artifacts from current CI](../README.md#verify-build-artifacts) carry a separate manifest of the source revision and binary hashes.

## Reproduce the exact-output boundary

```sh
cargo test --locked reverse_exact_output_uses_the_smallest_input_and_rejects_stale_limits
```

In the local Soroban test, the pool starts with 10,000 units of token A and 20,000 of token B. A reverse trade asks for exactly 1,000 units of A. **2,229** units of B buy only **999** units of A. The AMM computes **2,230** as the required input. An input cap of 2,229 or an expired deadline leaves balances and reserves unchanged. With the quoted cap and a valid deadline, the wallet receives exactly 1,000 units of A and the pool reserves become 9,000 A and 22,230 B.

The test uses local token contracts and mocked authorization. The hosted Freighter receipt supplies separate evidence of wallet signing and Testnet settlement.
