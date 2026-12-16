---
title: Field Capability Systems Engineering
identifier: FIELD-CAPABILITY-001
version: 0.1
status: research-specification
owner: Symtropy engineering research
parent_issue: https://github.com/Luminous-Dynamics/symtropy/issues/8081
created: 2026-12-16
claim_ceiling: design specification; no physical qualification or market superiority established
---

# FIELD-CAPABILITY-001 — Evidence-qualified human field capability systems

## 1. Purpose

FIELD-CAPABILITY-001 defines a research programme for comparing and developing complete equipment systems for people working, travelling or operating in demanding environments.

The programme is service-first. It evaluates what the complete system enables over a declared mission, population and environmental envelope, including the mass and volume that must be carried, external support, setup, operation, repair, resupply and lifecycle burden.

It is not a new repository or a new general-purpose physics engine. It composes existing Symtropy, Symthaea and Mycelix capabilities and explicitly preserves their authority boundaries.

Application families:
- expedition and outdoor recreation;
- scientific and industrial fieldwork;
- humanitarian response, disaster recovery and remote infrastructure support;
- non-weapon defence-support equipment, including shelter, load carriage, apparel, water, power, medical support, communications support and sustainment.

## 2. Research thesis

Optimize verified capability sustained per total burden while preserving hard safety, fit, environmental and service-quality constraints.

The objective is a vector, not a universal scalar score. A candidate that violates a mandatory requirement is infeasible. Candidates that trade off different non-dominated outcomes remain incomparable unless the mission owner has declared a legitimate preference.

The system boundary must include:
- each user and the team as a whole;
- carried, cached, vehicle-supported and resupplied equipment;
- water, energy, food, consumables, spare parts and waste;
- environmental exposure and transitions;
- mechanical, textile, electrical, fluid and human interfaces;
- adapters, dependencies and common-cause failure domains;
- setup, operation, maintenance, diagnosis, repair, requalification and return-to-service;
- manufacturing, lifecycle and end-of-life burden where supported by evidence.

A cache or support vehicle is not free. Report person-carried burden, external-support burden and total system burden separately. A configuration is not mission-feasible when resources are present somewhere in the system but cannot be accessed by the right person at the required time.

## 3. Existing owners and composition rules

This programme reuses existing owners and must not create duplicate infrastructure.

| Existing owner | What FIELD-CAPABILITY consumes | Boundary |
|---|---|---|
| Symtropy #8059, GAUGE physical-fidelity pilot | Measurement-grounded rigid-body, rope and textile task families where the observable and model domain match | GAUGE validates benchmark tasks, not a complete tent, garment or backpack |
| Symtropy draft PR #8057, first-law audit | Typed energy boundary and validity semantics for power/thermal accounting | No claim of physical conservation from legacy normalized channel imbalance |
| Symtropy #8054, benchmark integrity | Holdout, contamination and adaptive-exposure threat model | No duplicate generic benchmark-integrity system |
| Symtropy #8075, replay determinism | Actual replay/checkpoint determinism boundary for simulation receipts | No unsupported claim of cross-platform bitwise equivalence |
| Symtropy #6321 and #6109, EV carrier serviceability/reference architecture | Phase-separated service and restoration evidence pattern | EV-specific cost/process assumptions do not transfer to field gear |
| Symthaea #14429, safe active epistemology | Decision-relevant experiment selection, exploration and abstention | Discovery does not authorize physical release |
| Mycelix identity/provenance owners | Identity, provenance, custody and evidence references once product/part identity needs are frozen | Do not create a parallel field-equipment trust ledger; signatures do not prove physical truth |

The programme must not move textile, soft-body or material constitutive models into Symtropy core merely because a field-equipment use case exists. Use existing validated models, external tools or separately scoped adapters where justified.

## 4. Paradigm shifts and testable hypotheses

### 4.1 Product specification to delivered service

Measure services in task-relevant functional units:
- shelter: protected occupant-hours within a declared environmental envelope;
- water: independently validated potable litres for a declared source-water and contaminant envelope;
- power: usable load-side watt-hours under a declared load and temperature profile;
- apparel: a vector of material, garment, thermal/moisture, mobility and human outcomes;
- repair: verified service restoration, not only time-to-swap;
- integrated field system: person-days of required capability with explicit carried and external-support burdens.

