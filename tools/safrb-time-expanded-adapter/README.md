# SAFRB time-expanded adapters

This crate contains two deliberately distinct, research-only mappings into the shared single-commodity flow kernel.

## Existing SAFRB obligation adapter

The original adapter maps the frozen synthetic SAFRB v0.1 obligation profile into the shared flow kernel.

It validates exact node/edge identities, one-step time chronology, integer lower/upper capacity bounds, one quantity unit, opening-stock reconciliation, route aliases to shared physical-resource capacity gates, matching per-window capacity evidence, and service obligations at beneficiary nodes.

It builds separate lower and upper graph instances. It reports (1) joint all-obligation feasibility, (2) each beneficiary window's individual maximum under lower and upper bounds, and (3) the allocation in one joint flow witness. Independent maxima are not additive when obligations share capacity and are never presented as a jointly feasible schedule. Joint lower/upper results and every computed isolated maximum include portable `FlowCertificateBundle` objects that carry the exact modified graph, graph digest, edge-flow witness and min-cut. Consumers must independently call `bundle.verify()` after deserialization. Hypothetical restoration results also carry lower/upper bundles, but remain explicitly `hypothetical_counterfactual_not_admitted`. To bound solver cost, they are computed only when the joint lower-bound problem is infeasible and there are at most 32 obligations; they are not computed when joint lower-bound service is already feasible, are explicitly omitted above that limit, and are skipped during counterfactual search. The v0.1 profile supports at most 128 obligations and one beneficiary obligation per time index. It also binary-searches a monotone minimum hypothetical capacity uplift and marks changed capacity evidence as hypothetical.

The generic kernel owns only graph mathematics. Mycelix owns identity, issuer recognition, legal access, evidence lineage, privacy and common-cause dependency closure. Symthaea owns decision-aware evidence acquisition. Sol-Atlas owns read-only projection. Power Fabric owns the beneficiary service profile. This adapter does not authenticate measurements, establish legal rights, convert units, qualify field capacity, estimate prices, authorize action, or prove actual beneficiary service.

A successful lower-envelope result means only that the declared synthetic graph can satisfy all listed obligations simultaneously. An individual per-window maximum is a separate diagnostic and does not prove joint feasibility or a beneficiary guarantee. A failed or malformed input returns an error; unsupported schema/model forms are not coerced into a single-commodity graph.

## Temporal inventory/handling profile v0.1

The separate `temporal_profile` module explores a narrower and explicit temporal inventory model. It is versioned independently from the legacy adapter schema:

`safrb-temporal-inventory-handling-arrival-at-period-start-v0.1`

The model separates four distinct constraints:

1. **End-of-period storage carry.** Inventory retained between periods traverses a carry edge capped by node storage capacity.
2. **Outbound handling.** Every transfer departure from the same physical node during the same period passes through one shared handling gate.
3. **Beneficiary service issue.** Service withdrawals at a node/period pass through a separate gate, so issue capacity is not conflated with outbound handling.
4. **Route capacity and transit.** Each declared transfer has its own route capacity and explicit whole-period transit. Zero-transit and same-period movement are rejected.

The period-start convention is explicit: opening inventory and receipts become available at the start of their declared period. This permits same-period cross-docking when flow is routed through the handling gate; only inventory carried beyond the period is subject to the storage carry capacity. This profile does not model peak in-period occupancy, unloading, staging, or a forced dwell interval. Those require additional constraints and are not inferred.

For physical node (n) and period (t), the compiled graph enforces the inventory balance

[
O_{n,t} + R_{n,t} + A_{n,t} + C_{n,t-1}
=
H_{n,t} + Q_{n,t} + C_{n,t},
]

where (O) is opening stock (period zero only), (R) is period-start receipts, (A) is transfer arrivals, (C) is carried inventory, (H) is outbound transfer handling, and (Q) is service issue. The gates enforce:

- (0 \le C_{n,t} \le S_n) for periods with a following period;
- (H_{n,t} \le H_n^{\max}) across all departures from node (n) in period (t);
- (Q_{n,t} \le Q_n^{\max}) across all services at node (n) in period (t);
- each transfer flow is bounded by that transfer's route capacity and arrives only after its declared transit periods;
- each service edge is capped by its `requested_quantity`.

`requested_quantity` is a service request/ceiling, **not** a mandatory minimum-delivery constraint. A maximum-flow result states how much of the declared request can be served in this graph; it does not by itself prove a minimum service obligation was met.

