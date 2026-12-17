# Firstlight Bent Feeder: isolation state versus independent verification evidence v0.1

**Status:** source-grounded design gap and abstract reference contract; no production change made.  
**Tracking:** [#8143](https://github.com/Luminous-Dynamics/symtropy/issues/8143)  
**Reviewed source baseline:** `Luminous-Dynamics/symtropy` main, 17 December 2026.

## Finding

The Bent Feeder action contract names `VerifyDeEnergized` as a local instrument verification. In the current `symtropy-firstlight-bent-feeder` implementation:

- `IsolateUpstream` sets `energized = false`, `isolated = true`, and `verified_dead = false`;
- `VerifyDeEnergized` checks only `isolated && !energized`, then sets `verified_dead = true`;
- repair and energization subsequently trust that boolean.

That makes the “verification” a consequence of the same state mutation it is intended to independently qualify. The model has no separate evidence for alternate sources, stored energy, required measurement coverage, instrument validity or receipt freshness.

This is a mismatch between the event's semantics (“a measurement was made”) and the evidence actually represented (a boolean inferred from isolation state). This report does not claim the fixture is a real electrical engineering simulator.

## Proposed state/evidence separation

Treat these as different types/concepts:

1. **Source/isolation state:** what the world model says about source topology and the isolation controls.
2. **Measurement evidence:** scoped observations produced by an instrument/actor under a named world revision.
3. **Verification decision:** a bounded evaluator decides whether the required evidence is complete, current, authorized and internally consistent.
4. **Repair/test authorization:** consequential actions consume the verification decision/receipt and revalidate it against the current world revision.

A change to relevant source topology or feeder state invalidates the earlier receipt. Missing, stale, contradictory or unauthorized evidence defers/rejects the operation; safe refusal, specialist escalation or relocation remain valid gameplay outcomes.

The exact player-facing actions and domain rules must be reviewed by the Firstlight gameplay/safety owner. The game should remain legible and dramatic, not become an electrical work checklist.

## Abstract reference fixture

The companion local reference contract `feeder_verification.py` defines a deliberately abstract game-domain evidence contract:

- source-set identity and digest;
- actor authorization fixture;
- world revision and tick;
- instrument pre/post integrity checks and calibration receipt identifier;
- unique required measurement points and source references;
- measurement freshness, completeness and result classification;
- fail-closed repair gate.

It does not represent voltage, equipment ratings, test methods, electrical-code compliance, or real-world procedures. Receipt strings are references in a fixture, not cryptographic signatures or authenticated external evidence. Production must use existing game-state, IRIS/authority and provenance owners rather than create another evidence database.

## Executed negative controls

The local Python reference suite passes 15 tests. It accepts a complete, current fixture and rejects or defers:

- isolation without a receipt;
- alternate feed remains possible;
- stored energy unresolved;
- instrument pre-check or post-check failure;
- missing measurement point;
- contradictory measurement;
- stale world revision;
- source topology change after receipt;
- expired receipt;
- unauthorized actor;
- future-dated measurement;
- unknown source identity.

It also verifies that the repair gate consumes the evaluated receipt rather than a bare isolation boolean.

## Acceptance criteria for the production domain

- [ ] `verified_dead` cannot be set solely by `isolated` / `energized` booleans.
- [ ] A typed verification receipt binds source scope, measurement points, actor/authority, tick, world revision, instrument validity and result provenance.
- [ ] Relevant topology/state changes invalidate the receipt.
- [ ] Repair and bounded re-energization reject absent/stale/invalid/contradictory receipts.
- [ ] Safe refusal, retreat and specialist support remain meaningful options.
- [ ] Chronicle/replay records the verification evidence and its direct dependencies.
- [ ] Negative controls cover missing/stale/contradictory/unauthorized conditions.
- [ ] Player-facing interaction remains understandable and appropriately paced.
- [ ] Physical assumptions are independently reviewed; the game-domain model is not represented as real-world safety guidance.

## Benchmark metrics

Report separately:

- false acceptance of invalid evidence (hard target zero in frozen suite);
- false rejection of complete valid fixture evidence;
- stale-receipt detection rate;
- source-topology-change invalidation latency;
- unauthorized evidence acceptance (hard target zero);
- repair/test rejection under missing or contradictory evidence;
- decision latency and UI legibility under time pressure;
- player understanding of “isolated”, “measured”, “verified” and “still uncertain”.

No single composite score may compensate for false acceptance or unauthorized evidence.
