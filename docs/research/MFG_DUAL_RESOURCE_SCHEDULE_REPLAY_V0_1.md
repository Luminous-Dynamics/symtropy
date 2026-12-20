# Tiny Dual-Resource Schedule Replay v0.1

**Owner:** Symtropy issue [#8324](https://github.com/Luminous-Dynamics/symtropy/issues/8324)  
**Parent:** #8322 / #7189  
**Evidence class:** synthetic, deterministic offline replay  
**Claim ceiling:** one hand-authored tiny schedule certificate and adversarial mutations; no production scheduling or physical claim.

## Purpose

The corpus generator in #8323 is a model/generator layer, not a schedule simulator. This package provides an independent verifier for a tiny schedule certificate. It checks the core semantics that a later optimizer must satisfy: machine-only, worker-only and joint machine/worker operations; simultaneous occupation; resource non-overlap; precedence; machine setup; worker setup/cleaning; and bounded process windows.

The verifier does not share scheduling or feasibility helpers with a future optimizer. It recomputes the candidate's resource reservations and summary metrics from the declared case and certificate.

## Frozen tiny case

Three operations across **two machines and two workers**:
- JOB-A-OP-0 uses MACHINE-0 only and begins in `IN_PROCESS` state with two ticks of residual work. A declared carry-in reservation fixes MACHINE-0 over [0,2); this assignment cannot be moved, rescheduled or replaced by a different mode.
- JOB-A-OP-1 follows JOB-A-OP-0 and requires MACHINE-0 or MACHINE-1 together with WORKER-0. The two machine alternatives make a nontrivial resource choice available to the tiny oracle.
- JOB-B-OP-0 uses WORKER-1 only.

The candidate certificate selects MACHINE-0 for JOB-A-OP-1. The transition into that operation requires one machine setup tick, one worker pool setup tick and one worker cleaning tick. Its process window permits a maximum three-tick gap after JOB-A-OP-0. The frozen candidate places the carry-in at [0,2), setup/cleaning at [3,5), and the joint operation at [5,7).

Expected candidate replay: three operations, makespan 7, machine setup 1 tick, worker setup 1 tick, cleaning 1 tick, and zero hard violations.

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

This first package is intentionally narrower than #8322: it does not yet verify all 120 generated cases, arbitrary machine/worker sequences, whole-epoch capacity utilization or qualification expiry/decision-cut events. It does verify two machines, two workers, one explicit in-process carry-in reservation, and a tiny exhaustive mode/start oracle.

## Tiny exhaustive oracle result

The executable enumerates every mode/start-time combination for the two non-carry-in operations in the bounded three-operation case. JOB-A-OP-0 is fixed by the initial MACHINE-0 reservation at [0,2); JOB-A-OP-1 has two machine modes, and JOB-B-OP-0 has one worker-only mode. With a 16-tick horizon and operation durations of two and one ticks, this produces **480 candidate mode/start assignments** after fixing the in-process predecessor. For each candidate, the oracle derives setup/cleaning intervals from the case transition matrices, permits those transitions to be staged without violating resource availability, then submits the full certificate to the independent replay verifier.

Frozen result (focused workflow #44; exact PR head `1f7fcc64afdeea78487be3065a0d7bab6555e3a7`):
- Rust tests: **12 passed, 0 failed**; strict formatting and Clippy passed.
- Full repository CI #25444 passed Ubuntu, Windows and macOS.
- Candidate certificate makespan: **7 ticks**.
- Best feasible schedule makespan found by exhaustive search: **4 ticks**.
- Candidate makespan regret: **3 ticks**.
- Candidate combinations enumerated: **480**.

This is a tiny exactness/correctness envelope and an example of a nonoptimal candidate. It is not evidence of superiority over a production scheduler, large-instance optimization, or real manufacturing performance. The exhaustive oracle is not used as its own verifier: it derives candidate intervals, then each candidate is checked by the independent replay path.

## Negative controls

The test suite mutates the candidate certificate to test duplicate/missing operations, resource overlap, precedence, process aging window, omitted machine setup and omitted worker cleaning. The report always sets physical schedule verification, product release and machine-command flags false.

## Next increments

1. Add explicit worker qualification evidence and cutoff-bound eligibility via #8326/#8327.
2. Extend carry-in reservation replay beyond the single fixed in-process machine operation.
3. Generalize schedule replay to multiple jobs/machines/workers and all generated cases from #8323.
4. Extend the tiny oracle objective beyond makespan to the declared tardiness/setup/cleaning vector while keeping independently frozen answers.
5. Compose schedule outcome with #7223 accepted-output metrics and #7191 source-visible decision histories.