For v0.1, storage, handling and service-issue capacities are constant over the modeled horizon. Dynamic per-period capacities, common physical resources shared across distinct node identities, multiple commodities, grade conversion, process coupling, stochastic disruptions and intra-period event ordering are outside this model class.

Each profile includes a case identifier and a period-timebase reference. Both, along with the quantity unit and beneficiary boundary, are bound into canonical graph identity. The reference is not dereferenced or authenticated by this crate: callers must qualify its issuer, authority, validity window and source data outside this compiler before treating it as evidence.

### Independent temporal certificate verification

The separate `temporal_verify` module first verifies the kernel's graph-bound max-flow/min-cut bundle, then independently reconstructs the expected temporal graph from the supplied profile. It does not call the temporal compiler or solver. It checks:

- exact graph node and edge identities, endpoints, capacities and metadata;
- case, unit, quantity-boundary and period-timebase binding;
- complete edge-flow witness coverage and per-edge bounds;
- per-node/per-period inventory conservation;
- reconciliation of every handling gate to all transfer departures;
- reconciliation of every issue gate to all service withdrawals;
- equality of source receipts/opening-stock flow, beneficiary service flow and certified maximum flow.

A certificate is only meaningful together with the exact profile used to interpret it. Changing a receipt quantity, case identifier or timebase makes the prior bundle invalid for that profile.

### Tests and qualification

The temporal tests cover cross-dock throughput above end-of-period storage, carried inventory bounded by storage, shared handling across parallel departures, route arrival ordering, zero-transit rejection, opening-stock drawdown, overflow and expansion-budget checks, deterministic graph encoding, and mutations of receipt capacity and timebase. A 250-seed bounded multi-beneficiary corpus is checked against an exhaustive physical-quantity oracle that does not rebuild the compiled graph; every positive result also passes the independent temporal verifier. The corpus tests aggregate requested delivery only, not mandatory beneficiary floors or priority allocation. Existing adapter tests cover shared-pump aliases, stale evidence, half-open time intervals, and joint-versus-individual maxima.

The Rust exact-head workflow is `.github/workflows/safrb-flow-rust.yml`. It pins the repository Rust toolchain and checks exact checkout, formatting, Clippy, Rust tests, and independent portable certificate conformance. A green run qualifies only the exact commit recorded by that run; later commits require fresh receipts. Repository tests do not establish evidence authenticity, legal access, physical asset qualification, dispatch authority, or actual beneficiary service.

## Beneficiary minimum-floor feasibility v0.1

The separate `beneficiary_floors` module proves whether a set of mandatory per-beneficiary minimum quantities can be met **jointly** in the supplied temporal single-commodity graph. It does not treat the graph's aggregate maximum requested delivery as a substitute for a floor-satisfying allocation, and it does not optimize priority tiers or operational cost.

### Exact lower-bound circulation reduction

For each declared service floor, the service edge receives a lower bound `l` and retains its request ceiling as upper bound `u`. The producer replaces each original capacity by `u - l`, applies the node-balance transformation, adds a sink-to-source return arc and super-source/super-sink arcs, and solves the resulting circulation-feasibility max-flow. All balances and capacity sums use checked arithmetic; graph expansion is checked against kernel node/edge ceilings before solving.

- If the auxiliary maximum flow equals the total required super-source flow, every mandatory floor is jointly feasible. The report includes the recovered original edge-flow allocation and per-beneficiary reconciliation.
- If the auxiliary maximum flow is smaller, the lower-bound circulation cannot be satisfied. The report retains the exact auxiliary graph-bound max-flow/min-cut certificate and exposes **no original allocation**.

### Independent verifier

The verifier reconstructs the auxiliary graph from the original temporal graph and submitted floors without calling the producer's reduction builder. It compares canonical graph bytes, verifies the kernel certificate, checks that the report's feasibility disposition matches the max-flow result, reconstructs the original flow, verifies node conservation and checks every beneficiary floor against its request ceiling. The report binds the exact base-graph digest, case ID, obligations and auxiliary graph.

### Portable contracts

- `schemas/beneficiary-floor-feasibility-input-v0.1.schema.json` defines the temporal profile plus mandatory-floor request envelope.
- `schemas/beneficiary-floor-feasibility-v0.1.schema.json` defines the report, exact base graph, auxiliary certificate and optional allocation.
- Rust types use strict Serde serialization/deserialization and reject unknown fields.
- Tests cover joint feasibility, jointly impossible floors despite individual route possibility, request-ceiling violations, unknown/duplicate services, changed floors, forged allocations, strict JSON round-trip and schema-document parsing. A 250-seed bounded multi-beneficiary corpus checks the reduction against an independent physical-quantity oracle built from per-beneficiary route/issue/request limits and shared supply/handling limits; every result is then checked by the separate report verifier.

