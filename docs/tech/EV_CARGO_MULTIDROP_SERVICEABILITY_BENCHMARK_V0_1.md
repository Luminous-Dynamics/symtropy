# EV Cargo Multi-Drop Serviceability Benchmark v0.1

**Status:** research/benchmark contract; not an implemented optimizer, physical test, or vehicle qualification.

## 1. Why this is the next research layer

The current 3D cargo-state evaluator represents a customer manifest, load/unload events, candidate-specific 3D placements, cargo-bay and aperture geometry, and a route-indexed cargo state. It checks axis-aligned containment, overlap, obstruction collisions, aperture cross-section fit, mass conservation and centre-of-mass moments. The axle adapter projects the item-level longitudinal CoM bounds into a static two-axle model.

It does **not** prove that an item can be moved from its placed pose through a door along a collision-free swept path without moving other items. A door cross-section fit is not an extraction-path proof. It also does not calculate unloading time, ergonomic burden, restraint adequacy, or vehicle energy from telemetry.

This creates a tractable and important gap between *geometric packing* and *serviceable multi-drop loading*.

## 2. Related work and the actual comparison boundary

### Multi-drop 3D multiple-bin packing

Liu and Jiang, “Multi-objective dynamic feedback algorithm for solving the multi-drop three-dimensional multiple bin-size bin packing problem,” *Computers & Industrial Engineering* 203 (May 2025), article 111059, DOI: [10.1016/j.cie.2025.111059](https://doi.org/10.1016/j.cie.2025.111059).

The paper frames multi-drop loading as a three-objective problem: improve vehicle space utilization, reduce vehicle usage cost and reduce a spatial blockage index derived from unloading sequence. It proposes a multi-objective dynamic feedback algorithm (MODFA), with NSGA-III identified among its method components. This is the closest direct academic comparator for stop-aware packing. The public article preview establishes the scope and objectives, but not enough of the detailed model, benchmark instance data or blockage-index formula to claim a faithful reproduction here. Reproduction must obtain the full method, exact instance source and complete parameterization first.

### Integrated packing, axle balance and stability

Giménez-Palacios et al., *Computers & Operations Research* 194 (October 2026), article 107572, DOI: [10.1016/j.cor.2026.107572](https://doi.org/10.1016/j.cor.2026.107572).

This is the separate 2026 two-stage ILP reproduction tracked by [#8201](https://github.com/Luminous-Dynamics/symtropy/issues/8201). It provides a useful pallet-selection/truck-loading comparator with axle and simplified support constraints. Do not conflate its paper-faithful benchmark with the EV multi-drop extension or interpret simplified support as restraint/dynamic qualification.

### Integrated pickup/delivery and no-rehandling

Männel and Bortfeldt, “Solving the Pickup and Delivery Problem with 3D Loading Constraints and Reloading Ban” (2018), DOI: [10.24352/UB.OVGU-2018-545](https://doi.org/10.24352/UB.OVGU-2018-545). The work couples pickup/delivery routing with 3D loading and a reloading ban, and reports experiments on 54 benchmark instances. This provides an additional baseline family for route/load coupling and no-rehandle constraints.

### South African empirical EV-energy calibration

Sello et al., “Empirical performance assessment of South Africa’s first commercial electric minibus taxi,” *African Transport Studies* (December 2026), article 100117, DOI: [10.1016/j.aftran.2026.100117](https://doi.org/10.1016/j.aftran.2026.100117). The case report uses telemetry from 33 trips and models consumption as a function of speed and tractive force, including payload, gradient and regenerative braking. Its reported median trip-energy error is 6.22% under leave-one-trip-out validation. The authors make data and code available at [the Caneval AFTRAN-D GitLab tree](https://gitlab.com/emobilitylab/caneval/-/tree/AFTRAN-D).

This is South African measured evidence and a valuable methodological comparator, **not a cargo-van dataset**. Vehicle class, duty cycle, auxiliary loads and payload/body configuration differ. Its results must not be transferred as LC-02 energy-performance claims.

## 3. Paradigm shift: from a packed box to a serviceable mission

The benchmark unit should be a **fixed customer manifest executed over a stop sequence by one exact vehicle configuration**, not a static bin and not an abstract route distance.

Keep these evidence objects separate:

1. **Customer manifest:** item identity, measured mass and uncertainty, dimensions/shape, destination, handling restrictions, and load/unload events.
2. **Candidate loading plan:** item poses and supports in an exact body/datum revision, assigned doors, load sequence, and planned handling operations.
3. **Stop-state accessibility:** whether each destination item can be extracted through a permitted aperture with a collision-free swept path and without unplanned rehandling.
4. **Vehicle load state:** mass, 3D CoM/moments and static axle projection at every route segment, with separate qualified interfaces for suspension, restraint and dynamics.
5. **Energy/service record:** battery-terminal energy by named channel, route conditions, payload state, charging, stop duration and completed service outcomes.
6. **Economics:** comparable vehicle capital/lease, energy, maintenance, labour, downtime, infrastructure and residual-value boundaries.

A single load-valid flag would erase material differences. Report a vector of dispositions: geometry fit, manifest reconciled, extraction path clear, rehandling required, mass/axle screen, restraint evidence, dynamic/structural qualification, energy evidence and service outcome. UNKNOWN must remain distinct from PASS.

## 4. New v0.2 evaluation dimensions

### A. Stop-aware extraction and blockage

For each unload event, record:
- target item and destination stop;
- chosen aperture and permitted extraction direction;
- item pose and dimensions at the start of extraction;
- swept-volume/path result against every other item, fixed obstruction and vehicle opening;
- blockers by item ID and destination stop;
- whether any other item must be shifted, temporarily removed or re-secured;
- planned and measured handling operations and elapsed time.

Initial rectilinear model: permit translation along a declared extraction axis with no rotation. Test the full swept cuboid, not just the opening cross-section. External worker clearance and door/kerb geometry remain separate inputs. Later versions may add allowed rotations and multi-segment manipulation paths only with explicit configuration and collision checks.

Do not invent a formula and call it the paper's spatial blockage index. First reproduce the published index exactly. Until then, publish transparent primitive measures:
- **direct-extraction rate:** fraction of unload events with a clear path and no rehandling;
- **blocked-item count and mass:** blockers at each stop;
- **rehandling count:** number of non-target items moved to complete an unload;
- **rehandling mass-distance:** mass moved multiplied by measured or explicitly modelled handling distance;
- **unload labour time:** person-seconds by stop, with measurement boundary;
- **stop service delay:** measured handling delay attributable to cargo access.

### B. Load-state and restraint continuity

Re-evaluate mass points and axle envelopes after every delivery. If a delivery requires moving another item, record the intermediate load states too. A cargo plan is not operationally valid if it assumes a rehandle but never models the intermediate state.

The existing 3D/axle work remains a screening layer only. Restraint, structural load path, suspension/wheel loads and dynamic response must each be independently qualified. See [#8008](https://github.com/Luminous-Dynamics/symtropy/issues/8008) and [#8202](https://github.com/Luminous-Dynamics/symtropy/issues/8202).

### C. Empirical EV energy and service

Retain six distinct battery-terminal channels already used by the cargo mission kernel: traction, cabin HVAC, cargo thermal, liftgate/PTO, body auxiliary and standby. Bind every measurement to exact vehicle/pack/body/software/tyre configuration and named meter boundary.

For energy modelling, compare:
- constant kWh/km baseline;
- route/duty-cycle stratified baseline;
- speed/tractive-force map with grade, payload state and regeneration;
- optional thermal/body auxiliary submodels where independently measured.

Split data by whole route-day and, where possible, by vehicle/fleet—not random adjacent time samples. Calibration data must predate holdout forecasts. Use paired comparisons on the same mission and report error by payload band, temperature, grade, traffic, vocation and configuration. A city-minibus result is a methodology reference, not a cargo-van substitute.

## 5. Baselines to reproduce

1. Exact small-instance oracle (MILP or exhaustive search) to establish optimums and lower bounds.
2. First-Fit Decreasing / extreme-point constructive packing, with deterministic tie-breaks.
3. Strong local-search baselines: GRASP, ALNS or large-neighbourhood search with identical feasibility checks.
4. 2025 MODFA / NSGA-III multi-drop baseline, after paper-faithful model and instance reproduction.
5. 2018 3L-PDP reloading-ban baseline on its original 54 instances, where source and licence permit.
6. 2026 two-stage ILP baseline on its 300 paper-derived instances, separately tracked by #8201.
7. Candidate-specific EV mission extension with exact manifest, stop order, geometry, aperture, mass and measured energy.

All methods must receive the same item manifests, candidate fleet, stop sequence, geometry, hard constraints, random seeds, runtime and compute budget. Heuristics may not use information unavailable to competing baselines.

## 6. Benchmark metrics and ambitious targets

### Hard correctness gates

- 100% mass conservation at every segment and every intermediate rehandle state.
- 100% of reported feasible extraction paths pass the independent swept-volume checker.
- Zero false-feasible outcomes on frozen adversarial controls.
- Zero unreported rehandles; every required movement is visible in the solution.
- 100% of candidates retained in matched comparisons, with explicit rejection reasons.
- Stable canonical digests under 100 permutations of semantically unordered input sets.
- Exact solutions and matching objective values on all frozen small-instance oracle cases.

### Optimization and operations

Report full Pareto fronts, hypervolume (with a fixed, declared reference point), epsilon indicator, exact/relaxed bounds, feasible-solution rate, p50/p95 runtime, and objective values. Do not compare an algorithm's best run to another algorithm's average run.

A useful stretch target is at least a 5% relative hypervolume improvement over the strongest reproduced baseline at equal compute budget on a preregistered held-out set, with bootstrap confidence intervals and no deterioration in hard feasibility. Treat this as a target to test, not a current result.

Also report direct-extraction rate, rehandles per delivery, rehandling mass-distance, median/p95 unload time, and on-time service rate. Volume utilization is only one axis; a highly packed van that delays every delivery may be operationally inferior.

### Energy and prediction

On measured, configuration-matched holdouts, target:
- median trip-energy absolute percentage error at or below 5%;
- 90% prediction-interval empirical coverage between 87% and 93%;
- p90 absolute trip-energy percentage error at or below 10%;
- absolute signed bias at or below 2% of measured trip energy.

Report sample counts and confidence intervals per operating stratum; no pooling over unsupported shifts. If the sample is too small, label it exploratory rather than passing the target. The South African minibus paper's reported 6.22% median trip-energy error is a useful external reference, but not a directly matched comparator.

## 7. Adversarial negative controls

- Door opening fits but the full extraction sweep collides with another item.
- Target item is blocked by a later-stop item; rehandle is necessary but absent from the plan.
- Rehandle temporarily overloads an axle or creates an unsupported cargo state.
- Item dimensions fit nominally but exceed a tolerance bound.
- Cargo mass is correct in aggregate but item identities/stop assignments are wrong.
- A delivery changes the cargo state but the solver reuses the departure centroid.
- Same trip leaks adjacent time samples across train and holdout.
- An energy measurement at charger input is compared with a battery-terminal forecast.
- A minibus energy model is treated as a van-specific validation.
- A geometry-valid load is called restraint-qualified without a qualified anchor/body load path.
- A nominally optimal layout requires more handling time or misses delivery windows.

## 8. Implementation sequence and ownership

- **P0 — specification and paper audit:** reproduce the MODFA objective definitions and 2018 no-reloading benchmark contract; preserve source and licence receipts.
- **P1 — primitive access evaluator:** rectilinear swept extraction for fixed axis-aligned boxes; transparent blockers and rehandle states; independent checker.
- **P2 — optimizer interface:** expose accessibility outputs to #6147; keep optimizer ownership there rather than building a second packing engine in this crate.
- **P3 — measured mission integration:** source-qualified South African route/manifests and energy telemetry through #7970/#7971 and existing forecast-calibration work #7240.
- **P4 — physical qualification:** ISO 27956 applicability and restraint/body tests through #8202; static axle projection remains non-authoritative.
- **P5 — matched head-to-head benchmark:** frozen data, pinned versions, same hardware/time budgets, exact-oracle small cases, reproducible Pareto analysis.

## 9. Claim ceiling

This document defines a research target. It does not show that the current evaluator solves extraction accessibility, reproduces MODFA, beats an industry optimizer, predicts EV energy, or produces a safe/homologated cargo configuration. Current code supports event-indexed axis-aligned geometry and static longitudinal two-axle projection only. All physical, energy and operational targets require independently sourced data and validation.
