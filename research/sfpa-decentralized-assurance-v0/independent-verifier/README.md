# FAS independent certificate verifier

This crate independently verifies the FAS transition digest and Ed25519 votes
using **ring 0.17.14**, without depending on the primary
`ed25519-dalek` implementation or the `crypto-profile` crate.

It independently implements:
- SHA-256 domain-separated transition and validator-manifest digests with
  `ring::digest`;
- the FAS validator-manifest canonical byte encoding;
- COSE body/signer protected headers;
- RFC 9052 `Signature` `Sig_structure` encoding;
- Ed25519 verification with `ring::signature::ED25519`;
- membership/epoch/key-version binding and the q=2f+1 quorum rule.

## Cross-implementation fixture

The frozen 4-validator fixture uses fixed Ed25519 public keys and signatures
generated independently with Python's OpenSSL-backed Ed25519 implementation.
It includes exact manifest and transition digest vectors, the complete COSE
`Sig_structure` for validator 1, and four signatures over the same transition.
Both this verifier and the primary Ed25519-Dalek profile consume the same
[language-neutral fixture](../fixtures/fas-v1-cross-implementation-vectors.txt),
so they cannot silently exercise different inputs.
The verifier must accept the 3-of-4 certificate and reject wrong roots,
signers, epochs, key versions, replayed/altered envelopes and insufficient
quorums.

This is stronger than signing and verifying exclusively with one library. It
is still a bounded interoperability test, not a formal proof that either
implementation is correct or that every external COSE implementation agrees.

## Security boundary

This crate does **not**:
- parse a full serialized `COSE_Sign` container or apply all COSE critical
  header rules;
- verify the manifest trust-anchor signature/governance chain;
- verify real-world beneficial ownership or operator independence;
- manage key provisioning, HSM custody, revocation or rotation;
- implement BFT consensus, handover, network transport or Holochain;
- establish production performance or platform coverage.

It accepts typed votes and reconstructs the exact COSE signature input itself.
The canonical envelope bytes are supplied by the shared, separately tested
`certificate-envelope-model`. The independent implementation begins at the
digest, manifest, COSE structure and signature-verification layers.

## Dependency

`ring = 0.17.14` is pinned exactly and isolated from the production workspace.
No `ed25519-dalek`, `curve25519-dalek` or `sha2` dependency is introduced by
this verifier. The dedicated CI job generates a temporary lockfile, audits it,
and uploads it for review. A committed, reviewed lockfile remains mandatory
before production use.

## Run

```sh
cargo fmt --manifest-path Cargo.toml -- --check
cargo clippy --manifest-path Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path Cargo.toml
```

The crate forbids unsafe code. Its source contains 17 authored tests, pending
exact-head CI.
