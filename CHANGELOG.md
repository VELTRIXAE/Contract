# Changelog

## Unreleased

- Retire the legacy AMM and its deployment tools, generated artifacts, and bindings.
- Retain the Testnet route forwarder and offline interface inspection tool.
- Extend the forwarder instance TTL on every swap so an active contract is not archived.
- Expand the contributing guide and add a contributor task template.
- License VELTRIXAE code under MIT only. Vendored Stellar crates keep their Apache-2.0 licenses.
- Publish `deposit`, `swap` and `withdraw` events from the pool so indexers can follow it.
