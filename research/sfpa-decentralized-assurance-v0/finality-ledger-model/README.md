# FAS finality ledger model

A dependency-free model of the stateful layer that consumes **already verified**
FAS checkpoint certificates and advances a match/shard history.

## Why this exists

A cryptographically valid q-of-n certificate is not by itself a safe state
history. A finality ledger must also ensure:
- parent-certificate and prior-state-root continuity;
- monotonic checkpoint heights and contiguous tick intervals;
- replay idempotency;
- no two different accepted digests for the same
  (network, match, shard, epoch, height);
- typed invalid and indeterminate outcomes;
- explicit epoch handover fenced by the prior accepted tip;
- old-epoch certificate rejection after the successor epoch activates.

The model rejects last-write-wins. If two independently verified but conflicting
certificates appear for the same conflict key, the stream is frozen and a safety
violation is reported.

## Trust boundary

This crate does **not** implement signatures, COSE parsing, validator-manifest
trust anchors, BFT consensus, key custody, storage durability, networking or
cross-shard atomicity.

A `VerificationReceipt` is an input contract representing a result from the
upstream independent certificate verifier. This model checks the receipt's
committee-size/quorum/member-count/manifest bindings, but a caller can construct
a Rust value: only the upstream cryptographic verifier can establish that the
receipt truthfully corresponds to valid signatures.

Missing predecessor, manifest or snapshot dependencies are **indeterminate**,
not accepted. These outcomes do not mutate the current ledger tip.

## Run

```sh
cargo fmt --manifest-path Cargo.toml -- --check
cargo clippy --manifest-path Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path Cargo.toml
```

Standalone Cargo workspace; no third-party dependencies; outside the production
Symtropy workspace.

## Current reference profile

The fixture uses four validators, f=1 and q=3. It models one shard's checkpoint
history, followed by an explicit 1→2 authority epoch handover and activation of
a successor validator-set digest. It is not a production consensus or durable
ledger implementation.
