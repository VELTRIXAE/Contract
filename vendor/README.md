# Soroban dependency remediation

These Apache-2.0 sources come from the published soroban-sdk 22.0.11 and
soroban-env-host 22.1.3 crates. The source revisions are preserved in
each directory's .cargo_vcs_info.json. The public crate checksums are
recorded in the parent commit's Cargo.lock.

The local patches upgrade ECDSA and the curve libraries together with
Ed25519. The host adopts the updated ECDSA trait bounds and SEC1 API.
Its built-in test helper retains the deterministic test RNG and consumes
the same 32 seed bytes. The address test generates a dummy seed at runtime instead of embedding a seed string. AMM and aggregator source code is unchanged.

The workspace pins `stellar-xdr =22.1.0` through Soroban Env Common. The
vendored crate is the published Apache-2.0 release at source revision
`e13922970800d95b523413018b2279df42df3442`. Its published archive SHA-256 is
`2ce69db907e64d1e70a3dce8d4824655d154749426a6132b25395c49136013e4`.
Both generated channels apply Stellar's [upstream bounds fix][xdr-fix] for
[GHSA-x57h-xx53-v53w][xdr-advisory]. String parsing now validates the decoded
byte length with the existing checked conversion. The crate version and
protocol definitions stay pinned to match the SDK. The separate spec tool
already uses stellar-xdr 28.0.0.

[xdr-fix]: https://github.com/stellar/rs-stellar-xdr/commit/1f840013c3e2fca0321fb844b048afa01d10dda6
[xdr-advisory]: https://github.com/advisories/GHSA-x57h-xx53-v53w

Audit the root workspace and the spec tool lockfile with unmodified
cargo-audit. Remove the vendored copies once a supported Stellar release
resolves the patched dependency versions. Where the resulting WASM digest
differs from a deployed digest, verify the new artifact on Testnet before
using it in a deployment manifest.
