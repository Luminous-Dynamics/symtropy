# Batch Physical-Resource Admission — Research Contract v0.1

**Status:** effects-disabled Rust reference gate; synthetic fixtures only.  
**Related:** Symtropy #1639, batch selector/independent verifier PR #1662, schedule-aware capacity PR #1628, period quota PR #1646.

## Purpose

Compose three already separate checks without creating another optimizer:

1. Verify a `SharedCapacityBatchReport` against the exact network, candidate route pools, objective and search limits using `verify_shared_capacity_batch_report`.
2. Require one explicit binding for every selected `(demand_id, graph_edge_id)` leg. The binding names a physical-resource kind/ID, exact source evidence ID, quantity/unit and operation window.
3. Pass all assignments through `validate_scheduled_capacity_plan`, which owns operation-window freshness, half-open overlap accounting, physical-resource alias aggregation and concurrent capacity.
4. Optionally pass exact period-quota uses through `validate_period_capacity_plan`, which owns period-total accounting.

Two graph-edge IDs can map to the same physical `(resource_kind, resource_id)`. The schedule validator therefore accounts for aliases together instead of assuming graph-edge IDs are physical resources.

## Important model rules

- The mapping from graph edge to physical resource is explicit input. This module does not infer aliases from names, topology or matching strings.
- Every selected route leg needs exactly one binding. Missing, duplicate and extra bindings fail closed.
- The schedule assignment quantity and unit must exactly equal the demand quantity and unit. No implicit unit conversion is performed.
- Scope identifiers remain opaque. Resource identity is the explicit resource kind and ID.
- A period quota is optional per leg. When present, its exact ID must be supplied, its physical resource and unit must match the schedule assignment, and its half-open period must contain the full operation interval.
- Operations crossing a period boundary are not automatically split. A caller must supply separately reviewed usage slices in a future version.
- Period total and concurrent occupancy are different capacities. A plan must pass both validators when both kinds of evidence are supplied.
- The gate validates the selected plan *after* batch selection. A resource rejection does not trigger alternative-route search; the selected plan is rejected. A future resource-aware optimizer must integrate these capacity predicates into its own search rather than treating this post-selection gate as re-optimization.

## Claim ceiling

A successful report means:

- the batch report is internally consistent and feasible for its supplied static graph and candidate pools;
- every selected graph-edge leg has an explicit physical-resource binding;
- scheduled use fits the supplied physical-resource evidence over the declared operation windows;
- any supplied period total fits its exact declared period quota;
- outputs are deterministic for the same admitted inputs.

It does **not** establish:

- producer identity/authority or truth of the source capacity claims;
- correctness of the graph-edge-to-physical-resource crosswalk;
- candidate-pool exhaustiveness or global physical-network optimality;
- capacity not represented by supplied evidence;
- a resource reservation, booking, compare-and-consume, dispatch authorization, vehicle movement or delivery.

This is a pure planning/admission check, not an operational service or reservation ledger.

## Synthetic adversarial tests

The authored test suite covers:

- two distinct graph edges aliasing one physical resource and overcommitting overlapping windows;
- adjacent half-open windows reusing the same capacity;
- period-total overcommit across aliased graph edges even when concurrent scheduling is feasible;
- missing, duplicate and unreferenced selected-edge bindings;
- exact demand quantity/unit enforcement with no implicit conversion;
- a period quota naming a different physical resource or not referenced by any selected leg;
- an operation interval crossing the quota-period boundary;
- deterministic receipts when binding, evidence and quota input order changes.

The exact-head workflow checks Rust formatting, all transport crate tests, Clippy with warnings denied and a targeted build. No test result is considered passed until the workflow reports success for the exact PR head.