### 4.2 Individual kit to team and mission system

Evaluate equipment allocation, shared resources, cache placement, resupply, access, spare pools and common-mode failures together. A shared item can reduce carried mass while creating a bottleneck; both effects must be measured.

### 4.3 Durability to recoverability

Record diagnosis, access/disassembly, isolation, repair/replacement, reinstallation, post-maintenance testing and authorized disposition separately. Repair credit requires a passing post-repair verification appropriate to the restored function.

### 4.4 Modularity to qualified interoperability

Every interface, adapter, connector, fastener, seal and shared service has a burden and failure surface. Count adapter mass/volume, assembly time, mating-cycle exposure, inspection burden, configuration error risk and post-repair qualification. Compatibility at a pair of ports is not proof of complete-assembly interoperability.

### 4.5 Static exposure to environmental transitions

Where relevant, test transitions rather than only steady-state points:
- exertion to rest;
- wetting to drying;
- sun to shade;
- hot to cold;
- packed storage to deployment;
- clean source to turbid/contaminated source for water-treatment systems.

### 4.6 Weighted score to evidence-qualified partial ordering

Do not use one aggregate score to allow mass savings to compensate for a failed safety or service-quality gate. Retain incomparable candidates. Unknown mandatory evidence blocks a win.

### 4.7 Information gain to decision value

Prioritize experiments that can change the design decision. A test can provide high entropy reduction but zero expected decision value when all likely outcomes preserve the same choice.

## 5. Functional units and comparison boundaries

Freeze the mission and functional unit before product selection or ranking.

| Domain | Functional unit | Required reported dimensions |
|---|---|---|
| Load carriage | Required mission capability carried by a defined user/population | Complete tare mass, payload, fit envelope, pressure distribution, movement, fatigue, access, packed volume and adjustment range |
| Shelter | Protected occupant-hours under a declared weather profile | Complete packed mass/volume, usable area, setup/egress, ingress, ventilation/condensation, structural response, wear, repair and post-repair verification |
| Water | Validated potable litres for a declared contamination/source-water envelope | Treatment chain, challenge organisms/contaminants, flow, throughput, maintenance, filter life, residuals and safe storage |
| Power | Usable load-side Wh under a declared load/temperature/duty profile | Complete system mass, battery, conversion, wiring, adapters, solar input, losses, thermal protection, charging and safety evidence |
| Apparel | Material and garment performance across a declared activity/environment profile | Thermal/moisture properties, air permeability, wet/dry transition, seam/closure durability, mobility, fit, washing/ageing and human outcomes |
| Integrated system | Person-days of required capability over a defined mission | Carried burden, external support, resupply, stockout, task time, uptime, repair burden, lifecycle burden and failure-state service |

All primary comparisons must use matched:
- mission requirements and functional units;
- environmental profile and transition sequence;
- users/population and load/task profile;
- commercial control revision, size, configuration and accessories;
- test methods, instruments, calibration and conditioning;
- evaluation budget, optimizer information and stopping rules.

Manufacturer-published values are screening references. They are not independent test results.

## 6. First physical pilot: shelter connector / pole-joint coupon

The first tangible prototype should be a component-level shelter connector/pole-joint study. Do not begin with a finished shelter or human field trial.

### 6.1 Pre-test freeze

Before physical execution, freeze:
- load-path and functional requirement;
- connector geometry and exact drawing/revision;
- materials, manufacturing route, tolerances and conditioning;
- exact commercial control SKU, revision and lot;
- test methods and edition;
- measurement-system analysis and calibration references;
- engineering-derived acceptance limits;
- hazard/risk review, qualified facility and responsible technical approval;
- sample identities, randomization, blocks and invalid-run treatment.

### 6.2 Screening responses

Measure separately:
- insertion and removal force;
- retention/pullout;
- bending and shear response;
- cyclic mating/wear and dimensional drift;
- corrosion, moisture and temperature exposure;
- assembly/disassembly time and tool requirements;
- repair time and parts consumed;
- post-repair function and qualification result.

