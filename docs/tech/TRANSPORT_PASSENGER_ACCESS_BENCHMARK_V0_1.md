# Passenger Access and Pickup-Stop Benchmark — Research Contract v0.1

**Status:** effects-disabled, synthetic Rust reference benchmark.  
**Related:** [TRANSPORT-ACCESS-001 #8120](https://github.com/Luminous-Dynamics/symtropy/issues/8120), [TRANSPORT-OPT-001 #1601](https://github.com/Luminous-Dynamics/symtropy/issues/1601), [MOBILITY-OPTIONS-001 #1842](https://github.com/Luminous-Dynamics/symtropy/issues/1842).

## 1. Research question

How should a region select fixed or virtual pickup/stop locations so that aggregate passenger cohorts can access an eligible pickup through the actual pedestrian network, with explicit coverage, walking burden, area-level equity and site cost?

This is deliberately upstream of vehicle routing and dispatch. It is a benchmark for pedestrian access and small exact stop-location/assignment problems, not a complete DRT scheduler.

## 2. Why this is a distinct capability

Recent research increasingly treats demand-responsive transit (DRT) as a service-design and network problem rather than only a vehicle-routing problem:

- Wu, Teng and Chen (2026), *Optimizing demand-responsive feeder transit stop locations for transportation hubs: A multi-objective approach*, *Journal of Transport Geography* 136, 104761, combines coverage, investment cost and equity for feeder-stop siting. [DOI 10.1016/j.jtrangeo.2026.104761](https://doi.org/10.1016/j.jtrangeo.2026.104761).
- Zhang et al. (2025), *Optimal design of fixed-route and demand-responsive transit with a dynamic stop strategy*, *Transportation Research Part A* 199, 104581, jointly treats passenger walking, fixed route and DRT with dynamic stops. Any reported percentage savings in that case study are not a transferable expectation for a different region. [DOI 10.1016/j.tra.2025.104581](https://doi.org/10.1016/j.tra.2025.104581).
- A 2026 systematic review of 96 DRT studies finds multi-objective service-quality measures increasingly common, while operational-scale studies use rolling horizons, metaheuristics and agent-based simulation more often than exact MILP alone; demand calibration and predictable pickup service remain challenges. [Review DOI 10.1186/s12544-026-00858-6](https://doi.org/10.1186/s12544-026-00858-6).
- Al-Nabulsi et al. (2026), *Equity-based spatial clustering of unmet DRT demand for fixed-route transit optimization in underserved areas*, demonstrates a spatial unmet-demand and vulnerability-prioritization workflow in a specific US case. It is a method reference, not evidence about South African service outcomes. [DOI 10.3389/ffutr.2026.1766069](https://doi.org/10.3389/ffutr.2026.1766069).
- A 2026 synthetic-population/stop-access study argues for route-based stop catchments rather than circular buffers and represents distinct walking-speed profiles. [DOI 10.1016/j.trpro.2026.02.041](https://doi.org/10.1016/j.trpro.2026.02.041).

These works motivate the benchmark taxonomy. They do not establish that this implementation beats a published solver or improves a real service.

## 3. v0.1 model boundary

### Inputs

- Directed pedestrian graph: node IDs and edge IDs, positive walk time/distance, and an explicit access evidence class for each directed edge.
- Aggregate passenger cohort: stable demand ID, declared service area, origin node, trip quantity, access requirement and maximum walking-time threshold.
- Candidate pickup/stop: stable stop ID, pedestrian node, explicit boarding-access evidence class and fixed site cost in the scenario's declared currency.
- Exact search limits: maximum selected stops and maximum evaluated subsets.

The module uses route-based pedestrian shortest paths. It never substitutes straight-line distance or circular catchments for a connected path. Directed edges make one-way links, stairs, crossings and barriers expressible without silently assuming that reverse travel is equivalent.

### Access requirements

The initial profile distinguishes `GeneralWalking` and `StepFree`. General walking may use verified general or step-free paths; step-free demand may use only edges and boarding interfaces explicitly marked `VerifiedStepFree`. `KnownInaccessible` and `Unknown` do not qualify a path.

The v0.1 labels are caller-declared evidence classes, not an accessibility certification. They do not yet encode slope, crossfall, curb cuts, tactile paving, lift availability, crossing controls, weather exposure, opening hours or user-specific mobility-device geometry. These require richer source-backed profiles and independent review before real-world accessibility claims.

### Decision and objective

The reference enumerates every subset of caller-supplied pickup candidates up to the declared stop-count and subset budget. For each subset, each cohort is assigned to its shortest eligible accessible selected stop within its declared walk threshold; ties are resolved by stable stop ID.

It retains a Pareto set over:

- served and unserved aggregate demand;
- passenger-walk-seconds (quantity multiplied by path walk time);
- maximum cohort walking time;
- total candidate-site fixed cost;
- number of selected stops;
- the same service/walking measures disaggregated by declared service area and access requirement.

A service-area outcome may not be hidden by a favourable region-wide total. No single weighted winner is produced.

### Determinism and complexity

- Nodes, edges, demands, stops, assignments and area outputs are canonicalized.
- Dijkstra path ties use walk time then lexicographic edge IDs.
- Stop assignments use walking time then stable stop ID.
- The exact subset enumerator returns an error, not a partial optimum, on budget exhaustion.
- v0.1 limits the exact evaluation budget to 4,096 subsets; the Pareto filter is pairwise over these small-instance plans. This is a reference benchmark, not a large-city optimizer.

## 4. What is not modeled yet

- No stop/platform/vehicle passenger capacity or boarding throughput.
- No timetable, pickup-window, transfer coordination, fleet, vehicle routing or live request stream.
- No demand response to fares, waiting time, reliability, service span or transfer burden.
- No calibrated demand model, forecast or claimed behavioral generalization.
- No proof that source graphs, stop candidates or access labels are complete, current, authoritative or physically correct.
- No source signature verification or rights/retention pipeline in this reference module.
- No reservation, booking, vehicle dispatch, safety assessment or physical operation.

In particular, served demand in this benchmark means **walking-access-feasible aggregate demand under the declared candidate and access evidence**, not guaranteed pickup or completed passenger trips.

## 5. Synthetic benchmark acceptance

The current fixture/test suite checks:

1. Known-answer stop subsets with separate north/south area outcomes.
2. Step-free demand refusing a general-only path or unknown pickup interface.
3. Unknown access edges not becoming zero-cost or accessible.
4. Distinct unserved reasons for threshold failure and an unselected eligible stop.
5. Deterministic output under node, edge, demand and stop input-order permutation.
6. Search-budget exhaustion returning no partial plan.
7. Checked arithmetic for passenger-walk-seconds.
8. Duplicate pickup identity rejection.
9. Route-based shortest access against an independently hand-enumerated pair of paths.
10. A hard upper bound on exact subset enumeration.

Target gates: zero invalid/unknown access paths admitted; zero silently dropped demand; 100% explicit served/unserved classification; 100% deterministic replay on frozen fixtures; exact agreement with an independent exhaustive oracle on supported tiny stop-location instances. These are acceptance criteria, not measured real-world results.

## 6. Next benchmark tiers

### Tier A — independent exact oracle

Generate small directed pedestrian graphs, accessibility classes, cohorts and candidate sites. Compare Dijkstra + exact stop enumeration against an independently written all-simple-path/complete-subset reference. Include disconnected graphs, directed crossings, parallel edges, equal-time paths, unknown accessibility, zero/overflow values, duplicate identities and infeasible step-free requirements.

### Tier B — stronger accessibility and service contracts

Add source-profiled attributes for slope, stairs, curb cuts, crossing delay, tactile/visual guidance, lift/elevator outages, opening intervals, crossing safety evidence and mobility-device envelope. Keep unknown attributes explicit. Extend the same graph with transit stops/timetables, boarding/alighting, capacity, pickup windows and transfer walks only after the pedestrian layer is independently qualified.

### Tier C — DRT and fixed-route co-design

Compare fixed-stop-only, virtual-stop-only and hybrid feeder designs on identical networks/demand:
- fixed stop assignment;
- p-median and maximal-covering baselines;
- DRT feeder with static stops;
- DRT feeder with dynamic stops;
- fixed-route-only and hybrid services.

Report coverage within declared network-walking thresholds, walking/wait distributions, door-to-door time, transfer risk, completed/unserved demand, site investment, fleet/operator cost, passenger accessibility and area-level worst-served results. Do not compare against an unavailable baseline or invent its behavior.

### Tier D — calibrated demand response

Only after obtaining rights-cleared and appropriately aggregated boarding/request/denial observations, estimate how demand responds to fare, access time, wait, reliability and transfers. Split train/validation/test by time and geography; keep holdout observations out of calibration; report calibration, uncertainty, subgroup sample sizes, drift and out-of-domain abstention. Synthetic elasticities remain declared scenarios, never real demand evidence.

## 7. Data acquisition and claim discipline

Potential future sources include OpenStreetMap pedestrian topology and accessibility tags, municipality transport/sidewalk inventories, transit agency GTFS/GTFS-Realtime, DRT request/booking and denial aggregates, and permissioned accessibility audits. Each source must be separately assessed for licence/terms, schema, completeness, geography, observation period, update cadence, extraction reproducibility and privacy risk.

Do not join aggregate passenger counts to invented coordinates or infer accessibility from missing tags. Preserve source payloads/hashes and a versioned crosswalk from source features to graph IDs when a real-data adapter is built.

## 8. Ownership

- **Symtropy:** deterministic pedestrian access and stop-location reference model, service design and scenario benchmark.
- **Sol-Atlas:** read-only spatial projection, access gaps and conflicting geospatial evidence.
- **Symthaea:** advisory demand/uncertainty modelling and transfer evidence; no forecast becomes authoritative service demand by itself.
- **Mycelix:** identities, data rights, participant consent and later owner-authorized service/resource commitments.
- **Mobility Fabric:** integrated public-facing service design only after the underlying access, schedule and authority layers are qualified.

