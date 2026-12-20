# Resource-aware batch route search — reference v0.1

**Research cut:** 2026-12-20  
**Placement:** Symtropy transport optimization; intended as a child of the physical-resource admission stack.  
**Status:** independent Python reference and synthetic adversarial corpus. No production Rust optimizer change, live infrastructure evidence, reservation or dispatch is claimed.

## 1. Gap in the current stack

The current Symtropy transport stack deliberately has separate components:

1. \`batch_allocation.rs\` performs bounded exact assignment over caller-supplied routes while enforcing static capacity by graph-edge ID.
2. \`capacity_window.rs\` checks time-window occupancy by physical resource identity, including aliases where several graph edges map to one actual asset.
3. \`period_quota.rs\` checks period-total usage separately from concurrent occupancy.
4. PR #8118 (\`batch_resource_admission.rs\`) verifies the selected static batch and applies physical-resource/time-window checks after selection.

This is safe as a final admission check, but has a plan-quality limitation: when the cheapest static batch is rejected, it does not search the unselected candidate alternatives. It can reject a plan even when a slightly more expensive, physically feasible batch exists.

## 2. Reference algorithm

For every candidate graph leg the search requires an explicit binding to:

- \`(resource_kind, physical_resource_id)\` — never inferred from the graph-edge string;
- exact capacity-evidence ID and revision;
- quantity and unit matching the demand;
- a half-open operation interval \`[start, end)\`;
- an explicit clock/time-profile identity.

A single frozen evidence snapshot is required for each physical resource during one search. Evidence must be current, fresh at evaluation and planned start, have a validity interval covering the full operation window, and match the resource, unit and time profile.

The search is deterministic and bounded:

1. Validate every candidate and require exactly one physical binding per distinct \`(demand_id, graph_edge_id)\` leg.
2. Order demands and route candidates deterministically.
3. Explore candidates while maintaining selected use keyed by physical resource identity.
4. Apply end events before start events at equal times; overlapping quantities cannot exceed the evidence-backed limit.
5. Prune a branch immediately when selected uses overcommit a physical resource.
6. Use an admissible lower bound: current objective plus the cheapest remaining candidate for every demand. Prune only when strictly worse than the best complete feasible solution, preserving lexicographic tie resolution.
7. Stop with an explicit search-budget error. Never return a partial assignment.

The model is exact only over the caller-supplied candidate pools. Candidate-generation completeness is not inferred.

## 3. Synthetic counterexample

Two demands each need four tonnes during the same operation window.

| Option | Per-unit cost | Graph representation | Physical binding |
|---|---:|---|---|
| Direct for demand 1 | 1 | \`d1-direct\` | \`section-7\`, capacity 5 t |
| Direct for demand 2 | 1 | \`d2-direct\` | \`section-7\`, capacity 5 t |
| Detour for demand 1 | 5 | two graph legs | demand-1-specific assets |
| Detour for demand 2 | 5 | two graph legs | demand-2-specific assets |

The static graph-edge allocator sees \`d1-direct\` and \`d2-direct\` as different edges and chooses both at total cost 8. Each graph edge individually has sufficient static capacity. The physical crosswalk reveals that both are the same rail section: 4 + 4 = 8 t during the same window, above its 5 t limit. The post-selection gate rejects the plan but does not try alternatives.

The resource-aware search chooses one direct route and one detour at total cost 24 (per-unit costs multiplied by four tonnes). It maintains zero physical-resource overcommitment. The two symmetric choices have the same objective; deterministic demand/candidate ordering selects the same signature on every replay.

This example is synthetic, not a measured freight corridor, tariff, capacity or route.

## 4. Independent oracle and local qualification

\`brute_force_oracle\` is a simple Cartesian-product enumerator for tiny cases. It does not call the search, branch-and-bound, or the search event-sweep function. It checks each complete combination by examining event start points and summing uses where \`start <= t < end\`.

The test corpus includes post-selection rejection/recovery, oracle agreement, physical aliases, overlap/adjacency, freshness and validity, units, evidence conflicts, budget exhaustion, determinism and integer overflow. It includes 80 seeded random small instances compared with the independent oracle.

Local result: **27/27 tests pass**, including the 80 randomized differential scenarios. This qualifies only the Python reference and synthetic fixtures.

## 5. Benchmark plan

Compare three arms using identical frozen candidate pools, graph-edge capacities, resource crosswalk, evidence, time profile and objective:

- **A — static optimizer:** existing bounded batch allocator, selecting the cheapest static-edge-feasible batch.
- **B — post-selection admission:** A followed by the existing physical-resource admission gate (#8118); measure how often the static optimum is rejected and cannot recover.
- **C — resource-aware search:** candidate alternatives are explored while physical-resource constraints are maintained during search.

Metrics and proposed gates:

| Metric | Proposed gate |
|---|---|
| False-feasible plans | Zero across mandatory negative controls |
| Feasible recovery | 100% on frozen fixtures where B rejects but C has a feasible supplied alternative |
| Objective regret vs independent oracle | Exactly zero for tiny exhaustive fixtures within budget |
| Candidate-pool honesty | Zero unsupported claims of global route completeness |
| Determinism | Zero selected-signature changes under input-order permutations |
| Search budget | Zero partial plans returned on budget exhaustion |
| Scale | Report p50/p95, search steps, capacity prunes and peak memory on pinned hardware |

Scale over 1–8 demands × 2–5 routes, shared bottlenecks, aliases, overlapping/adjacent windows, stale/conflicting evidence, heterogeneous units, omitted alternatives and infeasible cases.

Local synthetic screening on Python 3.13.5 / Linux x86_64 (7 repetitions per size) covered 3–8 demands with four routes each. For eight demands, 65,536 Cartesian combinations were possible; branch-and-bound used 10,838 search steps, 1,525 capacity prunes and 4,934 objective-bound prunes, with 80.647 ms median and 83.713 ms nearest-rank p95. These are screening measurements, not a production SLO or SOTA comparison.

## 6. Industry / SOTA position

This is not a new network-flow theorem or a claim to outperform industrial solvers such as Gurobi, CPLEX, SCIP or OR-Tools. Those systems support broader optimization problem classes and sophisticated LP/MIP/CP methods. The v0.1 target is narrower: a deterministic, bounded route-candidate selector for an explicit multimodal model.

The meaningful comparison is static candidate selection, selected-plan physical admission (#8118), integrated resource-aware search, and a tiny independent exhaustive oracle. A later comparison may add a general-purpose MIP/CP-SAT baseline when the formulations are equivalent. Publish matched instances, candidate coverage, optimality gaps, solver versions, time limits, hardware, p50/p95/p99, feasibility and objective before making comparative claims.

## 7. Limits and next work

This reference does not generate a complete global route set, authenticate evidence, reserve/consume capacity, coordinate operators, dispatch equipment, prove live availability, model stochastic uncertainty/recourse, or replace route construction and operator authority. Period-total quotas and flow-rate conversion remain separate from concurrent-use capacity.

Next production step is a Rust implementation in Symtropy's transport optimization crate that reuses its existing route validator, evidence validator and temporal capacity semantics, with a separate independent Rust oracle. A later v0.2 can evaluate scenario-robust capacities (e.g. lower-bound capacity under declared outage/weather scenarios) without converting uncertain assumptions into facts.

## 8. Repository relation

This PR is stacked on [Symtropy PR #8118](https://github.com/Luminous-Dynamics/symtropy/pull/8118), rather than duplicating its bindings or validators. Existing static batch allocation, physical admission and period quota components remain owners of their respective semantics.
