# Manufacturing Policy v0.2 Dispatch Baselines

**Package:** `mfg-policy-v02-dispatch-baselines/0.1.0`  
**Benchmark:** `MFG-POLICY-V02-CHALLENGE-001`  
**Related:** [challenge corpus PR #7279](https://github.com/Luminous-Dynamics/symtropy/pull/7279), [prefix gateway PR #7286](https://github.com/Luminous-Dynamics/symtropy/pull/7286), [action admission PR #7331](https://github.com/Luminous-Dynamics/symtropy/pull/7331), [hardness issue #7189](https://github.com/Luminous-Dynamics/symtropy/issues/7189), [competitive benchmark plan](../../../docs/research/MFG_POLICY_V02_COMPETITIVE_BENCHMARK_PLAN.md)

## Purpose

This package provides eight deterministic dispatch-ranking baselines over the same decision-frame and replay-derived snapshot contract used by the admission verifier. It emits ranked, frame-bound action proposals. It does **not** authorize them: the independent action-admission verifier must validate the selected proposal, and the execution-ledger replayer must verify the resulting transitions.

The ranker is deliberately separate from the optimizer and from the authority layer. It is suitable for generating a matched dispatch-rule portfolio and for measuring where rule-based policies differ. It is not yet a complete episode simulator or a measured tournament.

## Policies

| CLI policy | Rule | Primary ordering |
|---|---|---|
| `spt` | Shortest processing time | Processing ticks ascending |
| `edd` | Earliest due date | Due epoch ascending |
| `least-slack` | Least slack | Due epoch − current epoch − remaining job work |
| `most-work-remaining` | Most work remaining | Remaining job work descending |
| `critical-ratio` | Critical ratio | (Due epoch − current epoch) / remaining job work ascending |
| `scarcity-first` | Scarcity/deadline heuristic | Fewer currently viable qualified routes first |
| `setup-aware` | Setup-aware dispatch | Processing + sequence-dependent setup ticks |
| `value-density` | Value per remaining work | Job value / remaining work descending |

The implementation uses deterministic integer scores and identity-based tie breaking. The score definitions are intentionally explicit so a later tournament can preregister them. There is no parameter fitting on the held-out split in this package.

## Invocation

```text
mfg-policy-v02-dispatch-baselines <policy> <decision-frame.json> [operational-state-snapshot.json]
```

Decision epoch zero derives initial work state from the static case. Later epochs require a replay-derived snapshot. The snapshot schema, decision-frame digest, visible-history digest, event cut, snapshot digest, operation identities, and resource occupancy are checked before candidates are ranked.

Output contains a deterministic candidate list and a proposal for each candidate. Each proposal includes the SHA-256 digest of the exact serialized decision frame. The digest binds the proposal to its input; it is not a signature or source-authentication proof.

## Important semantics

- Only operations in `WAITING` or `IN_PROCESS` can become candidates.
- `WAITING` work requires all predecessors to be `COMPLETED`.
- `IN_PROCESS` work can only produce `CONTINUE` on its already committed resource.
- New `START` candidates require an available, unoccupied, positive-capacity, capable and eligible resource.
- Qualification must be `ADMISSIBLE` at the visible evidence cutoff. `UNKNOWN` and `BLOCKED` routes are not ranked.
- Required inspection candidates need the declared applicable method and remaining inspection capacity.
- Missing setup transitions, future observations, stale snapshots and invalid evidence histories fail closed.
- Candidate ranking is a heuristic recommendation. It does not evaluate whole-schedule feasibility, guarantee a feasible action batch, reserve capacity, or replace the downstream verifier.

## Current limits

- Discrete four-epoch horizon and single-lane resource model only.
- No interval-overlap scheduling, multi-lane resources, crew/transport constraints, rework, lot splitting or asynchronous execution reconciliation.
- No full event-driven episode simulator, common-random-number tournament harness, hyper-heuristic, RL trigger, CP-SAT selective-repair implementation, or exact dynamic-programming oracle yet.
- The current synthetic benchmark generator publishes its root seed; its held-out families are structural regime holdouts, not a secret blind test set.

## Qualification

The focused workflow runs Rust formatting, nine unit tests, schema checks through the CLI tests, and strict Clippy. Its integration smoke generates the 120-case corpus and scenario sidecar, projects the real CROSSED-BOTTLENECKS-01 epoch-0 decision frame through the prefix gateway, runs all eight policy rankers, and passes each top-ranked proposal through the independent action-admission CLI. This confirms that the emitted proposals are bound to the exact frame and are individually admissible on the smoke fixture; it is not a schedule-level performance test.

Passing these tests is component qualification only. No throughput, makespan, stability, value-of-information, optimality, held-out advantage, industrial performance, or SOTA claim is made.
