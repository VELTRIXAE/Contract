# Dependency security

The contract workspace resolves Soroban SDK 22.0.11 and Soroban Env Host 22.1.3. Its native host and test dependency graph still uses `elliptic-curve 0.13.8` and `crypto-bigint 0.5.5`. PR #23 attempted a Cargo patch pointing to the same registry, which prevented Cargo from resolving the workspace. A compatible upstream upgrade remains open. [RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387.html)

The root lockfile also contains `curve25519-dalek 4.1.3`. RustSec documents stable Rust as a mitigation for that version's affected nightly AVX-512 backend. The repository builds with pinned stable Rust 1.99.1. The strict audit still reports the locked version. [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html)

Both lockfiles use `serde_json 1.0.157`, which includes the fixes for [RUSTSEC-2026-0649](https://github.com/RustSec/advisory-db/blob/main/crates/serde_json/RUSTSEC-2026-0649.md) and [RUSTSEC-2026-0650](https://github.com/RustSec/advisory-db/blob/main/crates/serde_json/RUSTSEC-2026-0650.md).

Run the audits and inspect the native host dependency path:

```sh
cargo audit --file Cargo.lock
cargo audit --file tools/spec-tool/Cargo.lock
cargo tree --locked -i crypto-bigint
```

Treat a failed audit as an outstanding release finding. Review the forwarder ABI and WASM when updating the SDK.

## Replacement AMM verification

The replacement AMM currently uses the existing Soroban SDK 22.0.11 lockfile. A separate resolution with the published SDK 30.0.0 and Soroban Env Host 30.0.1 still locked both vulnerable versions. The older elliptic-curve dependency keeps crypto-bigint 0.5.5, and ed25519-dalek 2.2.0 keeps curve25519-dalek 4.1.3.

Both versions are absent from the contract WASM target graph. The native test graph still includes them and the strict audit remains a release gate. The fixed versions must resolve together with a compatible Stellar Host and pass both the native and Testnet checks.
