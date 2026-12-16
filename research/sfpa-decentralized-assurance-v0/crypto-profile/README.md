# FAS cryptographic vote profile

This isolated Rust crate implements the first cryptographic boundary for FAS-002:
- domain-separated SHA-256 transition digests over the canonical 17-field FAS envelope;
- deterministic constrained COSE_Sign container encoding/parsing with exact body/signer protected headers, attached digest payload and empty unprotected maps;
- RFC 9052 `Signature` `Sig_structure` construction;
- Ed25519 signing and strict verification;
- validator-manifest binding to network, shard, epoch, activation height and validator-set digest;
- distinct-signer (2f+1) quorum verification for an (n ge 3f+1) committee.

## Explicit status

**Research profile; not production-approved.** This crate does not:
- implement a general-purpose COSE parser or all COSE profiles;
- authorize the validator-manifest trust anchor or verify manifest governance signatures;
- implement key generation, persistence, HSM integration, revocation or key rotation workflow;
- implement a BFT consensus protocol, epoch handover, evidence storage or Holochain zome;
- claim cross-language interoperability until independent implementations consume the frozen vectors;
- claim protection against a compromised host or key-custody domain.

The manifest carries a trust-anchor digest and predecessor digest, but this crate only commits to them in the manifest digest. An independent authority verifier must validate the trust chain before using the manifest.

The COSE payload is the 32-byte FAS transition digest. Ed25519 signs the exact RFC 9052 `Sig_structure` bytes. This is ordinary Ed25519 over the COSE structure, **not Ed25519ph**.

## Dependency floor

- `ed25519-dalek = 3.0.0`; default `fast` and `zeroize` remain enabled; `signature` enables the RustCrypto signer trait.
- `sha2 = 0.11.3`.
- `curve25519-dalek = 5.1.0` is pinned directly and exactly to exclude RUSTSEC-2026-0620's affected 1.1.0–5.0.0 range; it is also newer than the 4.1.3 fix for historical RUSTSEC-2024-0344.
- No `legacy_compatibility`, `hazmat`, `batch`, or Ed25519ph feature is enabled.
- No host-specific AVX-512 feature or `target-cpu=native` flag is forced.

**Lockfile caveat:** this initial commit pins the direct crypto versions but does not yet include a committed generated `Cargo.lock`. CI must generate and inspect the lockfile, assert the resolved Curve25519-Dalek version, run `cargo tree`/audit checks and publish the generated lockfile for independent review. Do not deploy from a floating transitive dependency resolution. A committed reviewed lockfile is an exit gate before production integration.

## Run

```sh
cargo fmt --manifest-path Cargo.toml -- --check
cargo clippy --manifest-path Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path Cargo.toml
```

The crate is outside the production workspace and has its own Cargo workspace boundary. It forbids unsafe code. Its use of cryptographic dependencies means its CI lane fetches dependencies, generates a temporary lockfile, verifies the dependency floor, audits the resolved graph and then tests with that lockfile. This temporary CI lockfile is not a substitute for the committed lockfile required by the production gate.

## Fixed tests

The 23 tests include RFC 8032's first Ed25519 known-answer vector, a frozen COSE Sig_structure byte vector, manifest-order canonicalization, 3-of-4 quorum acceptance, insufficient quorum, duplicate signer, wrong epoch/network/key version, altered transition, key mismatch, weak/non-canonical public keys and manifest binding controls.
