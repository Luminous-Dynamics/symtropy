# FAS-CONF-01 common transition fixture

A dependency-free Rust reference model for the first hidden-state confidentiality
experiment: one shard, two players, one hidden entity, one scan/reveal action,
and three recipient views.

## Status

**Deterministic reference oracle only — 18 tests authored, not yet CI-verified.** It contains no cryptographic
commitment, signature, MPC, secret-sharing, ZK, TEE, network, or finality
implementation. It is deliberately small enough to port independently into
MPC and ZK candidates.

## Frozen transition

A scanner submits a bounded-radius scan in a monotonic authority epoch. The
reference transition validates the match/shard/epoch/slot, prior-state-root
binding, ruleset/profile/policy digests, scanner identity, intent sequence,
coordinate bounds, and scan radius.

The game rule is integer-only:

\`dx² + dy² <= radius²\`

The boundary is inclusive. Checked integer arithmetic is used; floating-point
rounding is not part of this oracle.

## Recipient outputs

- **Scanner:** receives \`ContactFound(entity_id, position)\` only when the
  hidden entity lies inside the scan radius; otherwise receives \`NoContact\`.
- **Entity owner:** receives its own entity position.
- **Spectator:** receives only a public \`ScanResolved(scanner, slot)\` event.
  That public event is intentionally identical for hit and miss. It does not
  include the scan origin, radius, hit bit, entity ID, or entity position.

The event is a declared public disclosure. Whether real game design should
publish that event at all is a policy decision; the fixture makes the choice
explicit and testable.

## Canonical next-state bytes

\`NextState::canonical_bytes()\` returns a stable, explicit little-endian
encoding of the resulting state. It is **not a cryptographic digest**. MPC/ZK
candidates may commit to these bytes with their own separately specified
cryptographic commitment/hash and must prove the same byte-level semantics.

The prior \`StateRoot\` is an opaque 32-byte fixture value used only for equality
binding. It is not computed or authenticated here. The reference oracle does
not claim state-root soundness, proof soundness, validator quorum safety, or
confidentiality.

## Why this matters

The existing \`confidentiality-model\` counts declared plaintext/share/proof
knowledge, but it does not define the concrete transition all candidates must
agree on. This crate supplies that common relation and exact output oracle.
Candidate implementations must use the same frozen inputs and compare:

1. transition acceptance/rejection;
2. canonical next-state bytes;
3. public statement;
4. scanner / owner / spectator projections;
5. exact role-by-role plaintext, share, witness and transcript access.

Matching these outputs does not establish confidentiality. The exposure model
and cryptographic negative controls remain separate.

## Run

\`\`\`sh
cargo fmt -- --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
\`\`\`
