# FAS Finality Ledger — Checkpoint History, Equivocation and Handover

**Status:** Bounded state-machine research model. It is not a durable production ledger, a BFT protocol, a cryptographic verifier, or cross-shard atomicity implementation.

## 1. Purpose

The FAS cryptographic profile now verifies a constrained COSE_Sign object and a q=2f+1 set of distinct authorized signatures over one transition digest. That proves a specific set of keys signed a specific statement under an active manifest. It does not by itself establish that the statement extends the currently accepted game history.

A stateful finality layer must establish:
- the checkpoint extends the exact previous certificate and state root;
- heights and simulation tick intervals advance without gaps or overlap;
- accepted duplicates are idempotent;
- two different verified certificates cannot both silently occupy the same stream/epoch/height;
- missing predecessor, manifest or snapshot dependencies are indeterminate, not accepted;
- authority handover is explicit and binds the old tip to a replay-verified successor snapshot;
- old-epoch messages are fenced after activation.

## 2. Stream and conflict identity

A stream is keyed by:

```text
(network_id, match_id, shard_id)
```

Within that stream, a certificate conflict key is:

```text
(authority_epoch, height)
```

The full identity is therefore:

```text
(network_id, match_id, shard_id, authority_epoch, height)
```

A certificate digest is content identity, not the stream's state root. The ledger retains both.

## 3. Accepted checkpoint continuity

For each stream, the state machine tracks:
- active authority epoch and validator-set digest;
- committee size and fault budget;
- current height and last tick;
- last accepted certificate digest;
- last accepted state root;
- frozen/safety-violation state.

A candidate checkpoint may advance only when:
1. its upstream verifier outcome is `Verified`;
2. verification receipt matches the active validator-set digest and committee parameters;
3. the committee has (n \ge 3f+1) and (q=2f+1) distinct signers;
4. the conflict key is unused or already contains the identical digest;
5. epoch equals the active epoch;
6. height is the next expected height;
7. parent-certificate digest equals the current tip digest;
8. prior-state root equals the current tip root;
9. tick interval is valid and starts exactly after the last accepted tick.

A missing predecessor or manifest must not cause a fallback to client-supplied state. It yields an indeterminate result without mutation.

## 4. Replay and equivocation semantics

- The same certificate digest at the same conflict key is an idempotent replay, even after later checkpoints have advanced the tip.
- A different **independently verified** digest for an already accepted conflict key is a safety violation. Freeze that stream; do not choose a winner by arrival time, leader preference or last-write-wins.
- An invalid signature or invalid transition does not freeze the stream. It is rejected.
- An indeterminate candidate does not alter the stream and must be retried when missing evidence arrives.
- A frozen stream requires explicit independent adjudication/recovery; no automatic timeout or AI score may unfreeze it.

This is intentionally non-compensatory: safety violation is not offset by throughput or availability.

## 5. Authority handover

A handover from epoch (e) to (e+1) is accepted only when:
- the old committee has supplied a verified q=2f+1 handover receipt under the current manifest;
- the handover identifies the exact current certificate digest and state root;
- activation is fenced at the next checkpoint height;
- the successor committee satisfies (n' \ge 3f'+1);
- the successor independently verifies the precise last-state snapshot under the new ruleset/execution/membership profile;
- the successor's manifest digest is committed by the handover.

After activation:
- certificates in older epochs are stale and cannot advance the stream;
- a certificate in a future, not-yet-activated epoch is rejected;
- the same history tip is preserved; only authority metadata changes;
- the first successor checkpoint must continue from the old tip and begin at the next tick.

The model deliberately requires the successor snapshot verification result rather than assuming a Holochain DHT publication or manifest update is a handover certificate.

## 6. Important trust boundary

The model accepts a typed `VerificationReceipt` as input from an upstream certificate verifier. It checks committee-size, q-of-n, distinct-signer and manifest-digest consistency, but the receipt itself is a Rust value and can be fabricated by a caller.

The production integration must only construct this receipt after:
- parsing the exact constrained COSE_Sign object;
- checking canonical envelope and protected-header bytes;
- verifying each signature and signer identity against the active manifest;
- verifying the validator-manifest trust-anchor chain;
- independently verifying the transition relation and required replay artifacts;
- resolving all critical dependencies (or returning indeterminate).

The current primary and independent crypto crates do not yet verify the external membership trust-anchor authority chain, and the transition oracle does not yet cryptographically commit its hidden witness. This ledger model does not close those gaps.

## 7. Current Rust model

[`finality-ledger-model/`](finality-ledger-model/) is a dependency-free Rust model with 29 authored tests. It covers:
- genesis committee shape;
- valid checkpoint append and exact chain links;
- invalid/indeterminate/non-quorum receipts;
- replay idempotency after tip advancement;
- conflicting-certificate freeze;
- wrong parent/root and tick gap/overlap;
- missing height and manifest bindings;
- valid handover, old-epoch fencing, successor snapshot and committee checks;
- independent stream isolation.

It has not yet passed CI. It is not production persistence, crash recovery, consensus or cross-shard settlement.

## 8. Next qualification stages

1. Run rustfmt, strict Clippy and tests in the isolated crate.
2. Add property-based sequence generation for interleaved submissions, retries, duplicates, partitions and handovers.
3. Bind the state machine to the independent verifier's typed result rather than a freely constructed receipt.
4. Add crash/restart persistence tests and append-only storage proofs.
5. Add multi-process concurrent submission tests and deterministic serialization of ledger decisions.
6. Define cross-shard prepare/commit or joint-certificate protocols separately.
7. Only then compare ledger throughput/recovery latency under matched fault schedules.

No production finality or safe reconfiguration claim is implied.
