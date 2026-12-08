# Soroban dependency remediation

These Apache-2.0 sources come from the published soroban-sdk 22.0.11 and
soroban-env-host 22.1.3 crates. The source revisions are preserved in
each directory's .cargo_vcs_info.json. The public crate checksums are
recorded in the parent commit's Cargo.lock.

The local patches upgrade ECDSA and the curve libraries together with
Ed25519. The host adopts the updated ECDSA trait bounds and SEC1 API.
Its built-in test helper retains the deterministic test RNG and consumes
the same 32 seed bytes. The address test generates a dummy seed at runtime instead of embedding a seed string. AMM and aggregator source code is unchanged.

Audit the root workspace and the spec tool lockfile with unmodified
cargo-audit. Remove the vendored copies once a supported Stellar release
resolves the patched dependency versions. Where the resulting WASM digest
differs from a deployed digest, verify the new artifact on Testnet before
using it in a deployment manifest.
