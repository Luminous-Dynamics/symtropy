# FAS-CRYPTO-01 — Rust Cryptographic Library and Build Qualification

**Status:** Dependency review and qualification plan. No signing crate or cryptographic dependency has been added by this review. The first five bounded models and the transition oracle remain deliberately dependency-free.

## 1. Recommendation

Use **RustCrypto Ed25519-Dalek 3.0.0 + SHA-2 0.11.x** as the leading implementation candidate for FAS validator votes, subject to the lockfile, backend and interoperability gates in this document.

Keep the actual signature profile narrow:
- FAS computes a domain-separated SHA-256 transition digest from the canonical envelope.
- COSE_Sign is the preferred standard-container candidate; when used, its payload is the 32-byte transition digest and the protected headers bind the COSE algorithm, FAS profile/schema, validator key ID and key version.
- Ed25519 signs the exact COSE `Sig_structure` bytes. This is ordinary Ed25519 over the defined message, **not Ed25519ph**.
- Use a strict verification API (`VerifyingKey::verify_strict`) and explicit canonical/weak-key negative vectors.
- Each validator ID maps to exactly one authorized public key for the active manifest/epoch. The signer ID and key version must be protected by the signature input, not mutable unprotected metadata.

This is a candidate recommendation, not yet an implementation approval. COSE profile details, key encoding, key generation/custody, strict public-key parsing and the independent verifier must be qualified before FAS votes are enabled.

## 2. Current repository dependency baseline

The current `main` Cargo.lock contains `sha2 0.10.9` and does not currently include `ed25519-dalek` or `curve25519-dalek`. The six SFPA model crates remain isolated and dependency-free.

The current workspace CI toolchain is Rust 1.96.0. Ed25519-Dalek 3.0.0 declares Rust 1.85 as its MSRV and uses Rust 2024 edition, so the pinned CI compiler is new enough. Keep the crypto crate isolated from production workspace membership until the review and tests are complete.

## 3. Candidate dependency profile

### ed25519-dalek 3.0.0

The upstream manifest currently declares:
- `ed25519-dalek 3.0.0`, Rust 2024 edition, BSD-3-Clause, MSRV 1.85;
- a runtime `curve25519-dalek = "5.0.0"` dependency with default features disabled and `digest` enabled;
- `sha2 = "0.11"` with default features disabled;
- default feature flags `fast` and `zeroize`.

For the first FAS profile:
- retain the default `fast` and `zeroize` features;
- enable the `signature` feature if the implementation uses the `Signer` / `Verifier` traits;
- do not enable `legacy_compatibility`, `hazmat`, `batch`, `digest` (Ed25519ph) or PKCS#8/PEM without a separately reviewed requirement;
- use strict verification and test malformed/non-canonical signature and public-key cases;
- do not implement key generation from a hard-coded seed or place raw validator private keys in a Holochain DHT/source chain, GitHub, or a shared build artifact.

The `legacy_compatibility` feature explicitly disables stricter signature checks. The `hazmat` feature exposes raw signing/verifying functions and is unnecessary for FAS.

### sha2 0.11.x

Use SHA-256 from the same 0.11 dependency line expected by Ed25519-Dalek 3.0.0, with exact resolved versions captured in the crypto crate's Cargo.lock. The existing workspace's SHA-2 0.10.9 may coexist for unrelated crates; do not pass digest trait objects or generic digest types between 0.10 and 0.11 interfaces. Convert the final digest to a fixed `[u8; 32]` value at the FAS boundary.

Do not turn FAS's SHA-256 transition digest into Ed25519ph by enabling the Ed25519-Dalek `digest` feature. Ed25519ph is a distinct RFC 8032 signature variant with its own prehash/context rules. In the proposed profile, SHA-256 is the FAS object digest; Ed25519 signs the exact COSE Sig_structure message containing that digest.

### COSE container

Evaluate `coset` 0.4.2 as a builder/parser for COSE_Sign, not as a source of implicit FAS policy. Before adoption:
- pin the exact COSE profile version;
- keep all security-significant parameters in protected headers;
- reject unsupported critical headers and algorithm substitution;
- bind key ID/version to the active FAS validator manifest;
- require a fixed payload representation and byte-level test vectors;
- prove that signer order, header ordering, payload encoding and parser normalization cannot change certificate meaning.