### Claim boundary

This is a synthetic joint-feasibility proof for the declared graph only. It does not prove that the beneficiary identity is authenticated, that the physical capacity evidence is true or current, that legal authority exists, that a dispatch is authorized, or that service was actually delivered. Priority allocation and cost optimization are separate stages and must preserve all mandatory floors; no arbitrary Big-M scalarization is admitted.

## Robust beneficiary-floor scenarios v0.1

The separate `robust_floor_scenarios` module evaluates one common set of mandatory beneficiary floors across each supplied complete scenario. Each scenario gets its own lower-bound circulation certificate and independently verified allocation or infeasibility result.

### Disposition semantics

- `GuaranteedAcrossSuppliedScenarios`: every supplied scenario jointly satisfies every declared floor.
- `PossibleInAtLeastOneSuppliedScenario`: at least one supplied scenario satisfies all floors, but at least one does not.
- `NotFeasibleInAnySuppliedScenario`: no supplied scenario satisfies all floors.

**Recourse assumption:** v0.1 supports only `scenario_observed_before_allocation`. It assumes the operating scenario is identified before the scenario-specific beneficiary allocation is chosen. Therefore the guarantee is a full-recourse guarantee across the supplied set. It is not a here-and-now common allocation. A non-anticipative or staged-revelation policy requires explicit scenario-tree constraints and a separate model class; the API rejects any attempt to claim it through this v0.1 profile.

Every floor service ID must map to the same beneficiary node and exact service period in every scenario. Scenario-dependent route, handling, storage, issue capacity and request ceilings may vary, but service identity/window may not drift. Incomparable quantity units, quantity boundaries, calendars, timebases, schemas or horizons are rejected.

### Independent verification and portable identity

The report retains per-scenario lower-bound reports. Its verifier recomputes the scenario-set digest, floor-set digest and combined assurance-input digest; verifies every scenario certificate; and recomputes the aggregate disposition and counts. Scenario and profile-array ordering does not change canonical identity, while changing a scenario profile, floor, service-node mapping, service period, recourse assumption or scenario-set ID invalidates the report.

The robust scenario suite also includes a 250-seed physical-oracle corpus. Each set contains two to four complete scenarios; the independent oracle classifies each using the declared common handling ceiling and the sum of mandatory floors, then checks the aggregate `Guaranteed` / `Possible` / `NotFeasible` disposition and every scenario-specific lower-bound receipt. It does not rely on the temporal graph compiler or circulation reduction to determine the expected scenario-set disposition.

Portable schemas:
- `schemas/robust-beneficiary-floors-input-v0.1.schema.json`
- `schemas/robust-beneficiary-floors-report-v0.1.schema.json`

### Claim boundary

Guaranteed means guaranteed across the *supplied finite synthetic scenario set*, assuming scenario observation before allocation. It does not establish that the set is complete, that scenarios are authenticated or physically exhaustive, that probabilities are known, or that source authority, legal rights, physical qualification, dispatch authorization or actual service exists. It never splices capacity maxima from different scenarios.

## Evidence-bound dynamic capacity schedule v0.1

The separate `capacity_admission` module validates a versioned schedule of externally pre-admitted capacity records over the modeled discrete-time horizon. It is a structural admission layer; it does not yet compile the schedule into the flow graph.

### Schedule contract

- Each record binds a canonical physical resource reference, one modeled subject and capacity role (`storage`, `handling`, `service_issue`, `route`), an exact unit/boundary/timebase, source-byte digest, admission-receipt digest, issuer and authority references.
- Capacity records are half-open intervals `[effective_from_period, effective_until_period_exclusive)`.
- Every required subject must be covered exactly once over `[0, horizon_last_period + 1)`. Gaps and overlaps are rejected; values are never interpolated or carried forward.
- The evidence must remain fresh through the entire effective interval.
- Only `conservative_operational_bound` records with externally supplied `admitted` status are accepted. Demonstrated/nameplate/hypothetical, stale/revoked/unknown/conflicted records are not silently promoted.
- Within the same capacity role, one canonical physical resource cannot be represented as multiple graph subjects. Such alias splitting is rejected as `unsupported` pending a dedicated shared-resource gate compiler.
- Input array order does not affect the canonical schedule digest; any content mutation does.
- Each report window retains the accepted `conservative_operational_bound` class and `admitted` status alongside the source/admission digests; consumers do not need to infer why the record passed structural admission.

