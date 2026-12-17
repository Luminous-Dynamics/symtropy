# WORLD-EXPERIMENT-CONTRACT-001 v0.1

Status: research contract and schema draft. No comparator implementation or benchmark result is claimed.

## Purpose

This contract composes source-owned experiment artifacts into a typed manifest and an independently inspectable pair-comparison report. It answers two questions:

1. Are these runs comparable for this particular metric and scope?
2. What is the strongest claim their evidence actually supports?

The manifest is a **join record**, not another canonical world-state store, event journal, physics engine, replay system, random-number system, causal inference engine, capture producer, benchmark evaluator or custody authority.

## Why this is a frontier

A static scene or next-frame score says little about how a world behaves when acted upon. WBench (May 2026) evaluates multi-turn interaction; WMEval (October 2026) evaluates physical-causal coherence against simulator-derived state; the 2026 world-model benchmark survey identifies a need for intervention-based and closed-loop evaluation. Native engine work is also advancing: Box2D 3.2 adds record/replay and experimental snapshots, while Rapier documents separate local and cross-platform determinism guarantees.

Symtropy should not attempt to win by imitating editor features or by asserting a single deterministic flag. It should make a world experiment **inspectable, comparable, falsifiable and reproducible across evidence layers**.

## Existing owners

This contract consumes, but does not replace:

- #4687 — action-conditioned world-model decision utility.
- #6670 — physical-fidelity and decision-transfer tournament.
- #6806 — anytime-valid statistical certification of paired policy comparisons and Pareto frontiers.
- #8075 — replay determinism and checkpoint qualification.
- #3543 — event-addressed exogenous randomness and coupling.
- #8069 / #8070 / #8135 — causal parents, replay/snapshot equivalence and durable journals.
- #6754 — independent evaluation custody and candidate isolation.
- #1999 — provenance-aware visual capture receipts.
- #8152 — causal-path and output-digest receipts.
- #8176 / #8186 — read-only in-engine Observatory.
- #1245 — causal history cones and first-divergence explanation.

The manifest contains typed references to those artifacts and the identity fields needed to join them. It must not copy their schemas, reducers, validators or authority semantics.

## Files

- `schemas/world-experiment-manifest.v0.1.schema.json` — per-run identity and artifact references.
- `schemas/world-experiment-pair-comparison.v0.1.schema.json` — per-metric comparison result pinned to exact left/right manifest references and digests.
- `fixtures/manifest-minimal.v0.1.json` — shape example only.
- `fixtures/pair-mixed-comparability.v0.1.json` — illustrates why comparability is metric-specific.

The examples use `urn:example:` references and all-zero/all-one digest strings as schema-shape placeholders. They are not resolvable artifacts and must never be treated as verified receipts or benchmark evidence.

## Manifest rules

Every run binds scenario identity, execution disposition, source/build/engine/physics/toolchain identity, initial-state identity and qualification, policy revision and candidate input privileges, observation profile and schedule, intervention declaration, randomness/coupling state, fidelity validity, resource budget and artifact references. The evidence vocabulary includes dedicated `toolchain_lock` and `observation_schedule` kinds so those identity digests can be bound to their exact source bytes rather than left as untyped metadata.

Unknown is a first-class value. A missing checkpoint receipt is not replaced by a seed. A source commit is not a build digest. A digest proves bytes, not truth, authorship, authorization or physical validity.

### Access planes

For action-utility experiments, candidate-produced `action_prediction` artifacts are candidate-visible outputs: they contain the model's proposed per-action outcomes/ranks, not evaluator truth. The corresponding `evaluation_report` contains oracle outcomes, scored regret and other evaluator-derived results, and must remain evaluator-only or owner-internal. A digest or visibility label alone does not establish issuer authenticity or actual process isolation; those remain separate custody/qualification claims.\n\nThe observation section separates candidate-visible inputs from evaluator-only references. Candidate input references and the observation profile may be candidate-visible or public metadata; evaluator-only references must remain evaluator-only. A full run manifest can contain evaluator references and therefore must not be exposed as a candidate input. Pair-comparison reports bind both exact manifest byte streams using owner-internal/evaluator-only references.

The manifest also records the policy's declared candidate-input privileges. If a policy receives simulator state, hidden topology, evaluator truth, future observations or post-intervention outcomes, an isolation-sensitive claim must be rejected or marked unsupported by the semantic evaluator; schema validity is not proof of isolation.

The schema is intentionally strict for v0.1. Breaking changes require a new schema version. The schema validates shape and local constraints only; semantic checks require the comparator.

## Metric-specific pair comparator

The comparator emits one of four dispositions **for each metric**:

- `COMPARABLE`: declared invariants match and differences fit the intervention contract.
- `NON_COMPARABLE`: a required identity, initial state, policy, observation, budget, or coupling invariant differs.
- `INVALID`: malformed, contradictory, incomplete, or integrity-failing evidence.
- `UNSUPPORTED`: the requested comparison exceeds the qualified determinism, fidelity, or measurement envelope.

