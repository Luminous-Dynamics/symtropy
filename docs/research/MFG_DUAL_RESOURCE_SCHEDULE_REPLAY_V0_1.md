# Tiny Dual-Resource Schedule Replay v0.1

**Owner:** Symtropy issue [#8324](https://github.com/Luminous-Dynamics/symtropy/issues/8324)  
**Parent:** #8322 / #7189  
**Evidence class:** synthetic, deterministic offline replay  
**Claim ceiling:** one hand-authored tiny schedule certificate and adversarial mutations; no production scheduling or physical claim.

## Purpose

The corpus generator in #8323 is a model/generator layer, not a schedule simulator. This package provides an independent verifier for a tiny schedule certificate. It checks the core semantics that a later optimizer must satisfy: machine-only, worker-only and joint machine/worker operations; simultaneous occupation; resource non-overlap; precedence; machine setup; worker setup/cleaning; and bounded process windows.

The verifier does not share scheduling or feasibility helpers with a future optimizer. It recomputes the candidate's resource reservations and summary metrics from the declared case and certificate.

## Frozen tiny case

Three operations across one machine and two workers:
- JOB-A-OP-0 uses MACHINE-0 only.
- JOB-A-OP-1 uses MACHINE-0 and WORKER-0 concurrently, after JOB-A-OP-0.
- JOB-B-OP-0 uses WORKER-1 only.

The transition into JOB-A-OP-1 requires one machine setup tick, one worker pool setup tick and one worker cleaning tick. Its process window permits a maximum three-tick gap after JOB-A-OP-0. The frozen certificate places the predecessor at [0,2), setup/cleaning at [3,5), and the joint operation at [5,7).

Expected replay: three operations, makespan 7, machine setup 1 tick, worker setup 1 tick, cleaning 1 tick, and zero hard violations.

## Replay invariants

- Every declared operation appears exactly once.
- The selected mode matches the operation type and resource capability/skill requirements.
- Joint operations reserve a machine and worker over the same half-open interval.
- Every machine and worker reservation, including setup and cleaning, is non-overlapping and falls inside availability.
- Precedence and process minimum/maximum lag constraints are independently replayed.
- Machine setup is required exactly when the sequence's setup-family state changes.
- Worker setup and cleaning are required exactly when the worker changes pool.
- No transition may be omitted, duplicated, unrelated or silently free.
- Input serialization order cannot change the report.

This first package is intentionally narrower than #8322: it does not yet verify all 120 generated cases, arbitrary machine/worker sequences, carry-in WIP, whole-epoch capacity utilization, skill expiry events, or the tiny exact optimizer. Those are subsequent gates.

## Negative controls

The test suite mutates the candidate certificate to test duplicate/missing operations, resource overlap, precedence, process aging window, omitted machine setup and omitted worker cleaning. The report always sets physical schedule verification, product release and machine-command flags false.

## Next increments

1. Add explicit worker qualification evidence and cutoff-bound eligibility.
2. Add carry-in reservations and in-process operations.
3. Generalize schedule replay to multiple jobs/machines/workers and all generated cases.
4. Implement a separate exhaustive tiny exact enumerator; compare every candidate result with independent known answers.
5. Compose schedule outcome with #7223 accepted-output metrics and #7191 source-visible decision histories.