Do not combine unlike responses into a single score.

### 6.3 Experimental design

A blocked randomized two-level full factorial may be used for a small number of justified factors. Include all estimable factorial contrasts. Use blocking for nuisance variables and preserve run order, allocation and deviations.

The earlier 2^3 / 27-specimen schedule is a planning fixture, not an approved protocol or statistically justified sample size. Determine specimen count from the selected endpoint, variance source, minimum important difference, design, expected attrition and confirmation objective.

Screening data and confirmation data must remain separated. Freeze the candidate and control before the confirmation stage.

### 6.4 Progression gates

1. Material and geometry characterization.
2. Connector coupon tests.
3. Subassembly integration and cyclic/environmental tests.
4. Post-repair requalification.
5. Complete shelter test under applicable tent requirements.
6. Field trial only after relevant engineering, safety, ethics and test approvals.

A parallel passive-apparel coupon/panel track may proceed at material-characterization level. ISO 11092 steady-state fabric resistance must not be represented as transient wearer comfort.

## 7. Standards and external benchmark register

Verify exact edition, applicability and local adoption at protocol freeze.

- ISO 5912:2020 — camping tent requirements and test methods. ISO lists the 2020 edition as reviewed and confirmed in 2025.
- ISO 11092:2026 — steady-state thermal and water-vapour resistance for textiles and related materials. Its scope explicitly does not state physiological comfort specifications.
- Relevant textile methods for tensile, tear, abrasion, water penetration and dimensional change; select exact method/edition and specimen conditioning for the product.
- Applicable portable-power safety and transport standards. UL 2743 Edition 3 includes backpacked portable power-pack requirements; that scope does not qualify carrier ergonomics or the complete human-carried system.
- Applicable potable-water purifier/treatment challenge protocols matched to the claimed source-water and contaminant envelope.

Useful public source references:
- ISO 5912:2020: https://www.iso.org/standard/72895.html
- ISO 11092:2026: https://www.iso.org/standard/85998.html
- UL 2743 Edition 3 transition notice: https://www.intertek.com/siteassets/resources/sun/2026/ansi-can-ul-2743-sun-rev-9-24-2025-ed-9-24-2027.pdf

### Commercial controls

For each product category, freeze at least:
1. one specialist/high-performance control;
2. one mainstream commercial control;
3. an industrial/field-support control when the category has a relevant equivalent.

For every control, record exact SKU, size, revision, accessories, condition, firmware, maintenance history, source date and acquisition lot. Directly weigh and inspect acquired units; do not resolve conflicting manufacturer specifications by selecting the most favourable number.

## 8. Benchmark and optimization protocol

### Physical/system target hypotheses

These are initial programme targets, not achieved performance:
- 15% lower complete carried mass for equivalent capability; 25% stretch.
- 10% lower packed volume; 20% stretch.
- 20% lower P90 setup/critical-task time; 30% stretch.
- At least 90% of priority repairs completed within 15 minutes; 95% stretch, with post-repair verification.
- Human performance non-inferior at equivalent capability; improvement is stretch.
- Zero unresolved critical safety hazards.

Report additional measures independently:
- protected occupant-hours per kilogram;
- validated potable litres per kilogram;
- usable load-side Wh per kilogram of complete power system;
- person-days of capability per carried and external-support burden;
- p50/p90/p95 task/restoration time only when the sample design supports those estimates;
- adapter/interface burden and assembly failure rate;
- service survival after declared, tested failure cases;
- lifecycle cost and recoverable material fraction only when the system boundary and evidence are complete.

### Computational comparisons

For each applicable design problem, compare:
- exact enumeration on small instances;
- MILP/CP-SAT;
- random and Sobol baselines;
- DOE/response-surface methods;
- constrained and multiobjective Bayesian optimization methods when the variables/objectives/constraints fit their assumptions.

Match initial designs, information access, objective/constraint calls, wall-clock and compute budget, seeds, hardware, tolerances and stopping rules. Separate the benchmark paper-reproduction lane from the current-release lane. An adapter schema test is not an external benchmark run.