It must return field-level invariant outcomes and reasons. A caller cannot set a boolean such as `comparable=true` to bypass it.

A pair may be comparable for task completion while not comparable for pixel equality. Same-build replay does not establish cross-platform determinism. A renderer configuration mismatch invalidates a pixel-equivalence claim, but does not automatically invalidate every task-outcome comparison.

### Statistical handoff

The pair comparator is a **single-pair evidence/eligibility gate**, not an estimator or leaderboard. The statistical tournament in #6806 consumes metric-specific pair reports and the underlying evaluator-owned per-run metric records:

- Only `COMPARABLE` pairs may enter the corresponding paired estimand.
- `NON_COMPARABLE`, `INVALID`, and `UNSUPPORTED` remain visible in the attempt ledger with their reason and are never silently dropped or converted to zero-valued successes.
- A `COMPARABLE` pair does not prove independence, sample size, power, uncertainty calibration, superiority, non-inferiority, equivalence, or Pareto dominance.
- #6806 owns sampling-unit/cluster independence, preregistered estimands and margins, alpha/error allocation, simultaneous or time-uniform confidence sequences, repeated-look control, stopping rules, and frontier certification.
- #6754 continues to own sealed confirmatory cohort custody, candidate isolation, complete attempt accounting, and trust boundaries.

Do not use a count of comparable run pairs as an effective sample size without the source-specific cluster and dependence contract. Shared seeds or adjacent episodes do not automatically create independent units.

## Causal-delta classes

Each changed quantity is classified as one of:

1. declared intervention;
2. intervention descendant recomputed under the relevant versioned reducer or actor policy;
3. qualified shared exogenous cause;
4. branch-local exogenous cause;
5. numerical or scheduling variation within a declared tolerance;
6. unknown or unclassified.

Temporal order, correlation, a shared scalar seed, or matching screenshots do not prove a causal parent. If actor inputs change, stale actor outputs must not be replayed. Common random numbers are justified by the declared causal coupling contract; their variance effect is a separate empirical question.

## Claim scope

Claims are attached to a metric, source run(s), evaluator identity, evidence references, exclusions and one explicit scope:

- software CI;
- same-process;
- same-build cross-process;
- same-platform;
- cross-platform;
- matched physical reference;
- real-world deployment.

No automated escalation is permitted. A software test cannot prove a GPU capture; a same-build replay cannot prove cross-platform identity; simulator truth cannot by itself prove real-world validity.

## Conformance suite to implement

Positive and negative cases should cover:

1. irrelevant UI/camera-only change;
2. source/build/engine mismatch;
3. initial-state/checkpoint mismatch;
4. changed actor input with stale actor response;
5. sequential PRNG shift after an extra policy-local draw;
6. shared exogenous draw without coupling evidence;
7. missing, truncated, wrong-byte or wrong-scope receipt;
8. evaluator truth/future data in candidate-visible artifacts;
9. failed/incomplete branch omitted from denominator;
10. unsupported escalation to cross-platform or physical claims;
11. unknown/out-of-domain fidelity marked as qualified;
12. metric-specific comparison where task outcome is comparable but pixels are not.

The conformance suite must report the first failed invariant and preserve UNKNOWN/UNSUPPORTED. It must not force incomplete evidence into a binary pass/fail.

## Proposed acceptance targets

These are prospective targets, not achieved results:

- 100% rejection of the enumerated invalid/mismatched negative controls;
- 100% acceptance of positive fixtures under the declared v0.1 semantics;
- 100% branch and attempt denominator accounting;
- zero silent coercion of unknown or unsupported evidence into qualified;
- exact same-input comparator output across fresh-process reruns;
- every Observatory claim linked to a source artifact and claim-scope record;
- investigate p95 manifest verification below 10 ms for 1,000 references on a named reference machine; retain this target only after profiling.

Do not create a weighted composite score. Integrity, physical error, calibration, decision utility, latency, energy and coverage remain separate axes.

## Research references

- [WBench (May 25, 2026)](https://arxiv.org/abs/2605.25874) — multi-turn interactive video evaluation.
- [WMEval (October 24, 2026)](https://arxiv.org/abs/2610.33894) — simulator-grounded physical-causal evaluation.
- [World Model Benchmarks survey (September 2026)](https://www.preprints.org/manuscript/202609.0665) — gaps in intervention, closed-loop and functional-utility protocols.
- [Box2D 3.2 recording and replay](https://box2d.org/documentation/recording.html) — native recording/snapshot comparator and its build/host-wiring caveats.
- [Rapier determinism guide](https://rapier.rs/docs/user_guides/rust/determinism/) — local versus cross-platform guarantees.

## Claim ceiling

Passing schema checks establishes structural validity only. A future comparator can establish artifact consistency and metric-specific comparability under declared contracts. Neither proves that the model is physically correct, the intervention is causally identified in the real world, one engine is universally superior, or a candidate is safe for deployment.
