# Dependency security

The contract workspace uses a documented local patch of Soroban SDK 22.0.11
and Soroban Env Host 22.1.3. The patched native host graph resolves
`crypto-bigint 0.7.12` and `curve25519-dalek 5.1.0`. See the
[SDK and host source notes](../vendor/README.md).

- [RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387.html)
- [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html)
- [RUSTSEC-2026-0675](https://rustsec.org/advisories/RUSTSEC-2026-0675.html), addressed by the root lockfile update to `ecdsa 0.17.1`

The published Soroban host 30.0.1 still requires elliptic-curve 0.13 and
ed25519-dalek 2.x. Those versions cannot resolve both patched dependencies.
The local patch updates both crypto dependency families and checks Ed25519,
secp256k1, and P-256 against public reference signatures in the host.

Run the audits on both lockfiles and inspect the resolved native dependencies.

```sh
cargo audit --file Cargo.lock
cargo audit --file tools/spec-tool/Cargo.lock
cargo tree --locked -i crypto-bigint
cargo tree --locked -i curve25519-dalek
```

The AMM WASM digest changed when rebuilt against the local SDK patch.
Reverify the resulting artifact on Testnet before adding its hash to a
deployment manifest.

The workspace also backports the Stellar XDR string bounds check for
[GHSA-x57h-xx53-v53w](https://github.com/advisories/GHSA-x57h-xx53-v53w).
Soroban Env Common requires stellar-xdr 22.1.0, so Cargo resolves the patched
local crate for that exact version. The AMM test suite checks decoded string
bounds through the SDK's XDR re-export. See the [vendor source and patch
notes](../vendor/README.md).
