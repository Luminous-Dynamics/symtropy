# FAS-003 committee model

A dependency-free, protocol-neutral Rust model for the first Symtropy Fair-Play
Assurance (SFPA) committee-safety vertical slice.

## Status

**Research model only — not production consensus and not yet test-verified.**

This crate deliberately does not implement:
- cryptographic signatures, key custody, canonical wire encoding, or networking;
- a production PBFT/HotStuff/DAG protocol;
- liveness under partial synchrony;
- committee selection or Sybil resistance;
- safe live committee reconfiguration or cross-shard atomicity;
- game physics, client attestation, anti-cheat detection, or Holochain integration.

The toy transition machine is a bounded score-update oracle used only to exercise
proposal validity, voting, quorum checks, and conflicting-certificate safety.

The model represents signatures as in-memory `Vote` values produced by the
model API. That is a test abstraction, **not cryptographic authentication**.
Player intent admission is also an explicit fixture: the model checks that a
proposal preserves the admitted player/sequence/command tuple, but it does not
verify a client's signature or establish human origin. The Byzantine set is
injected by the test harness, not discovered by a real identity or
operator-independence system.

## Run

From this directory:

```sh
cargo test --offline
cargo fmt -- --check
```

No third-party crates are required.

## First modeled profile

- Four validators: IDs 1, 2, 3, 4.
- Fault budget: one Byzantine validator (ID 4 in the fixture).
- Quorum: three distinct validators (2f+1).
- One shard and one authority epoch at a time.
- A validator may vote only once per slot if it is modeled honest.
- A Byzantine validator may equivocate and vote for both proposals.
- Every finalizer independently re-executes the toy transition invariants.
- Player intents are admitted at a modeled input boundary before proposal voting.
- Proposals bind the admitted player/sequence/command, shard, epoch, height,
  prior/resulting state, ruleset digest, and execution-profile digest.
- A proposer cannot replace an already admitted command for the same
  player/sequence in the model.
- A minority partition cannot finalize.
- Old/future epochs are rejected by the active committee profile.

## Safety properties exercised

1. A proposer cannot finalize with its own vote.
2. A two-validator partition cannot finalize a three-of-four certificate.
3. Duplicate signers do not count twice.
4. A non-member cannot vote.
5. A stale/future epoch cannot be accepted by the active committee.
6. Honest validators reject invalid transitions and prevent equivocation.
7. Even a structurally sufficient certificate is rejected if independent
   transition validation fails.
8. Replayed player intent sequences are rejected.
9. For every pair of two-honest-validator subsets in the three-honest-node
   four-validator committee, the subsets intersect; the honest vote lock
   prevents a second conflicting three-of-four certificate even when the
   Byzantine validator equivocates.

These are bounded model tests, not a proof of a production protocol. The
quorum-intersection argument assumes no more than f Byzantine validators,
honest validators enforce the modeled vote lock, and vote identities are
authentic. Production cryptography and reconfiguration require separate work.

## Next work

- Add explicit signed/canonical transition envelopes after choosing a reviewed
  cryptographic and serialization contract.
- Extend model exploration to all bounded message schedules, not just the
  quorum-intersection fixtures.
- Specify and verify handover/reconfiguration before modeling an epoch change
  as operationally safe.
- Compare at least two established BFT families on identical deterministic
  transition traces.
- Build a separate multi-process harness once real authenticated transport is
  available.
