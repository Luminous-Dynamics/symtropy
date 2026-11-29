# Magnetic inspection freshness evaluator v0.2

**Parent:** #8009 — inspection freshness across irreversible disassembly and salvage outcomes  
**Related:** #7951, #7980, #7992, #7791, #7940  
**Status:** synthetic event-semantics reference; draft  
**Implementation:** standalone Rust 2024 crate; pinned Rust 1.96.0 CI

## Research question

Can an evaluator determine whether each irreversible operation was authorized by a component-specific inspection of the component's current state—and whether final salvage claims are supported by inspections performed after the last state-changing action?

## Paradigm shift

An inspection is a **time- and state-scoped assertion**, not a timeless permission.

The evaluator tracks a monotonically increasing state epoch for each registered component. A completed inspection records the current epoch for every component it covers. Any subsequent operation attempt or intervention marked `may_change` or `unknown` advances the affected component's epoch and invalidates older inspection assertions for those components.

An irreversible action must bind one exact current inspection receipt per affected component. A final component outcome must bind a current inspection after the component's latest state-changing event. A later state change invalidates an earlier outcome snapshot.

Failed and censored attempts are events, not missing records. A failed irreversible attempt may alter the component and therefore requires reinspection before a retry. A retry can qualify only when the new inspection occurs after the previous attempt and before the retry. The same rule applies to sequential irreversible operations.

## Scope and ownership

- #7980 owns the operation dependency graph and v0.1 execution/receipt evaluator.
- This crate owns only causal inspection freshness, per-component state epochs, attempt-level retries and post-action inspection binding.
- #7992 owns physical measurement methods, calibration, uncertainty, repeatability and inter-laboratory protocol.
- #7791 owns recovery passport, route eligibility, mass closure and recovered-product quality.
- #7940/#7952 own service-normalized lifecycle impact.
- #7981 owns condition-adaptive inspection/action policy selection.
- Generic identity, issuer authentication, signature verification and long-term custody remain upstream Mycelix responsibilities.

This crate checks digest syntax and exact receipt joins; it does not authenticate receipt issuers or recompute their source data.

## Event and state contract

1. One immutable trace binds plan, specimen, configuration scope (through the plan digest), clock domain and registered component universe.
2. Events have unique IDs and strictly increasing sequence numbers in one declared clock domain.
3. Inspection events bind inspection receipt, method, observation receipt, explicit disposition and exact component coverage. Only `completed` inspections become current assertions; failed, censored or insufficient-coverage inspections clear the current assertion for covered components until a later completed reinspection.
4. Operation attempts bind unique attempt IDs, contiguous per-operation indices, observed disposition and per-component state effects.
5. `no_change` is admissible only with an explicit effect-evidence receipt; otherwise the evaluator conservatively invalidates the previous inspection and records an unresolved blocker.
6. `may_change` and `unknown` advance the component state epoch. This applies to failed/censored attempts and recorded manual interventions too.
7. Only a completed inspection may authorize an action. Failed, censored or insufficient-coverage inspection clears the current assertion for its covered components; a later completed inspection can restore it.
8. Every irreversible attempt needs the exact latest completed inspection for each affected component. A gate cannot be borrowed from an earlier assembly state.
9. Direct reuse, remanufacture and recycler transfer remain distinct downstream outcomes; each requires its own destination receipt. Recycler intake is not elemental recovery yield.
10. Every registered component requires exactly one outcome. An accepted reuse/remanufacture claim with function-affecting or destructive damage fails; unknown condition remains indeterminate.
11. If any later event changes a component after its recorded outcome, that outcome is invalidated.

## Benchmark ladder

- F0 — schema, event identity, sequence and known-answer oracle.
- F1 — exhaustive finite traces over small component/event universes; compare against an independently implemented state-machine oracle.
- F2 — mutation testing: stale receipt substitution, missing causal event, sequence shifts, scope swaps, omitted failure, intervention insertion, duplicate receipt and post-outcome mutation.
- F3 — replay of instrumented synthetic and independently captured manual disassembly traces.
- F4 — matched physical trials with pre-action and post-action inspection, admitted methods and uncertainty.
- F5 — independent operator/laboratory replication and composition with #7791/#7940.

## Initial software targets

- 100% agreement with independent known-answer and finite-state cases.
- Zero stale inspection accepted after any recorded state-changing or unknown-effect event.
- Zero irreversible attempts accepted without an exact component-complete current inspection.
- Zero accepted reuse/remanufacture based only on pre-action inspection after a state-changing event.
- 100% retention of failed, censored and intervention events in replay.
- Widening uncertainty, reducing inspection coverage or removing a causal event must never improve disposition.

These are software semantic targets, not physical safety or inspection performance guarantees.

## Claim boundary

The fixture is synthetic. A passing evaluator proves only conformance to the implemented event semantics. It does not qualify a physical inspection method, instrument, motor, disassembly procedure, worker safety, recovered magnet, recycler, downstream yield, LCA, certification or production process.
