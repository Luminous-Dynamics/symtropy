# EV Mission Capability Platform — Research & Benchmark Protocol v0.1

**Status:** Research / engineering proposal; not a vehicle specification, approved interface, completed implementation, executed benchmark, or physical qualification.  
**Date:** 2026-11-29  
**Owners / composition:** Symtropy EV programme, Mycelix provenance and identity, Sol-Atlas geometry and spatial provenance.

## 1. Executive thesis

The EV programme should become an **independently verifiable commercial mobility engineering and optimization platform**. The vehicle is one output. The platform's core product is an evidence-bounded answer to:

> Which exact as-built vehicle configuration can complete which customer mission, under which bounded conditions, with what reserves, recovery options, cost, limitations and supporting evidence?

The unit of competition is not nominal range, battery capacity, peak motor power or empty-vehicle efficiency. It is **successfully completed, service-compliant customer work over the operating life of the vehicle and its depot**.

The platform must not replace mature powertrain, vehicle-dynamics, battery, thermal, charging or grid simulators. It should orchestrate them through explicit input/output contracts, configuration identity, common mission definitions, independent checks and measured outcomes.

## 2. Current engineering boundary

The existing work establishes a useful but deliberately bounded foundation:

- **#7950**: deterministic Rust cargo mission and LC-02 design-space kernel; fixed-mission and candidate-relative modes; candidate-specific per-segment longitudinal load maps; static two-axle checks; caller-supplied battery-terminal energy-channel bounds; deterministic manifests and digests.
- **#7986**: separates capacity-frontier studies from fixed absolute-load customer-mission tournaments.
- **#7987**: segment-specific cargo placements and static axle evaluation. This remains longitudinal / two-axle screening.
- **#7985**: bounded, evidence-backed uncertainty for robust LC-02 package envelopes; nominal and robust frontiers remain distinct.
- **#7984 / #7983**: pinned T3CO 2.1.2 reference and South African economic comparison protocol; T3CO/FASTSim execution remains a separate, not-yet-run baseline lane.
- **#7892 / #7946**: LC-02 package / mass ledger and Luminous Body Interface (LBI) conversion contract.
- **#7955**: refrigeration and cargo thermal architecture.
- **#7970 / #7971**: South African duty-cycle data admission and schema; no representative local fleet population is claimed yet.
- **#2137 / #2115 / #2116 / #2139**: charging resilience, charging queues, SOC-dependent acceptance and minimum depot connection capacity.
- **#6803 / #6809**: time-coupled resource reserve checks and chronological recovery/repeated-shock evaluation.
- **#7240**: forecast calibration under deployment shift.
- **Mycelix / Sol-Atlas**: reuse component identity, service provenance, configuration trust and spatial datum/geometry lineage.

Do not build a second general uncertainty engine, covariance model, charging queue, depot scheduler, TCO optimizer, CAD kernel, vehicle-dynamics solver, telemetry store or provenance ledger.

## 3. Paradigm shifts

### 3.1 From vehicle specifications to mission contracts

A mission is a versioned service contract, not just a drive cycle. It includes the shared customer cargo manifest, absolute payload by route segment, load/unload events, stops, deadlines, temperature obligations, grade, speed/stop/dwell, weather and return requirements.

Two candidate vehicles receive the same absolute customer work in a matched tournament. Candidate-specific loading maps can differ because geometry differs, but cargo mass, delivery sequence and service obligation do not. A vehicle that cannot carry the required load fails that mission; the evaluator must not silently reduce the manifest.

Keep two distinct experiments:
1. **Capacity frontier:** what each candidate can carry across its own feasible envelope.
2. **Fixed-load mission tournament:** whether each candidate can perform the exact same customer work.

Never compare candidate-relative Wh/tonne-km results as though they were fixed-load matched missions.

### 3.2 From nominal feasibility to a qualified capability envelope

A mission capability claim binds:

`exact as-built configuration × mission contract × operating envelope × condition state × evidence set`

to a scoped disposition. It must not transfer automatically to a different pack, body, tyre, firmware, refrigeration unit, cargo layout, maintenance condition or route family.