### Independent verification and tests

`verify_capacity_schedule` reconstructs required-subject coverage, half-open continuity, evidence-class/status, freshness and window receipts without calling `validate_capacity_schedule`. Tests include adjacent windows, exact boundary handoff, overlap, gap, staleness, revoked/unknown/conflicted evidence, unit/boundary/timebase mismatch, alias splitting, changing physical identity, report digest/window tampering, strict JSON round-trip and a 200-seed contiguous-window oracle.

### Trust and claim boundary

The `admission_status`, issuer/authority and admission-receipt digest are externally supplied claims. This crate does not verify signatures, trust roots, revocation registries, source bytes, calibration or physical measurements. A structurally valid report proves only that the supplied records form a complete, non-overlapping, freshness-compatible schedule under the declared input. It does not prove the capacities are physically true or that the upstream authority correctly admitted them.

The v0.1 module also does not compile dynamic capacity values into the time-expanded flow graph, does not enforce cross-role shared-asset constraints, and does not model one common resource shared across multiple distinct graph subjects. Those remain follow-on model/compiler work; no dynamic-capacity service guarantee is claimed.

Portable schemas:

- `schemas/capacity-schedule-input-v0.1.schema.json`
- `schemas/capacity-schedule-report-v0.1.schema.json`

Related issue: [#7751](https://github.com/Luminous-Dynamics/symtropy/issues/7751).

The next mobility-policy work [#7876](https://github.com/Luminous-Dynamics/symtropy/issues/7876) is a separate consumer of admitted route/time windows; this v0.1 schedule module remains structural admission only and does not compile dynamic capacities into a movement or service graph.

## Next research increments

- [#7735](https://github.com/Luminous-Dynamics/symtropy/issues/7735): temporal semantics and the distinction between carried inventory and throughput.
- [#7751](https://github.com/Luminous-Dynamics/symtropy/issues/7751): dynamic evidence-bound capacity windows, receipt admission modes, shared cross-node resources, and finer event ordering.
- [#7710](https://github.com/Luminous-Dynamics/symtropy/issues/7710): independent min-cost-flow optimality certificates and LEMON/OR-Tools comparison.
- [#7760](https://github.com/Luminous-Dynamics/symtropy/issues/7760): explicit beneficiary minimum floors, priority tiers and independent allocation feasibility.
- [#7647](https://github.com/Luminous-Dynamics/symtropy/issues/7647): scale and resource-budget qualification.
- [#7894](https://github.com/Luminous-Dynamics/symtropy/issues/7894): compile admitted route-capacity schedules into physical mobility policies.

The solver comparison must use equivalent objectives, graph models, integer ranges, units, hardware and budgets. DIMACS Network Flows 2.0 instances and generators provide a shared basis; LEMON CostScaling/NetworkSimplex and OR-Tools are solver comparators, not a substitute for semantic validation. No SOTA performance advantage is claimed by this adapter or its current small conformance corpus.

## Physical mobility recourse oracle v0.1

The `mobility_oracle` module is a bounded exact reference for scenario-contingent movement of homogeneous mobile resources. It composes with the scenario/recourse model in [#7796](https://github.com/Luminous-Dynamics/symtropy/issues/7796) and the two-site zero-time reference in [#7831](https://github.com/Luminous-Dynamics/symtropy/pull/7831). Programme issue: [#7876](https://github.com/Luminous-Dynamics/symtropy/issues/7876).

### Model and limits

- 2–4 sites, 1–4 integer mobile units, at most 8 directed movement arcs, 1–8 finite scenarios and service boundaries 0–4.
- Every movement arc has a positive integer travel duration, its own departure capacity, a canonical physical corridor identity/capacity and an explicit list of available departure periods.
- Unit states are exclusive: at one site, or in transit on one arc until its checked arrival boundary. A travelling unit is unavailable at both endpoints.
- Service floors are checked at the service boundary before the period's movement decisions. One unit supplies one declared service unit at one site in that period.
- Route closures carry both the physical departure period and the period in which the closure is observed. Decisions use only observations revealed by their decision boundary; a closure still invalidates a movement at the physical departure time even when its report arrives later.
- Here-and-now policies use one common information set. Adaptive policies may differ only after their observable histories differ. Scenario IDs are not part of the observable-history digest.
- Per-arc and shared-corridor capacities are checked per departure period. Static capacities remain the legacy default; the capacity-envelope integration adds complete scenario-specific, evidence-bound departures without interpolating gaps. Reverse routes must be declared separately.

These are exact-reference ceilings, not deployment-scale promises. The current profile does not model continuous travel, heterogeneous units, route costs, in-transit corridor occupancy beyond departure capacity, stochastic scenario probabilities, asset condition or dispatch authority.

### Producer and independent reference

The producer enumerates policy actions by current information set and physical state, with a hard search budget. Search-limit exhaustion is a distinct outcome and never becomes an infeasibility claim.

The independent reference takes a different path: it enumerates physically legal trajectories per scenario, then joins those paths only where decision-time observable-history digests agree. Its verifier independently re-admits the input, replays a submitted policy, checks movement/arrival/service/corridor accounting and uses the trajectory oracle to challenge infeasibility dispositions.

The seeded test lane uses 250 deterministic tiny scenario trees and compares the producer's disposition/witness with the independently enumerated policy paths. Frozen tests cover:
- zero-time information relaxation versus late physical arrival;
- arrival exactly at the required service boundary;
- directed routes (no inferred reverse arc);
- decisions that can/cannot branch before demand is revealed;
- in-transit resource unavailability;
- parallel route aliases sharing one physical corridor;
- late-reported route closures;
- insufficient total mobile units;
- policy/history digest mutations and canonical ordering;
- 250 deterministic tiny policy instances checked against independent scenario trajectories.

### Result and claim boundary

The report distinguishes `here_and_now_feasible`, `mobility_feasible_only_with_recourse`, `information_relaxation_only`, `not_feasible_within_supplied_tree` and `search_limit_exceeded`. A zero-time relaxation is an optimistic bound only; it does not establish that a resource can physically arrive before service is due.

Portable schemas:
- `schemas/mobility-instance-v0.1.schema.json`
- `schemas/mobility-report-v0.1.schema.json`

A passing synthetic contract establishes only the bounded model and supplied scenario set. It does not authenticate routes, travel times, source authority, asset condition, legal access, scenario completeness, field service or operational dispatch. No SOTA performance advantage is claimed.

## Evidence-bound mobility capacity integration v0.1

The separate `mobility_capacity` module consumes the Route-role schedule contract from `capacity_admission` and compiles it into the physical mobility oracle. It does not duplicate schedule admission.

### Binding and compilation contract

- Every directed movement arc has one distinct route-capacity subject and an explicit canonical route resource reference.
- All logical aliases of one `corridor_ref` must share one corridor-capacity subject; splitting aliases across independently admitted subjects is rejected.
- One complete schedule is required for every mobility scenario. Case, scenario, horizon, timebase, unit and quantity boundary must match the envelope exactly.
- The required subject set must match the declared arc/corridor bindings exactly. Every admitted record must have Route role and the expected canonical resource identity.
- Schedules cover the full half-open interval `[0, horizon_last_period + 1)`. The final boundary is retained for temporal completeness; departures occur only before the last service boundary.
- Each scenario receives one capacity override for every arc and every departure period. A zero capacity is an explicit no-departure constraint, not missing evidence.
- Dynamic evidence may tighten, but may not exceed, the structural per-arc or corridor ceiling declared by the source mobility graph. There is no static fallback for gaps, stale/revoked records, unknown subjects or scenario mismatches.

### Independent verification

The producer validates the schedule inputs and emits the admitted-schedule reports plus the compiled mobility instance. The independent verifier separately re-admits the source mobility instance, verifies every schedule receipt, reconstructs the subject/resource map from the original bindings, rebuilds every scenario-period capacity directly from the original evidence records, and compares the entire compiled model and digests. It does not call the producer compiler.

The claim ceiling remains structural: the upstream capacity records are only marked externally admitted. This layer does not authenticate issuer signatures, prove issuer authority, validate measurement truth or route identity, establish scenario completeness, authorize dispatch or verify field service.

Portable schemas:
- `schemas/mobility-capacity-envelope-input-v0.1.schema.json`
- `schemas/mobility-capacity-report-v0.1.schema.json`
- `schemas/mobility-instance-v0.1.schema.json`
- `schemas/mobility-report-v0.1.schema.json`

Frozen tests exercise temporal capacity changes, shared corridor aliases, one low-capacity scenario among higher-capacity scenarios, coverage gaps, stale records, dimensional mismatch, subject/resource mismatch, alias splitting, forged compiled overrides and altered schedule receipts. They are model-contract tests; exact-head qualification remains the separate CI gate.


## Physical mobility candidate verification archive v0.1

The `mobility_candidate_archive` module admits only plans that pass the existing independent `verify_mobility_report` replay against the exact supplied mobility instance. It emits a content-addressed `physical_model_verified` receipt binding the instance, plan, deterministic Serde JSON report serialization and verifier profile.

The monotone archive API exposes admission but no update/removal operation: it is idempotent for an exact receipt and refuses a different report for an already archived plan. A failed candidate cannot overwrite or extend the archive. Changing the physical input makes the archive stale for the new input; historical receipts remain available and can still be replayed against the original input.

This is deliberately a **physical-model-only** qualification layer. It does not qualify evidence authenticity, actor-specific knowledge, current authority, legal access, source independence, field conditions, dispatch authorization or delivered beneficiary service. Those obligations remain separate and must compose later through #7919/#7921 and the portable capsule contract in #7812.

Portable schemas:
- `schemas/mobility-candidate-receipt-v0.1.schema.json`
- `schemas/mobility-candidate-archive-v0.1.schema.json`

The report digest is over the deterministic Serde JSON serialization used by this verifier profile, not arbitrary original transport bytes. The receipt digest is an integrity binding, not a signature or an external trust anchor. The archive does not establish global completeness; a verifier must replay each receipt against the exact input and report bytes.


## Typed mobility counterexamples and exact no-goods v0.1

The candidate archive now has a typed evaluation boundary. A failed call to the existing string-error verifier is **not** automatically a physical rejection:

- a positively replayed feasible candidate returns the existing PHYSICAL_MODEL_VERIFIED receipt;
- a concrete counterexample is emitted only when the dedicated checker independently reconstructs a beneficiary service-floor shortfall;
- every other unclassified verifier failure remains INDETERMINATE;
- an unknown input/report schema is UNSUPPORTED.

The first counterexample profile is intentionally narrow: one supplied scenario, a here-and-now policy, no observation events, no route closures and no dynamic route-capacity overrides. The checker independently reconstructs unit positions, route legality, per-departure arc/corridor capacities and service at each boundary. A service-floor counterexample binds the exact instance, plan and serialized report digests, verifier profile, scenario, site, service period, required units, observed units and shortfall. Offline verification re-derives every field.

A replayed counterexample may be converted into an **exact candidate-and-model no-good**. It applies only to that exact plan digest and physical-model digest. It is not a generalized cut, it does not affect neighboring plans, and it does not qualify actor knowledge, evidence authority, legal access or dispatch.

Unsupported profiles, malformed/digest-mismatched reports, missing evidence, timeouts and other unclassified failures never produce no-goods. Generalized cuts remain excluded until a separately implemented independent checker proves their derivation and validity domain.

Portable schemas:
- schemas/mobility-counterexample-v0.1.schema.json
- schemas/mobility-exact-no-good-v0.1.schema.json

This is a first bounded witness lane, not a claim of a complete typed counterexample taxonomy. The next increments should add separately identified and independently replayed predicates for route closure/departure legality, travel-time arrival, route/corridor overload and non-anticipativity. Each predicate needs its own frozen known-answer and mutation corpus before it can create a no-good.


### Exact physical-model no-good set v0.1

The module also provides a bounded, admission-only physical no-good set. It is created for one exact MobilityInstance digest and admits an entry only by replaying its typed service-floor counterexample against the original report and plan.

- Exact duplicate admission is idempotent.
- A conflicting report/witness for an already rejected plan is refused without mutation.
- A plan is skipped only when its exact canonical plan digest is present under the exact bound physical-model digest.
- A neighboring plan is not excluded.
- A changed physical model makes the set stale; historical entries are retained but cannot be queried for the new model.
- Offline verification reconstructs every no-good from the exact source report and counterexample. Tampered entries and omitted source pairs are rejected.

The set's serialized representation is **not** a cryptographic append-only log or a proof of global completeness. An in-process API without removal methods only enforces local admission behavior; durable external integrity and omission/split-view resistance remain Mycelix transparency/checkpoint responsibilities.

This no-good is limited to the exact physical model and beneficiary-floor predicate. It is **not** an all-decision R2 no-good: actor, purpose, evidence basis, issuer checkpoints, revocation, legal authority, policy and the decision service interval are not bound here. Do not reuse it to suppress a decision under a different assurance scope. A full decision-level no-good must wait for #7921 and Mycelix owner-native authority/evidence receipts and bind the entire decision scope.

Portable schema:
- schemas/mobility-exact-no-good-set-v0.1.schema.json