COSE signature verification must operate on the RFC-defined Sig_structure bytes. The FAS transition digest remains the payload; it is not interchangeable with the COSE structure digest or signature bytes.

If COSE's exact profile cannot be made interoperable across implementations, defer the COSE dependency and keep the certificate-container choice open. Do not improvise a second, ad hoc signing encoding.

## 4. Curve25519-Dalek advisory and lockfile requirements

**Security advisory: RUSTSEC-2026-0620.** The advisory reports an AVX-512 IFMA backend arithmetic bug affecting curve25519-dalek versions 1.1.0 through 5.0.0 when that backend is used. Under the affected path, point multiplication can return an invalid result; the documented impact includes valid signatures under attacker-chosen public keys being rejected. This is not a claim that Ed25519 signatures can generally be forged.

The advisory identifies the serial, Fiat and AVX2 SIMD backends as unaffected. Curve25519-Dalek 5.1.0, released 2026-11-29, fixes the AVX-512 IFMA issue. This vulnerability is conditional on selecting the affected x86-64 AVX-512 IFMA backend; it is not a claim that every Curve25519-Dalek build is affected. Release builds must not force `target-cpu=native` or AVX-512 target features. [RustSec RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620).

A second relevant historical advisory, [RUSTSEC-2024-0344](https://rustsec.org/advisories/RUSTSEC-2024-0344.html), described timing variability in `Scalar29::sub`/`Scalar52::sub` before Curve25519-Dalek 4.1.3. The proposed 5.1.0 floor is newer than that fix. Both issues reinforce why resolved dependency versions and compiler/backend choices must be audited rather than inferred from top-level Cargo.toml constraints.

Ed25519-Dalek 3.0.0 declares `curve25519-dalek = "5.0.0"`. That is a Cargo caret requirement and permits 5.1.0, but a stale lockfile can retain 5.0.0. Therefore:

1. Require `curve25519-dalek >= 5.1.0` in every FAS crypto lockfile.
2. Resolve/update and commit the exact lockfile; do not rely on a fresh resolver every build.
3. Run `cargo tree -i curve25519-dalek` and `cargo tree -d` in CI and retain the output.
4. Run `cargo audit` (or the approved RustSec audit equivalent) and fail closed on the advisory or any newly introduced applicable advisory.
5. Do not force `target-cpu=native`, `+avx512ifma`, `+avx512vl`, or a backend override in release builds. Keep reproducible target profiles and the library's documented backend selection.
6. Exercise the selected patched library on supported x86-64 and non-x86-64 targets, including the actual runtime/compile-time backend configurations used in deployment.
7. Add an explicit dependency-floor regression check so a later lockfile update cannot silently return to 5.0.0.

The 5.1.0 minimum is a dependency floor for this stack, not proof that every CPU backend, compiler or build configuration is safe. Review later RustSec advisories and upstream backend changes continuously.

## 5. Signing and verification API constraints

- Sign only the explicitly specified FAS/COSE signature input. Never serialize an arbitrary Rust struct with generic JSON and sign those bytes.
- Use strict signature verification, not an API chosen solely for speed.
- Keep `legacy_compatibility`, `hazmat`, and batch-verification features disabled for the initial profile.
- Validate validator public keys and signatures against RFC 8032 known-answer vectors and explicit canonicality/weak-key negative controls.
- Use separate test vectors for: FAS transition digest, COSE protected headers, COSE Sig_structure, Ed25519 signature bytes and final certificate validation. One valid signature must not stand in for all those checks.
- A second independently implemented verifier (for example, an audited platform crypto implementation after licensing and support review) should verify the generated FAS signature vectors. Do not treat signing and verifying with the same implementation as independent reproduction.
- The cryptographic library establishes a signature under a key; FAS membership/epoch logic establishes whether that key was authorized; control-domain evidence addresses whether the key/host is independent. These remain separate checks.

## 6. Key lifecycle and custody

The cryptographic crate must not own the deployment's root authority or silently generate persistent validator keys in application startup.

Specify separately:
- validator key provisioning and entropy source;
- protected storage/HSM or operating-system key custody profile;
- private-key export policy;
- key rotation and revocation;
- key-version and manifest activation windows;
- compromise response and retroactive certificate audit;
- operator/control-domain attribution evidence;
- reproducible signing binary and release provenance.

The public key and key version may be in an authorized validator manifest. Private key bytes must never be published to a public Holochain DHT or included in replay/evidence receipts.

## 7. Required crypto qualification fixture

Build a standalone `crypto-profile/` crate only after this review is accepted. It should include:
- pinned Ed25519-Dalek, SHA-2 and transitive curve versions;
- a locked Cargo.lock with curve25519-dalek >=5.1.0;
- RFC 8032 positive known-answer vectors;
- malformed/non-canonical signatures, weak/non-canonical public-key and wrong-key negative controls;
- exact FAS transition digest and COSE Sig_structure vectors;
- cross-verification by a second implementation;
- strict feature audit confirming no `legacy_compatibility`, `hazmat` or unintended batch/digest mode;
- `cargo tree`, `cargo tree -d`, `cargo audit`, rustfmt, strict Clippy and offline unit tests;
- backend/build target capture, including rustc version, target triple and RUSTFLAGS;
- tests on the supported deployment targets and a regression check against RUSTSEC-2026-0620.

Do not add the dependency to the production workspace until this isolated crate passes review. Once qualified, keep the crypto crate independent and expose typed digest/signature/manifest interfaces to the FAS verifier.

## 8. Implementation status in the research branch

An isolated `crypto-profile/` crate has now been authored and now shares its exact language-neutral envelope, manifest, digest, COSE and signature vectors with the independent `ring` verifier in `independent-verifier/`. It implements
domain-separated SHA-256 transition digests, deterministic COSE protected
headers, RFC 9052 `Signature` `Sig_structure` construction, Ed25519 signing,
strict verification, manifest key binding and distinct-signer q=2f+1 quorum
checks. It currently has 35 authored tests, including RFC 8032 and frozen
Sig_structure vectors.

The crate does not yet have a committed generated Cargo.lock. Its dedicated
CI job generates a lockfile, asserts exact resolved versions (Ed25519-Dalek
3.0.0, SHA-2 0.11.3, Curve25519-Dalek 5.1.0), prints the dependency tree, runs
cargo-audit and publishes the generated lockfile artifact. This is a
qualification step, not a substitute for reviewing and committing a release
lockfile before production integration.

The implementation now encodes and parses a constrained COSE_Sign object with exact protected headers, attached transition-digest payload and empty unprotected maps. It still does not verify the manifest trust-anchor authority chain, implement key custody/rotation/HSM, or provide a consensus protocol. The COSE_Sign profile is a narrow FAS subset, not a general-purpose COSE parser. No production signature/finality claim is made.

## 8. Independent verifier comparison

A second, deliberately separate verifier now exists in
[`independent-verifier/`](independent-verifier/). It uses `ring 0.17.14`
rather than Ed25519-Dalek and independently encodes the manifest digest,
COSE protected headers and RFC 9052 `Signature` `Sig_structure`. A fixed
four-validator fixture was generated independently with Python's
OpenSSL-backed Ed25519 implementation. It checks the exact public keys,
manifest digest, transition digest, COSE structure bytes and all four
signatures; it accepts a 3-of-4 certificate and rejects tampering, replay,
wrong epoch/network/key version, duplicate signers and insufficient quorum.

This improves interoperability confidence but is not formal verification and
does not fully parse a serialized COSE_Sign object. The common envelope bytes
still come from the separately tested canonical-envelope crate, and the
validator trust-anchor authority chain remains external. The `ring` verifier
adds its own pinned dependency and generated lockfile/audit lane.

## 9. Decision

**Preferred candidate:** Ed25519-Dalek 3.0.0 + SHA-2 0.11.x, with `curve25519-dalek >= 5.1.0`, default `fast` + `zeroize`, `signature` only if required for trait APIs, strict verification, and no unsafe/legacy feature flags.

**Not yet approved:** a production key-generation path, COSE library integration, validator key custody, cryptographic quorum certificate implementation, or production BFT use.

This is a conditional library recommendation and lock/build requirement, not a claim that signatures or FAS certificates have been implemented.
