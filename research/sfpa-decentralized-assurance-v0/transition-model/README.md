# FAS-CONF-01 common transition fixture

A dependency-free Rust reference model for the first hidden-state confidentiality
experiment: one shard, two players, one hidden entity, one scan/reveal action,
and three recipient views.

## Status

**Deterministic reference oracle only — 26 tests authored.** The first five
standalone model crates passed strict Clippy and tests (69/69) in CI run
[#49755508522](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49755508522).
This crate is included in exact-head run [#49756568953](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49756568953),
which is currently pending; do not count these 26 tests as passing yet. It contains no cryptographic
commitment, signature, MPC, secret-sharing, ZK, TEE, network, or finality
implementation. It is deliberately small enough to port independently into
MPC and ZK candidates.

## Frozen transition

A scanner submits a bounded-radius scan in a monotonic authority epoch. The
reference transition validates the match/shard/epoch/slot, prior-state-root
binding, opaque intent-commitment binding, ruleset/profile/policy digests, scanner identity, intent sequence,
coordinate bounds, and scan radius.

The game rule is integer-only:

`dx² + dy² <= radius²`

The boundary is inclusive. Checked integer arithmetic is used; floating-point
rounding is not part of this oracle.

## Query-composition limit

The single-scan profile has a one-action query budget per authority epoch. This
is a deliberately bounded fixture, not a universal game mechanic. It captures
an important leakage distinction: one response may be policy-authorized, while
repeated hit/miss queries can compose into triangulation or binary-search style
location inference. The oracle prevents unlimited probes within this profile
by decrementing budget on every result. Future profiles may define a different
budget, cooldown, coarse-graining or reveal policy, but those controls must be
part of the committed ruleset and proven in the same transition relation.

This budget does not guarantee zero information leakage and is not differential
privacy. It limits the number of information-bearing queries under this exact
fixture; public outputs and other game mechanics may still disclose information.

## Recipient outputs

- **Scanner:** receives `ContactFound(entity_id, position)` only when the
  hidden entity lies inside the scan radius; otherwise receives `NoContact`.
- **Entity owner:** receives its own entity position.
- **Spectator:** receives only a public `ScanResolved(scanner, slot)` event.
  That public event is intentionally identical for hit and miss. It does not
  include the scan origin, radius, hit bit, entity ID, or entity position.

The event is a declared public disclosure. Whether real game design should
publish that event at all is a policy decision; the fixture makes the choice
explicit and testable.

## Canonical intent and next-state bytes

`ScanIntent::canonical_bytes()` and `NextState::canonical_bytes()` return
stable, explicit little-endian encodings with separate domain/version tags.
They include the consumed query budget in the next-state encoding. They are
**not cryptographic commitments or signatures**. The transition
statement carries an opaque intent-commitment fixture value, but this oracle
does not compute or verify it. MPC/ZK candidates must cryptographically bind
the canonical intent bytes, prior state commitment and resulting state bytes
under a separately specified scheme, then prove the same byte-level semantics.

The prior `StateRoot` and intent commitment are opaque 32-byte fixture values.
The prior root is equality-checked and the intent commitment is carried into
the public statement; neither is computed, signed or authenticated here. The reference oracle does
not claim state-root soundness, proof soundness, validator quorum safety, or
confidentiality.

## Why this matters

The existing `confidentiality-model` counts declared plaintext/share/proof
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

```sh
cargo fmt -- --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