No optimizer or product superiority claim until the actual external benchmark and physical methods have been executed under the frozen protocol.

## 9. Evidence classes and claim ceilings

Each result must identify one of:
- manufacturer/source declaration;
- synthetic fixture;
- model/simulation output;
- measured observation;
- independent test;
- externally certified/qualified evidence;
- unknown / not run / skipped / failed.

Bind evidence to product/configuration revision, mission/environment profile, sample identity, method, instrument/calibration, raw-data digest, transformation recipe, uncertainty, evaluator and decision rule.

Unknown is not zero. Skipped is not passed. Simulation is not measurement. A cryptographic signature establishes an origin/integrity claim under its key model, not the physical truth of the observation.

No physical safety, certification, field reliability or commercial superiority may be inferred from software unit tests or synthetic results.

## 10. Non-goals

- No weapon design or weapon-effectiveness work.
- No human trials without ethics review, informed consent, safety protocol and independent oversight.
- No duplicate general-purpose simulator, optimizer, maintenance ledger, provenance system or product-passport authority.
- No full multi-gigabyte dataset mirror as the first milestone.
- No soft-body/textile mechanics added to Symtropy core solely for this programme.
- No release authority delegated to Symthaea, simulation or a lifecycle-record validator.

## 11. Initial acceptance

- [ ] Programme issue #8081 exists and references existing owners.
- [ ] Versioned programme specification is reviewed.
- [ ] Functional units, system boundaries, evidence classes and non-compensatory gates are explicit.
- [ ] Shelter coupon protocol remains blocked until all pre-test freeze requirements are satisfied.
- [ ] Exact commercial control acquisition requirements are documented.
- [ ] GAUGE and first-law owners are consumed, not duplicated.
- [ ] Reproducibility receipt captures versions, seeds, raw-data digest, calibration, uncertainty, deviations, failures/skips and execution environment.
- [ ] No physical or SOTA superiority claim is made without qualified evidence.


## 12. Child workstreams

The first tangible research articles are separately scoped:
- [SHELTER-JOINT-001](SHELTER_JOINT_001.md) — repairable pole-segment connector/ferrule; component-level coupon study; physical execution blocked pending requirement, control, method, calibration, risk and approval freeze. Parent issue: https://github.com/Luminous-Dynamics/symtropy/issues/8083
- [APPAREL-THERMAL-001](APPAREL_THERMAL_001.md) — reproduce and durability-test passive moisture-responsive ventilation panels; human testing blocked pending ethics and safety approval. Parent issue: https://github.com/Luminous-Dynamics/symtropy/issues/8084

These workstreams share FIELD-CAPABILITY-001's system boundary, evidence classes, non-compensatory gates and benchmark rules. They do not create duplicate physics, materials, repair, lifecycle, provenance or experiment-selection infrastructure.


## 13. Shared control and reproducibility artefacts

- [FIELD-CONTROLS-001](FIELD_CONTROL_REGISTER_001.md) records initial exact-product screening controls and source discrepancies. It is a desk-research register only; acquired specimens must be revision/lot frozen and independently inspected.
- [FIELD-EXPERIMENT-RECEIPT-001](FIELD_EXPERIMENT_RECEIPT_TEMPLATE_001.md) is the reusable run/decision receipt template. It binds methods, instruments, calibration, observations, uncertainty, failures/skips, decision and reproduction data without creating a new evidence ledger.

These artefacts are shared across the shelter and apparel workstreams. They do not replace the relevant Mycelix evidence-custody or Symtropy measurement/experiment owners.


## 14. External optimizer benchmark workstream

- [FIELD-OPT-BENCH-001](FIELD_OPT_BENCH_001.md) defines the matched BOCoDe, ASB, exact/MILP, DOE, constrained-BO and field-specific optimization comparison. It consumes Symthaea SE-OPT #3686, ORSE-14 #14429 and Symtropy ORSE-17 #8055 rather than duplicating them.
- Parent issue: https://github.com/Luminous-Dynamics/symtropy/issues/8085

External benchmark execution is pending. Paper and current-registry snapshots must remain separate; synthetic adapter tests are not benchmark results.