The platform should expose separate outcomes:
- `QUALIFIED_FOR_DECLARED_ENVELOPE`
- `CONDITIONAL`
- `FAILED`
- `INDETERMINATE`
- `STALE_REQUALIFICATION_REQUIRED`
- `NOT_EVALUABLE`

The capability claim and change-impact/invalidation contract are tracked in [#8007](https://github.com/Luminous-Dynamics/symtropy/issues/8007). It is an internal engineering claim, not statutory certification, homologation, roadworthiness approval or dispatch authority.

### 3.3 From one cargo centroid to event-indexed spatial cargo state

A route's cargo state changes at every delivery. The same manifest must be placed differently in different vehicle bodies and can have asymmetric or high-stacked loads. The engineering data contract must represent item identity, mass, dimensions, pose, x/y/z centre of mass, datum transforms, support surfaces and per-segment placement state.

Keep four things separate:
1. vehicle-independent customer manifest;
2. candidate-specific 3D loading map;
3. independently supported restraint plan;
4. vehicle load-state evaluation and handoff to qualified structural, suspension, tyre and dynamics models.

The 3D extension and restraint-evidence boundary are tracked in [#8008](https://github.com/Luminous-Dynamics/symtropy/issues/8008). Geometry and static moments do not establish wheel loads, restraint sufficiency, braking, handling, rollover, crashworthiness or structural safety.

### 3.4 From range reserve to chronological mission viability and recoverability

A vehicle that reaches its destination after consuming its safe reserve has not necessarily completed a viable commercial mission. Evaluate the entire trajectory, not only departure and arrival snapshots.

Keep independent resources and obligations separate:
- traction energy and battery power;
- thermal and cold-chain reserve;
- cabin and body auxiliary loads;
- time / deadline slack;
- axle and loading margins;
- charging access, queue and acceptance;
- recovery options before the next committed mission.

An independent reserve on one asset cannot cover another asset's shortage. A charger or feeder outage must be an explicit scenario. A mission that cannot be completed with the required reserve must be blocked or explicitly escalated, not assigned a flattering score.

Compose #6803 / #6809 and #2137 / #2115 / #2116. Do not create another reserve or charging simulator.

### 3.5 From vehicle-only design to vehicle–body–depot–grid co-design

Optimize the minimum system cost that still delivers the required service:
- vehicle and battery;
- body, refrigeration, PTO and other auxiliary loads;
- charger ports and charge acceptance;
- schedule, dwell and queue;
- site connection, demand charge and time-of-use energy;
- stationary storage, if justified;
- degradation, maintenance and downtime;
- missed delivery cost and recovery resources.

A site kW-cap screen is not a distribution engineering study. Export the time-resolved PCC/site load trace and scenario envelope to a qualified distribution model or utility study. Reuse NLR EVI-DiST / OpenDSS / utility engineering rather than rebuilding feeder, transformer thermal, protection and voltage analysis. EVI-LOCATE is a useful external site-layout / utility-asset comparator.

### 3.6 From refrigeration load to cold-chain service

Refrigeration is a mission subsystem, not an accessory. Model and meter its energy separately. The thermal state must include cargo/product temperature, spatial uniformity, door-open events, dwell, solar/ambient load, insulation, thermal bridges, compressor performance, defrost and PCM state of charge / exhaustion.

Compare active refrigeration, variable-speed systems, depot pre-cooling, PCM/eutectic storage and hybrid buffering under identical cargo, routes and ambient conditions. Optimize compliant cargo tonne-hours and delivered customer quality, not compressor kW alone.

A 2026 experimental small electric freight-vehicle study reported material payload, ambient-temperature and refrigeration effects under its own test protocol. These are reasons to measure those variables, not transferable LC-02 multipliers or predictions for South African routes. See Lee et al., *Applied Thermal Engineering* (May 2026), DOI [10.1016/j.applthermaleng.2026.130648](https://doi.org/10.1016/j.applthermaleng.2026.130648).

### 3.7 From passive data collection to decision-directed evidence acquisition

Do not instrument or test everything indiscriminately. Rank the next measurement, simulation, teardown, route trial or physical test by its expected ability to change an engineering decision, against its cost, delay and risk.

For example, if rear axle margin binds all LC-02 candidates, a better battery chemistry simulation has low immediate decision value. A calibrated cargo-bay mass/CG measurement may be more valuable. If cold-chain service binds, instrumented door/temperature/energy traces may dominate additional traction-cycle testing.

Keep EVSI / value-of-information policy separate from physical truth: a valuable test is not automatically a valid test, and an informative measurement does not itself prove safety.

## 4. Industry and state-of-the-art comparison

The competitive strategy is integration and assurance, not claiming that one Rust crate replaces mature engineering software.

| Domain | Serious existing comparator | What it already does well | Luminous differentiation opportunity |
|---|---|---|---|
| Commercial TCO | NLR T3CO 2.1.2 | Lifecycle costs, vocation/duty-cycle variation, charge/fuel dwell, payload-capacity opportunity cost, downtime, technology comparison | South African ZAR costs and measured service outcome; preserve T3CO as external baseline |
| Powertrain / energy | FASTSim; AVL CRUISE M; Simcenter Amesim; MATLAB/Simulink | Vehicle/powertrain performance, electro-thermal models, component and control modelling, calibration and simulation | Mission/manifest adapter, exact configuration joins, independent model comparison, evidence-bounded deployment claims |
| Real-world duty cycles | NLR Fleet DNA; DriveCAT | Fleet data and vocational / certification drive cycles | South African fleet/route evidence with consent, POPIA safeguards, vehicle-day and route holdouts |
| Depot / grid | NLR EVI-DiST; EVI-LOCATE; OpenDSS; utility models | Charger site planning, feeder / secondary analysis, transformer thermal loading, voltage and grid integration | Mission-service-driven minimum depot capacity and exportable, metered PCC traces |
| Refrigeration | Commercial transport-refrigeration suppliers and specialist thermal solvers | Thermal plant, insulation, refrigeration controls and cold-chain engineering | Matched battery-terminal energy, cargo-temperature compliance, PCM depletion and mission economics |
| Vehicle packaging / dynamics | OEM CAD/CAE, AVL, Siemens, MathWorks and specialist multibody tools | Geometry, crash/structural, suspension, tyre, braking and dynamic simulation | Evidence-qualified interfaces and exact load-state handoffs; do not replace qualified CAE |
| Charging interoperability | ISO 15118-20 ecosystem and EVSE test labs | Protocol and electrical interoperability | Failure/recovery testing and separate proof of delivered energy / grid service |
| Configuration / provenance | OEM PLM, service and cybersecurity processes | Product revision, service history, software and configuration management | Cross-domain claim dependency, as-built mission capability and independently replayable receipts |

NLR's T3CO explicitly accounts for vehicle acquisition, maintenance, charging/fuel, driving, charging/fueling dwell, payload-capacity impacts and downtime. It is a strong comparator to reuse, not a weak straw-man baseline: https://www.nlr.gov/transportation/t3co.

NLR Fleet DNA's published delivery-van subset includes 974 driving days from 94 U.S. vehicles. It is useful as an external comparator, but is not representative South African fleet evidence: https://www.nlr.gov/transportation/fleettest-fleet-dna.

NLR EVI-DiST addresses feeder-to-secondary grid impacts, including service-transformer loading / hot-spot temperature / degradation and voltage profiles. EVI-LOCATE supports charging site planning and utility asset context. Reuse these capabilities and their relevant interfaces: https://www.nlr.gov/transportation/electric-vehicle-infrastructure-distribution-system-integration-tool and https://evi-locate.nrel.gov/.

AVL CRUISE M provides multi-domain vehicle and battery modelling, including electrochemical, electrical, thermal and mechanical battery coupling: https://www.avl.com/en/simulation-solutions/simulation-software/avl-cruise-m.

### 4.1 What we should not claim

Do not claim:
- that Symtropy replaces T3CO, FASTSim, AVL, Simcenter, Simulink, OpenDSS or OEM CAE;
- that a fixed-mission result predicts energy unless the energy channels come from a qualified predictor or physical meter;
- that a grid power-cap screen proves interconnection, transformer thermal life, voltage, protection or export approval;
- that ISO 15118 support means electrical safety, bidirectional operation or actual grid-service delivery;
- that a protocol/schema pass is a physical vehicle result;
- that a model fit on one fleet/route generalizes to a new fleet, route, season or vehicle without held-out evidence.

The strongest moat is a reproducible chain from customer work through vehicle configuration, model and physical evidence, operating outcomes, service history and the next design decision.

## 5. Benchmark suite

These benchmarks should share mission/configuration fixtures and evidence policy. They are complementary scoreboards, not competing frameworks.

### EV-MISSION — matched commercial work

**Primary unit:** completed, on-time, service-compliant payload tonne-kilometres, with every failed, late, aborted, rejected or temperature-noncompliant delivery retained in the denominator.

Report:
- mission and delivery success rates, with confidence intervals only from a justified sampling design;
- exact payload mass by segment and route;
- on-time performance and stop completion;
- payload tonne-km, empty return km and work completed;
- energy by independent battery-terminal channel;
- reserve margin at every segment and at the next required departure.

Run a fixed-load tournament with identical manifest and route sequence. A candidate unable to carry a declared segment fails that mission. Keep the separate capacity frontier.

### EV-ROBUST — bounded feasibility and reserve integrity

**Primary unit:** false-feasible decisions over a frozen adversarial corpus and independently justified uncertainty support.

Report:
- false ROBUST_FEASIBLE / false-safe count;
- indeterminate and abstention correctness;
- separate GVM, front/rear axle, tyre, energy, temperature, charging and time margins;
- sensitivity to each admitted input;
- nominal capability lost when robust limits are enforced;
- independent replay and input-support coverage.

Software qualification target: zero false robust-feasible outputs in the preregistered known-truth/adversarial suite; 100/100 deterministic input/candidate/scenario-order permutations; 100% required evidence joins. These are software targets, not a probability of real-world safety.

Bounded intervals or coherent scenarios are not probability distributions. Never infer confidence or fleet reliability from scenario counts.

### EV-T3CO — lifecycle economics

**Primary unit:** ZAR per successful service-compliant delivery and ZAR per compliant payload tonne-km.

Include:
- acquisition, finance, insurance and residual value;
- body and conversion capex;
- energy, demand charges, fixed charges, taxes and VAT boundary;
- charging dwell and queue opportunity cost;
- payload opportunity cost and utilization;
- maintenance, repair, component replacement, battery degradation and downtime;
- refrigeration / auxiliary energy;
- failed deliveries, substitution vehicles and recovery costs;
- depot equipment, storage, grid upgrade and service connection costs.

Run separate reference lanes:
1. T3CO 2.1.2 without optional FASTSim;
2. T3CO 2.1.2 with its pinned FASTSim-compatible environment;
3. fixed candidate comparisons;
4. optimizer comparisons under equal objectives, constraints, budgets and seeds.

Retain exact source revision, environment lock, inputs and outputs. T3CO/FASTSim execution is currently not claimed.

### EV-DEPOT — fleet service and grid capacity

**Primary unit:** minimum connection / import capacity that satisfies the declared vehicle departure and delivery service contract under the stated contingency set.

Report:
- minimum feasible PCC kW and first infeasible bracket;
- departures met/missed and unserved battery-side kWh;
- p50 / p95 / p99 queue delay;
- charging-port and SOC acceptance bottlenecks;
- site import profile, energy, losses and tariff components;
- stationary storage energy/power, throughput, degradation assumptions and lifecycle cost;
- outage/derating scenarios and recovery before the next mission.

Compare FCFS, earliest-departure-first, coordinated schedules and analytical lower bounds on exactly identical jobs and events. Pass fleet load profiles to EVI-DiST / utility models for feeder, transformer, voltage and protection review.

### EV-THERMAL — cargo compliance and energy

**Primary unit:** compliant cargo tonne-hours per battery-terminal kWh and ZAR per compliant delivery.

Report:
- distributed cargo/product temperature and uniformity;
- degree-minutes and duration outside the declared product envelope;
- door-open events, dwell, loading pattern and final-stop reserve;
- refrigeration, fans, defrost, pumps and standby energy separately;
- PCM charge state, depletion, cycle ageing and depot recharge;
- payload and volume lost to thermal equipment;
- rejected / spoiled cargo only where independently measured.

Zero temperature violations in deterministic negative controls is a software requirement. A ≥99% compliant field-service target is a long-term hypothesis and requires a justified sampling frame, confidence bounds and retention of every failure. A ≥10% energy reduction is only a stretch hypothesis after a measured matched baseline.

### EV-LOAD — spatial payload and body integrity

**Primary unit:** exact mass conservation and evidence-complete load state at every segment.

Report:
- 3D cargo placement and datum identity;
- centre of mass and separate longitudinal/lateral/vertical moments;
- exact segment mass reconciliation;
- support and restraint evidence status;
- load transfer to qualified axle/wheel, suspension, structural and dynamics models;
- configuration-specific body mount, anchor and interface evidence.

Do not report wheel-load, dynamic, braking, rollover, structural or cargo-securement compliance from geometry-only calculations.

### EV-INTEROP — charging and body interfaces

Separate:
- protocol conformance;
- EVCC/SECC authentication and authorization;
- interrupted session, timeout and communication-loss recovery;
- connector, isolation, protection and electrical safety;
- energy metrology and session accounting;
- actual bidirectional energy transfer;
- approved grid export or grid-service delivery.

ISO 15118-20:2022/Amd 1:2026 was published in July 2026 and adds AC DER service, MCS service and an improved security concept. Applicability must be checked by vehicle class and service; the amendment applies to the 2022 base standard: https://www.iso.org/standard/87920.html.

### EV-REPAIR — return-to-service economics

Report:
- diagnostic time, repair time and total time out of service;
- cost in ZAR per repair and per successful return to service;
- spare part availability / lead time;
- first-pass repair success and repeat fault rate;
- body removal / reinstallation time and post-installation inspection;
- battery isolation, safe service and re-commissioning evidence;
- configuration and maintenance history integrity.

## 6. How to compare with SOTA fairly

Every tournament must preregister:
- exact mission, configuration and environmental envelope;
- input source and evidence tier;
- objective, hard constraints and excluded costs;
- candidate set and baseline versions;
- optimizer / model compute, time and information budget;
- measurement plane and energy boundaries;
- training, calibration, validation and blind holdout partitions;
- scoring script, independent oracle and negative controls;
- statistical unit and uncertainty method;
- claim ceiling.

Use paired comparisons on the same mission cohort and conditions. Hold out whole vehicle-days, routes, depots, vehicle configurations and operating seasons. Do not randomly split adjacent telemetry rows, which leaks near-identical conditions into train and test.

Use separate leaderboards for:
1. prediction accuracy;
2. optimizer solution quality and compute;
3. hard-constraint integrity / false-feasible outcomes;
4. economic service outcomes;
5. transfer to new routes, fleets and conditions.

Prediction metrics should include MAE, RMSE, bias and tail error for energy and duration, plus interval coverage where calibrated. Optimizer metrics should include feasible solution count, constraint violations, Pareto hypervolume / epsilon indicators under the same objective scaling, wall time and compute budget. Reliability metrics should include false-safe, missed-feasible, abstention and calibrated interval coverage. Economics must use paired ZAR per successful delivery—not simulated cost per kilometre alone.

## 7. Research targets versus achieved results

The following are proposed promotion targets, not current results:

| Dimension | Research target | Evidence required before claiming success |
|---|---|---|
| Software known-truth | 100% negative-control detection; zero false robust-feasible in sealed corpus | Independent oracle, frozen corpus, exact-head CI and reproducible receipt |
| Determinism | 100/100 canonical permutation replays | Same binary/input/schema and independent digest verification |
| Evidence | 100% mandatory evidence/configuration joins for promoted claims | Exact as-built identities, source and calibration provenance |
| Energy prediction | ≥10% lower held-out error than strongest admitted baseline as a stretch target | Paired held-out vehicle-day/route data, same sensor boundary and calibrated competitors |
| Energy efficiency | ≥10% lower battery-terminal Wh per payload tonne-km on a declared fixed mission | Matched mass/route/conditions, independent meters, uncertainty budget |
| Economics | ≥10% lower ZAR per successful delivery as a stretch target | Full lifecycle cost boundary, actual tariff/finance/maintenance/downtime and paired duty |
| Mission service | ≥99% long-term on-time completion target | Adequate representative cohort, confidence bounds, every failed mission retained |
| Thermal service | No deterministic adversarial violations; field compliance target set only after baseline | Multi-point calibrated product simulants, full door/dwell/ambient test |
| Depot | Minimum verified connection size for declared service, zero unserved critical departures in admitted scenarios | Metered schedules, actual charge curves, EVI-DiST / utility model and outage evidence |
| Transfer | Performance retained on new vehicle, route, depot and season | Locked external holdouts and documented domain-shift evaluation |
| Repairability | Lower return-to-service cost/time | Repeated measured repairs and comparable incumbent records |

Do not publish the 10% or 99% targets as achieved or expected until adequate measured baselines and uncertainty are available.

## 8. South African mission data and competitor programme

The U.S. Fleet DNA / DriveCAT data are useful external comparators, not substitutes for locally measured South African operations. The South African data programme should seek consented fleet-owner and telematics-provider partnerships.

The admitted unit should be a vehicle-day / mission with:
- exact chassis/body/pack/software/tyre identity;
- timestamp synchronization and sensor calibration;
- route geometry and grade provenance;
- segment payload and delivery/unload events;
- ambient/solar conditions;
- traction, HVAC, refrigeration, PTO and body loads;
- charging session, tariff, PCC meter and depot event;
- downtime, repair and service outcome.

Apply POPIA / contractual rights checks, raw-location minimization, restricted raw telemetry and aggregate-only publication where required. Split evaluation by whole vehicle-day, route, vehicle/configuration and depot; preserve a source-to-normalized-data lineage.

Use the current competitor ledger (#7953) to select exact South African panel-van and bakkie variants. Record OEM local specification, homologated GVM / axle limits, battery/body/trim, payload definition, drive-cycle label, dealer quote and date separately. Resolve source discrepancies by obtaining exact variant documentation and physical measurement; do not select whichever range figure is most flattering.

## 9. Regulation, standards and industrialization

South African NRCS guidance requires a Letter of Authority for vehicles imported or registered as built/manufactured/modified, and expressly includes goods vehicles such as vans and trucks. Incorporate classification and approval strategy before architecture freeze, not after prototype completion: https://www.gov.za/services/register-motor-vehicle/letter-authority-respect-motor-vehicle.

The design lifecycle should include:

`Mission requirements → vehicle class / approval strategy → architecture → package and body interfaces → prototype → conformity evidence → NRCS LOA / applicable approvals → production`

Standards work must distinguish normative standard text from summaries and drafts. ISO 15118-20 amendment conformance is not the same as electrical safety, EMC, metrology, grid interconnection or actual V2G service. For body conversions, exact chassis/body combination approval evidence must not transfer to unreviewed modifications. Software update and vehicle cybersecurity lifecycle obligations should be checked against applicable editions and vehicle category.

## 10. Physical evidence plan before prototype ordering

Before committing to a prototype, freeze:
- exact competitor and LC-02 configuration identity;
- route, manifest, stop/unload sequence and matched mission definition;
- weighing procedure for total mass and axle loads; determine whether separate wheel scales are required for the question;
- battery-terminal DC energy / power metering;
- independent charger-side and site/PCC energy metering;
- separate HVAC, refrigeration, PTO and body auxiliary channels;
- cargo-temperature arrays / product simulants and door-event logging;
- ambient, solar, pack and thermal-system measurements;
- GNSS / time synchronization and route-grade source;
- tyre size/rating/pressure, calibration and inspection records;
- instrument accuracy, uncertainty budget, traceability and calibration validity;
- repeated test order / counterbalancing, ambient bands and blind holdouts;
- safety review, authorized facility, applicable approval pathway and stop conditions.

An energy ledger should reconcile each physical plane separately: site import → EVSE input → battery-terminal energy → traction / cabin / thermal / body channels, with conversion losses and meter uncertainties. A valid SHA-256 digest proves byte identity, not measurement truth.

## 11. Execution sequence

### P0 — Continue existing core, no waiting for runners
1. Preserve #7950 fixed-mission semantics and current v0.3 segment loading map.
2. Complete the #7985 uncertainty composition; never promote nominal-only data to robust feasibility.
3. Preserve #7986 matched mission versus capacity distinction.
4. Use #8008 to define 3D spatial cargo-state and restraint-evidence contracts without inflating static two-axle claims.
5. Use #8007 to define machine-readable mission capability claims and scope-aware invalidation.

### P1 — Model integration and external baselines
6. Finish T3CO source/dependency reproduction; execute separate T3CO-only and T3CO+FASTSim environments.
7. Build a Rust-side normalized result adapter; Python stays isolated to the pinned external baseline and is not production code.
8. Keep T3CO fixed-candidate and optimizer lanes distinct; compare same objective and constraints.
9. Export depot PCC profiles to EVI-DiST / utility modelling; retain #2139 as fleet/departure service optimizer.
10. Exercise #7971 against authorized sample records before calling the South African data-admission pipeline tested.

### P1 — Instrumented demonstrators
11. Instrument one fixed-load urban delivery and one longer/hotter or temperature-controlled mission.
12. Compare conventional refrigeration, variable-speed, pre-cooling and PCM/hybrid options with matched load and door schedule.
13. Reconcile energy at every meter plane; report unsuccessful/late/temperature-failed missions.
14. Run repeated maintenance / component replacement tests and preserve configuration invalidation evidence.

### P2 — Customer and partner validation
15. Secure a fleet/operator partner, local converter and charging/depot partner.
16. Run shadow evaluation with no automatic dispatch authority.
17. Compare cost and service against the incumbent vehicle and the best locally obtainable BEV competitor.
18. Publish a reproducible, externally reviewable evidence dossier with all nonclaims and adverse results included.

## 12. Promotion gates and nonclaims

A result may move through these evidence states only when each gate is met:

- **Research contract:** written specification and scoped model assumptions.
- **Implemented:** code/schema/fixtures exist.
- **Locally verified:** exact local toolchain and tests pass.
- **CI verified:** exact commit and all required jobs pass; skipped/queued/cancelled is not a pass.
- **Model verified:** independent known-answer / numerical comparison passes.
- **Calibrated:** model parameters and discrepancy bounded by admitted measurement data.
- **Physically validated:** instrumented, repeatable tests on the identified article.
- **Field validated:** holdout real-world mission cohort with measured service/economic outcomes.
- **Regulatory / production approved:** competent authorities and qualified engineers complete applicable approval processes.

No earlier evidence state implies a later one.

The programme must never claim range, payload, axle/wheel, thermal compliance, safe handling, structural integrity, charging interoperability, grid services, reliability, cost advantage, homologation or production readiness beyond what the exact configuration and evidence support.

---

## External reference register

- NLR T3CO: https://www.nlr.gov/transportation/t3co
- NLR Fleet DNA: https://www.nlr.gov/transportation/fleettest-fleet-dna
- NLR DriveCAT: https://www.nlr.gov/transportation/drive-cycle-tool
- NLR EVI-DiST: https://www.nlr.gov/transportation/electric-vehicle-infrastructure-distribution-system-integration-tool
- NLR EVI-LOCATE: https://evi-locate.nrel.gov/
- AVL CRUISE M: https://www.avl.com/en/simulation-solutions/simulation-software/avl-cruise-m
- ISO 15118-20:2022/Amd 1:2026: https://www.iso.org/standard/87920.html
- South African NRCS Letter of Authority: https://www.gov.za/services/register-motor-vehicle/letter-authority-respect-motor-vehicle
- Lee et al. (2026), *Applied Thermal Engineering*, DOI: https://doi.org/10.1016/j.applthermaleng.2026.130648

**Document status:** research protocol only. No Rust execution, T3CO/FASTSim execution, physical measurement, independent vehicle qualification, homologation, fleet result or SOTA advantage is claimed by this document.
