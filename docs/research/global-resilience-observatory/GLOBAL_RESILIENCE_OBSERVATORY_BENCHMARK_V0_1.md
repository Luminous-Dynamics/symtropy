---
title: Global Resilience Observatory Benchmark
version: 0.1
status: research-proposal
scope: climate and multi-hazard resilience, critical infrastructure, institutional continuity, site selection, robust decisions, adaptation outcomes
owner: research/resilience/simulation
evidence_class: proposal_and_benchmark_contract
related:
  - ../../canon/PLANETARY_CLIMATE_ADAPTATION_AND_ECOLOGICAL_COORDINATION_CONTRACT_V0_1.md
  - ../../tech/REGIONAL_PLANETARY_CIVILIZATION_SIMULATION_ARCHITECTURE_V0_1.md
  - ../tech/EMERGENCY_COORDINATION_EVACUATION_AND_RECOVERY_RUNTIME_V0_1.md
  - ../civbench-jhb-water/localization_observability.v0.1.md
  - ../water-observability/WATER_PLATFORM_2026_SOTA_GAP_AND_BENCHMARK_MATRIX_V0_1.md
---

# Global Resilience Observatory Benchmark (GRO-Bench) V0.1

**Status:** Research proposal and benchmark contract; no empirical performance claim.  
**Purpose:** Evaluate whether a place, infrastructure network, community, or institution can preserve essential functions and adapt under uncertain, interacting disruptions.  
**Initial decision use:** Luminous Foundation institutional geography and continuity planning.  
**Initial research use:** Reusable open benchmark for climate-to-service-to-decision evaluation.

## 0. Executive thesis

Climate-risk maps, country indices, climate projections, infrastructure models, and emergency plans answer different questions. They are useful inputs, but none alone establishes that a proposed site or institution can continue to function through compound disruption.

GRO-Bench evaluates the complete evidence-to-outcome chain:

`source observations -> hazard/model set -> exposure and dependencies -> service impacts -> candidate actions -> constrained decisions -> intervention -> observed outcome -> independent verification`

The benchmark is not a new climate model and must not claim to outperform Earth-system models at climate prediction. It evaluates the quality, robustness, traceability, and realized effectiveness of decisions made using climate and infrastructure evidence.

**Core hypothesis:** A system that exposes observability limits, structural model disagreement, service dependencies, distributional impacts, and post-intervention outcomes will support more defensible resilience decisions than a static risk score or a single expected-loss optimization, under matched information and resource budgets.

This hypothesis must be tested against strong baselines. It is not an achieved result.

## 1. Design principles and paradigm shifts

1. **Country ranking -> site- and function-specific assessment.** A country score is a screening prior, not a property-level decision. Evaluate exact sites, watersheds, infrastructure catchments, and institutional dependencies.
2. **Single forecast -> explicit plausible model set.** Preserve scenario, model, parameter, observation, and socioeconomic uncertainty separately. Never hide sign reversals or multimodal outcomes behind an ensemble mean.
3. **Hazard-by-hazard -> compound and cascading failure.** Model dependencies and feedbacks among water, energy, food, health, communications, transport, ecology, finance, and governance.
4. **Risk score -> essential-function continuity.** Measure which services remain available, to whom, at what quality, for how long, and with what recovery burden.
5. **Passive assessment -> value-of-information and active observability.** Determine which missing observations or field inspections could change the decision. Recommend sensing only where it is safe, feasible, and decision-relevant.
6. **Expected-value optimization -> robust, constrained decisions.** Report expected loss, worst-case loss, tail risk, per-model regret, model-weight sensitivity, and feasibility under hard constraints.
7. **Recovery to baseline -> adaptation and transformation.** A return to the prior state is not always possible or desirable. Track adaptation, restoration, transformation, maladaptation, and irreversible loss separately.
8. **Institutional survival -> equitable human and ecological flourishing.** Aggregate economic output cannot compensate for failure of water, health, shelter, access, agency, or ecological functions.
9. **One digital twin -> separated physical and evidence twins.** Physical simulation owns its physical state; an independent evidence layer owns provenance, uncertainty, permissions, qualification, and claim limits. Disagreement widens uncertainty or triggers abstention; it does not silently overwrite either side.
10. **Static plan -> continuously reviewable continuity contract.** Plans have owners, triggers, expiry/review dates, alternate modes, resource requirements, drills, and evidence of execution.
11. **Resilience score -> robust viability envelope.** Determine whether one non-anticipative policy can preserve essential service, rights, ecological and authority constraints across the declared model and disturbance sets over time. Report viability and the additional resources needed to restore it; use costs and regret only after feasibility is established.
12. **Fixed objective function -> governed objective regimes.** Some public priorities and development goals may legitimately evolve over decades, but essential rights, minimum service floors and protected ecological limits are non-compensable constraints. Version every revisable objective regime with its legitimate decision authority, effective date, rationale and impact analysis. Never let an optimizer or AI silently redefine success after observing outcomes.
13. **Indicator catalog -> operational measurement contract.** Every indicator must bind to a defined system boundary, owner, source and freshness, uncertainty, time-bound target, decision trigger, required lead time, legitimate action and post-action outcome. A metric that cannot change a decision before harm, or cannot be tied to a verified outcome, is descriptive context—not evidence that resilience improved. Benchmark false/missed triggers, trigger lead time, response completion and outcome attribution as well as indicator values.

## 2. Scope and non-goals

### In scope

- Climate hazards and climate-conditioned geophysical hazards.
- Compound events and cascading service failures.
- Water, energy, food, health, shelter, transport, communications, ecological and institutional functions.
- Site suitability and distributed institutional geography.
- Adaptation portfolios and intervention sequencing.
- Human distributional impacts, accessibility, rights, and ecological externalities.
- Continuity, recovery, adaptation, and verified outcomes.
- Reproducible evidence, provenance, uncertainty and audit.

### Out of scope for V0.1

- Replacing CMIP, CORDEX, national meteorological services, operational weather forecasting, or hydrological authorities.
- Producing parcel-level engineering certification from coarse climate grids.
- Claiming a site is “safe for 100 years.”
- Treating synthetic scenarios as observed events or field validation.
- Reducing social or ecological outcomes to one universal utility function.
- Autonomous execution of high-consequence interventions.

## 3. System boundaries and ownership

| Concern | Primary owner | GRO-Bench role |
|---|---|---|
| Spatial geometry, terrain, hydrology, exposure, sensor provenance | Sol-Atlas / spatial evidence owner | Consume versioned spatial evidence and expose coverage limits |
| Deterministic physical and network simulation | Symtropy | Execute registered scenarios, constraints, interventions and replay |
| Identity, authority, consent, provenance and governance | Mycelix | Bind who may observe, decide, approve, execute and contest |
| Forecast interpretation, hypothesis generation and planning support | Symthaea | Propose analyses and candidate actions; never self-authorize mutation |
| Physical inspection, sensing, repair and response | Robotics / field partners | Supply calibrated observations and independently verified action receipts |
| Institutional location and continuity decisions | Luminous Foundation (if established) | Use benchmark outputs as decision support, not as automatic site approval |

No component may claim more than its evidence supports. A simulated result is not a measurement; a model forecast is not an observation; a consensus is not truth; a completed work order is not proof of service restoration.

## 4. Evidence and data architecture

### 4.1 Evidence classes

Every input and result must carry one of these explicit classes:

- `observed_field`: measured by an identified instrument or documented field process.
- `observed_remote`: satellite or remote-sensing observation with product and processing provenance.
- `reanalysis`: model-assimilated reconstruction, not a direct observation.
- `climate_projection`: conditional model output under a specified scenario.
- `derived`: deterministic transformation of identified inputs.
- `modelled`: simulation output under a registered model/configuration.
- `synthetic`: generated fixture used for contract and stress testing.
- `expert_judgement`: structured qualitative assessment with author, method and date.
- `unknown`, `withheld`, `not_measured`, `not_applicable`: explicit missingness states; never coerce to zero.

### 4.2 Core public data sources

Initial data sources to integrate, subject to licensing, spatial coverage, version and quality review:

- Copernicus Climate Data Store: CMIP6 and CORDEX projections, plus ERA5/ERA5-Land reanalysis.
- IPCC Interactive Atlas / C3S Atlas products for standardized climate-impact indicators.
- National authoritative products: MeteoSwiss Climate CH2025; Norway's 2025 climate assessment and national hazard services; Finland's National Climate Change Adaptation Plan 2030 and Finnish Meteorological Institute products.
- Public hydrology, elevation, land-cover, soil, wildfire, flood, transport, energy and population datasets from authoritative national or regional custodians.
- ND-GAIN, INFORM Risk and other country-level indices as coarse screening comparators only.
- Utility- and municipality-supplied network topology, asset condition, service-level, outage, maintenance and repair evidence where permissions allow.

Reanalysis is not a future projection. Climate projections are conditional, not forecasts of one inevitable future. Downscaling adds useful local detail but does not eliminate structural uncertainty or justify false precision. Preserve source model identity and ensemble spread.

### 4.3 Mandatory provenance record

Every result must bind:

- source URI, publisher, product/version and retrieval timestamp;
- licence and permitted-use classification;
- spatial/temporal coverage, coordinate reference system and resolution;
- variable definitions, units, aggregation and transformations;
- quality flags, missingness and known limitations;
- source checksum or immutable digest where available;
- model structure/configuration digest;
- calibration, validation and held-out dataset identities;
- evaluator version, scenario seed and compute budget;
- evidence class and claim ceiling.

A digest proves identity of bytes only when the bytes and verification procedure are available; it does not prove source truth or instrument calibration.

### 4.4 Manifest semantic validation

The JSON Schema defines document shape; it does not establish cross-field truth or claim eligibility. Apply the companion semantic contract and test vectors:

- `GRO_MANIFEST_SEMANTIC_VALIDATION_V0_1.md`
- `GRO_MANIFEST_SEMANTIC_VALIDATION_CASES_V0_1.json`

Structural validation and semantic validation are separate gates. In particular, enforce claim-ceiling monotonicity, geometry provenance, checksum declaration, evidence-reference integrity, evidence-class compatibility, weighting/probability semantics, model-feasibility receipts and independent field/outcome requirements. A schema-valid manifest with semantic errors is not decision-eligible. The v0.1 semantic validator deliberately rejects decision-level expected-loss and CVaR claims, all-model/conditional admissibility claims, and field-validation/outcome-demonstration claims: v0.1 lacks the typed decision-specific probability basis, per-model feasibility matrix, calibration/field protocol and counterfactual/follow-up records needed to substantiate them. These claims require a reviewed v0.2 schema and independent evidence.

The v0.1 semantic checker is a proposal/prototype; do not imply that all rules are already enforced by the JSON Schema or production runtime. Typed evidence calibration, generator, model-run, probability-basis, counterfactual and follow-up fields are reserved for a reviewed v0.2 schema revision.

### Indicator actionability

A resilience indicator is decision-grade only when its data contract, time-bound target, accountable owner, trigger condition, decision deadline, response authority and outcome measure are all registered. Track stale-data detection, trigger precision/recall, lead time remaining at trigger, action completion, false alarms, missed interventions and post-action service improvement. Keep a descriptive indicator in the report when it has no decision trigger, but do not let it qualify a resilience claim.

## 5. Benchmark tiers

### T0 — Evidence integrity and observability

Test source completeness, freshness, sensor coverage, calibration status, topology revision, spatial registration, temporal alignment, missingness, lineage and replay.

Required outputs: source coverage; stale/invalid evidence counts; observability ceiling; unresolved dependencies; provenance completeness; claim eligibility.

### T1 — Hazard and model-set adequacy

Assess hazard relevance, historical fidelity, process validity, scenario coverage, structural diversity, parameter uncertainty, observation uncertainty, and model omissions.

Retain per-model forecasts. Separate aleatoric, parameter, structural/model, observation/state and scenario uncertainty. Model weights must be justified independently of held-out test outcomes. If no defensible weights exist, report unweighted model-wise results rather than invented probabilities.

### T2 — Compound hazards

Test concurrent and sequential events, including heat+drought, drought+power constraint, extreme precipitation+river flooding, wildfire+smoke+transport interruption, freeze-thaw+infrastructure degradation, and hazard+communications outage.

Include event timing, duration, spatial correlation, antecedent conditions, recovery lag, and repeated-event sequences. Do not assume independent hazards unless the fixture explicitly defines that assumption.

### T3 — Infrastructure and service cascades

Represent directed and/or multiplex dependency graphs for water, power, food, health, shelter, transport, communications, finance, ecological services and institutional functions.

Test capacity constraints, common-cause failures, correlated dependencies, backup duration, fuel and spare-part logistics, repair crews, maintenance debt, cyber/communications loss, and cross-boundary externalities.

### T4 — Decision robustness and value of information

Compare decisions under matched information, action, time and compute budgets. Report:

- expected loss only where weights are defensible;
- worst-case loss and per-model regret;
- tail loss / CVaR with declared confidence level and sample limitations;
- model-weight sensitivity and decision-flip regions;
- hard-constraint feasibility per model;
- value of information for candidate observations;
- abstention and escalation quality;
- distributional outcomes by population/group and geography.

A policy that violates a hard safety or rights constraint in one qualified model cannot be described as robust merely because its average score is high.

### T5 — Human, distributional and ecological outcomes

Track access to safe water, energy, food, healthcare, shelter, mobility, education, communications and participation. Report who receives protection, who bears cost, who is displaced, whose access is reduced, and which ecological functions are impaired.

Do not collapse these outcomes into GDP or one weighted score. Any composite score must publish its weights, sensitivity, non-compensable constraints and disaggregated components.

### T6 — Recovery, adaptation and verified intervention

Measure service restoration, recovery time, residual loss, repair recurrence, adaptation burden, maintenance burden, future hazard exposure, ecological recovery and unintended consequences.

A work order closed is not a verified repair. An installed adaptation is not evidence of reduced risk. Use matched controls or credible counterfactual designs where feasible, with uncertainty and attribution limits explicit.

## 6. Initial location-study design

### Candidate regions

The first screening set is:

- Switzerland: Geneva for institutional/legal feasibility; separately test candidate inland sites and Alpine/plateau hazard contexts.
- Norway: compare inland eastern/south-eastern candidates with wetter western/coastal and northern contexts; do not generalize from Oslo or a national mean.
- Finland: compare inland lake-region candidates with southern/coastal and northern contexts.
- Ireland: inland and coastal contrasts, with flood and storm exposure.
- New Zealand: South Island inland candidates and coastal contrasts, with earthquake, landslide, flood and infrastructure access included.
- Canada: select specific inland regions only after wildfire, water, heat, permafrost and access screening.
- South Africa: include Johannesburg and other relevant inland regions as operational and comparative cases, not automatically as Foundation legal-headquarters candidates.

The shortlist is a research design, not a ranked recommendation. No site should be approved from national index values alone.

### Time horizons and scenarios

Use decision horizons of 2030, 2050, 2075 and 2100. Report global warming levels (at minimum 1.5°C, 2°C and 3°C where source products support them) alongside SSP-based model projections. For shorter-lived assets, use recent observed/reanalysis climate baselines and current hazard maps; do not overinterpret long-range climate projections at annual precision.

### Site-selection rule

A candidate site is assessed as a vector:

`S = (hazard, water, energy, food, ecology, access, infrastructure, institutions, finance, rights, adaptability, evidence_quality)`

No universal scalar ranking is permitted by default. First apply non-compensable exclusion/constraint gates (e.g. legally prohibited, unacceptable flood/landslide exposure, no viable water source, no safe access, unacceptable rights/ecological impact). Then compare feasible candidates using published preference weights and sensitivity analysis.

For a legal headquarters, add: governing-law feasibility, supervisory jurisdiction, tax residency/substance, banking, donor access, language, staffing, and continuity of Swiss decision-making where Swiss domicile is intended. These are separate from physical climate suitability.

## 7. Baselines and state-of-practice comparison

GRO-Bench must compare against the strongest applicable baseline, not a weak straw man:

1. National climate risk and adaptation assessments.
2. ND-GAIN / INFORM-style country screening.
3. World Bank Climate and Disaster Risk Screening exposure-impact-adaptive-capacity workflow.
4. CLIMAAX-style regional risk assessment and monitoring cycle.
5. ISO 14090 and ISO 14091-aligned organizational adaptation/risk assessment.
6. Static hazard overlays and expected annual damage / return-period analysis where suitable.
7. Network centrality, cut-set, reliability and percolation baselines for critical infrastructure.
8. Monte Carlo scenario analysis and conventional expected-value optimization.
9. Robust optimization baselines: minimax, minimax regret, CVaR and distributionally robust optimization where assumptions can be stated.
10. Expert-led continuity planning and tabletop exercises.
11. Domain-specific physical solvers and authoritative forecasts; GRO-Bench must not replace them.
12. ISO 22372:2025 infrastructure-resilience guidance as a requirements and process baseline.
13. NIST's 2026 lifeline-infrastructure guidance research and NIST SP 1190 performance-goal/recovery-time methods.
14. Regionally relevant vulnerability indices, including the 2026 Gauteng CEVI, as screening baselines rather than service-continuity ground truth.

Comparisons must match input data, geography, forecast horizon, information access, intervention set, compute budget and evaluation split. A higher-resolution map is not automatically a more accurate risk estimate. A larger model is not automatically a better decision system.

## 8. Benchmark metrics and proposed research gates

All numerical values below are **proposed targets for benchmark qualification**, not achieved performance or universal scientific thresholds. Thresholds must be preregistered per task and calibrated to consequence severity.

| Dimension | Metric | Initial target / gate |
|---|---|---|
| Evidence | Required provenance-field completeness | 100% for evidence used in a qualified claim |
| Evidence | Silent missingness or stale-source acceptance | 0 in hard-negative fixtures |
| Indicator governance | Decision-relevant indicators with a time-bound target, owner, boundary, update cadence and disaggregation plan | 100%; otherwise the indicator is incomplete and cannot support a qualified decision |
| Replay | Deterministic replay of deterministic stages | 100% identical result digest under pinned environment |
| Physics | Mass/energy/water accounting residual | Zero unexplained violation; numerical tolerance declared per solver |
| Model integrity | Test-set leakage into calibration/weights | 0 confirmatory runs accepted |
| Model integrity | Missing preregistered model member | Ensemble marked incomplete or explicit frozen missing-member policy applied |
| Calibration | Probabilistic coverage and sharpness | Report both; target 90% interval coverage within preregistered tolerance on adequate held-out sample |
| Decision | False-safe rate on hard catastrophic/constraint negatives | 0 accepted false-safe claims in the frozen adversarial suite |
| Decision | Decision regret | At least 20% lower than strongest matched baseline on held-out cases, at matched resource/information budget; report uncertainty |
| Robustness | Model-weight sensitivity | All action-ranking flips and infeasibility regions disclosed |
| Service | Essential-function continuity | Report time-integrated service deficit and population-weighted service availability, disaggregated |
| Recovery | Recovery time and residual loss | Improve versus matched baseline without worsening rights/ecological constraints |
| Equity | Protected-group service shortfall | No aggregate score may conceal a preregistered critical-group failure |
| Efficiency | Runtime and memory | Report p50/p95 and cost per evaluated scenario; initial engineering target ≤10% overhead for evidence bookkeeping, subject to measurement |

Do not claim statistical superiority from a small fixture suite. For field claims, preregister sample size, independent unit, effect size, confidence intervals, missing-data policy and external validation partner.

## 9. Experimental design and anti-gaming rules

- Split by geography, watershed/network, time block, event family and model structure—not random pixels or adjacent time windows.
- Freeze test data and evaluation rules before model tuning.
- Use held-out regions and unseen compound-event combinations.
- Preserve paired exogenous randomness within a model where scientifically appropriate; do not demand pathwise equality between genuinely different structures.
- Include negative controls: no intervention, placebo intervention, corrupted provenance, stale sensor, missing model, wrong topology, impossible water/energy balance, hidden-state leakage, and intervention that shifts harm downstream.
- Include ablations: remove one data source, remove active sensing, remove structural alternatives, remove dependency edges, remove equity constraints, and remove post-intervention verification.
- Keep selected failures in denominators. Missing metrics are incomplete/not assessed, never zero.
- Publish per-model and per-region results, not only global averages.
- Separate synthetic contract success, retrospective hindcast skill, prospective field validation and demonstrated real-world outcome.

## 10. Initial benchmark scenarios

1. **Swiss Alpine compound stress:** heat, summer drought, reduced snow/ice storage, water competition, hydropower constraints, heavy precipitation and slope hazards. Use CH2025 and Swiss national risk products; distinguish local site hazards.
2. **Norwegian inland/coastal contrast:** extreme precipitation, runoff/flooding, landslide exposure, changing snow season, hydropower and road access. Use the 2025 national climate assessment and authoritative hazard layers.
3. **Finnish inland/coastal contrast:** heat, drought, forest fire, heavy precipitation, catchment variability, ecosystem and energy effects. Use Finland's NAP2030 and FMI datasets.
4. **Johannesburg water-energy service continuity:** water-network observability, loss diagnosis, repair verification, power interruptions, pumping constraints and service equity. Reuse CivBench and verified water-loss recovery research; do not fabricate utility field outcomes.
5. **Distributed institution continuity:** simultaneous loss of primary site, communications, power, staff availability and one data/compute region; test alternate authority, backup duration, data integrity and recovery.
6. **Common-cause supply-chain shock:** simultaneous spare-part, fuel, medicine and transport constraints; test whether apparently redundant systems share hidden dependencies.
7. **Adaptation externality:** intervention reduces risk in one district while increasing downstream, ecological or access burdens elsewhere; fail any recommendation that omits the shifted burden.
8. **Maritime/floating-site service continuity:** shore-power loss, potable-water constraints, communications partition, common-cause reserve failure and delayed resupply. Reuse MARITIME-SIM-001 #1612 and MARINE-RESOURCE-OPS-001 #11008; score delivered services, service deficits, reserve depletion and independently verified recovery. Keep navigation, hydrodynamics, electrical transients and water treatment outside the model unless qualified external models/evidence are supplied.

Each scenario must have an explicit evidence class, independent unit, source manifest, model-set manifest, hard constraints, decision loss, intervention options, held-out perturbations and claim ceiling.

## 11. Architecture and implementation sequence

### Phase A — Evidence contract and site registry

Create a versioned site registry and evidence manifest. Do not compute rankings yet. Validate coordinate reference systems, time alignment, licenses, source freshness, spatial resolution and missingness.

### Phase B — Hazard and model-set registry

Integrate authoritative datasets and the existing Symtropy model-structure uncertainty machinery. Store each model's identity, structure digest, calibration domain, known omissions and forecast horizon.

### Phase C — Critical-service graph

Represent dependencies as versioned graphs with capacity, direction, delay, common-cause groups, maintenance state, access policy and recovery resource requirements.

### Phase D — Decision evaluator

Reuse robust decision analysis primitives where available. Add explicit service constraints, rights/ecological constraints, value-of-information and intervention externality checks.

### Phase E — Scenario harness

Create deterministic synthetic fixtures first. Add retrospective public-data cases second. Add prospective field cases only with data agreements and independent measurement.

### Phase F — Site comparison

Only after data qualification, compare Geneva, selected Swiss inland sites, Norwegian inland candidates, Finnish inland candidates, and selected South African/New Zealand/Irish/Canadian comparators.

### Phase G — Field validation

Partner with a municipality, utility, university or civil-protection organization. Run tabletop and instrumented pilots. A pilot is not validation unless the independent unit, ground truth, counterfactual and measurement boundary are defensible.

## 12. Cross-project integration

- **Sol-Atlas:** spatial evidence, site geometry, terrain, hydrology, asset exposure, observation coverage and provenance. Reuse the public [sol-atlas-leptos repository](https://github.com/Luminous-Dynamics/sol-atlas-leptos) and MARITIME-ATLAS-001 #115 for read-only maritime evidence projection, exact source lineage, coverage and freshness. Do not create a second provenance graph or let a renderer mint navigational/engineering authority.
- **Symtropy:** deterministic simulation, resource accounting, causal networks, structural uncertainty, replay, decision-regret, robust viability and benchmark execution. Reuse ENG-SYNTH #1172, model-suitability/numerical-integrity #1173, digital-twin rehearsal boundary #1467 and MARITIME-SIM-001 #1612; GRO is a consumer and cross-domain benchmark, not a second scenario runtime.
- **Mycelix:** identity, permissions, consent, source authority, institutional obligations, audit, appeals and cross-organization coordination. Reuse Civic emergency and Commons resource-domain contracts and LOG-COMMONS-S0-001 #4901 where applicable, but do not treat research-stage zomes as operational emergency authority.
- **Symthaea:** anomaly discovery, hypothesis generation, model-set exploration, decision-focused active sensing, paired-world decision evaluation, observation-time/mask/modality semantics, value-of-computation proposals and explanations. Reuse the existing [Scientific Decision Intelligence benchmark plan](https://github.com/Luminous-Dynamics/symthaea/blob/main/docs/research/SCIENTIFIC_DECISION_INTELLIGENCE_BENCHMARK_PLAN_2026-11-24.md) and MARINE-RESOURCE-OPS-001 #11008 for service-aware load/schedule proposals; do not build a second active-sensing scheduler, decision-value engine or generic shipboard scheduler. Symthaea may propose but cannot authorize or execute consequential interventions.
- **Robotics:** field sensing, inspection, environmental monitoring, repair support and verified physical observations. Its exact standalone public repository/API boundary was not confirmed in this pass; treat it as a physical-observation adapter until the owning repository and safety case are pinned.
- **Luminous Foundation:** independent research, open benchmark stewardship, grants, public reporting and potential institutional geography decisions.

### Existing interface reuse and maturity boundary (checked 2026-12-18)

**Symthaea** already documents decision-focused active sensing (#9817/#9821), a paired-world decision evaluator (#12546), observation time/mask/modality semantics (#12407), joint-covariance experiment design, and prospective value-of-computation / causal-metareasoning work (#5476–#5478). Its research plan explicitly separates Bayesian probability-based decision value from prior-free robust decision value and states that focused synthetic tests do not establish calibrated prospective forecasts or physical sensing performance. GRO should exchange typed evidence, observation and decision-episode receipts with those owners; it should not fork their primitives.

**Mycelix** documents Civic domains for emergency incidents, triage, resource allocation, multi-agency coordination, shelters and emergency communications. Commons documents water-flow, water-purity, rainwater-capture and stewardship domains. The Mycelix repository README describes the project as pre-alpha and warns that most clusters are not deployed user-facing applications; it reports incomplete multi-agent integration coverage and says Civic has only a scaffold UI. These are useful integration targets, not evidence of operational emergency-readiness. Before any real-world delegation, verify the relevant zome builds, integration tests, authorization semantics, key recovery, network partitions, offline behavior, appeal path and independent safety case. The README's own maturity statements are project-maintained and were not independently audited in this research pass.

**Repository discovery update:** the spatial project is publicly reachable as `Luminous-Dynamics/sol-atlas-leptos`; its MARITIME-ATLAS-001 #115 defines the read-only provenance projection boundary. A standalone repository under the exact slug `Luminous-Dynamics/luminous-robotics` was not verified in this pass. Existing Symtropy/Symthaea robotics work may still be relevant, but no unsupported API has been assumed.



### Floating / maritime resilience composition

The scenario catalog now includes the synthetic floating-site family GRO-SYN-MARITIME-FLOATING-SERVICE-001. The project composition, service contract, model-support boundaries, baseline policies, measures and adversarial controls are specified in [GRO maritime/floating-site composition](GRO_MARITIME_FLOATING_SITE_COMPOSITION_V0_1.md).

This composition reuses:
- Symtropy MARITIME-SIM-001 #1612 and ENG-SYNTH #1172/#1173/#1467 for bounded deterministic execution, capability disclosure, unsupported-semantics reporting and run receipts;
- Symthaea MARINE-RESOURCE-OPS-001 #11008 for service-aware scheduling rather than aggregate-kW optimization;
- Sol Atlas MARITIME-ATLAS-001 #115 for read-only spatial/temporal evidence projection and source lineage;
- Mycelix LOG-COMMONS-S0-001 #4901 and applicable identity/authorization owners for accepted resource and logistics commitments.

The new scenario does not create a maritime physics model, navigation solver, water-treatment model or duplicate simulation runtime. Unsupported quantities remain externally qualified inputs or Unknown/NotAssessed. No scenario result is evidence of seaworthiness, emergency readiness or real service autonomy.


## 13. Relationship to existing Symtropy work

GRO-Bench is an integration and extension, not a replacement for existing work:

- `docs/canon/PLANETARY_CLIMATE_ADAPTATION_AND_ECOLOGICAL_COORDINATION_CONTRACT_V0_1.md`: planetary and cross-boundary environmental authority, adaptation burden and ecological justice.
- `docs/living-world/ANIMAL_FLOOD_FORAGE_RISK_PILOT_V0.json` on its research branch: synthetic compound flood/resource-shortage scenario and bounded sensing.
- `docs/living-world/ANIMAL_MODEL_STRUCTURE_UNCERTAINTY_BENCHMARK_V0.md` on its research branch: structural uncertainty, weight sensitivity, decision regret and model disagreement.
- `docs/research/civbench-jhb-water/localization_observability.v0.1.md`: observability-qualified localization, abstention and evidence ceilings.
- `docs/research/water-observability/WATER_PLATFORM_2026_SOTA_GAP_AND_BENCHMARK_MATRIX_V0_1.md`: evidence-qualified water operations and verified service outcomes.
- `docs/research/water-verified-loss-recovery/`: synthetic repair and loss-recovery contract fixtures.
- `docs/tech/REGIONAL_PLANETARY_CIVILIZATION_SIMULATION_ARCHITECTURE_V0_1.md`: multi-scale simulation and causal state.
- `docs/tech/EMERGENCY_COORDINATION_EVACUATION_AND_RECOVERY_RUNTIME_V0_1.md`: warnings, continuity, evacuation, service restoration and recovery.

Do not create a second water observability kernel, generic climate forecast model, or duplicate model-uncertainty implementation. Reuse the existing owners and add explicit cross-domain contracts.

## 14. Related work and standards

- ClimateBench v1.0, *Journal of Advances in Modeling Earth Systems* (2022), DOI: 10.1029/2021MS002954.
- ClimateBench v2.0 preprint (October 2026), arXiv:2610.04558; probabilistic climate-model benchmarking with physical, observational and out-of-distribution evaluation.
- WeatherBench 2 (2023), arXiv:2308.15560; standardized 1–14 day global weather forecast evaluation.
- Copernicus Climate Data Store CMIP6 and CORDEX projections; ERA5-Land documentation.
- CLIMAAX Climate Risk Assessment Framework and Toolbox; regional, inclusive, iterative assessment and monitoring.
- World Bank Climate and Disaster Risk Screening Tools; exposure, impact, adaptive capacity and screening limitations.
- ISO 14090:2019; organizational adaptation principles and requirements. Pin the edition and current status at each assessment.
- ISO 14091:2021; climate vulnerability, impacts and risk assessment guidance.
- ND-GAIN methodology; country-level vulnerability and readiness indicators.


- ISO 22372:2025, *Security and resilience — Community resilience — Guidelines for infrastructure resilience*: https://www.iso.org/standard/50275.html.
- Johnson et al. (2026), *Advancing Resilience Across Lifeline Infrastructure Systems: The Need for Consistent Guidance*, NIST / ICONHIC 2026: https://www.nist.gov/publications/advancing-resilience-across-lifeline-infrastructure-systems-need-consistent-guidance.
- Nghiem et al. (2026), *Indicators for Assessing Urban Resilience to Climate Change*, Annual Review of Environment and Resources 51:943–969. DOI: https://doi.org/10.1146/annurev-environ-121124-015717.
- Kirsten, Pretorius and de Bruyn (2026), *Uneven resilience: Constructing a climate environmental vulnerability index for South Africa's urban core*, Cities 178, 107385. DOI: https://doi.org/10.1016/j.cities.2026.107385.
- Nakashima et al. (2026), *Dynamic Adaptive Pathways Planning with Changing Criteria for Cross-Sectoral Climate Adaptation*, Procedia Computer Science 288, 11–20. DOI: https://doi.org/10.1016/j.procs.2026.08.180.
- Karacaoglu and Krawczyk (2021), “Public policy, systemic resilience and viability theory,” *Metroeconomica* 72(4), 826–848. DOI: https://doi.org/10.1111/meca.12349.
- Hoekstra et al. (2018), “The control versus resilience rationale for managing systems under uncertainty,” *Environmental Research Letters* 13, 103002. DOI: https://doi.org/10.1088/1748-9326/aadf95.
- Liu, L., Pianosi, F. and Mijic, A. (2026), “A benchmarking framework to enhance cost-efficiency in water systems resilience planning under deep uncertainty,” *Journal of Cleaner Production* 548, 147850. DOI: https://doi.org/10.1016/j.jclepro.2026.147850; direct historical known-future / real-options cost-efficiency benchmark comparator.

## 15. Publication and claim policy

A GRO-Bench report must state:
- what was evaluated and what was not;
- exact data/model/evaluator versions;
- independent unit and split design;
- whether results are synthetic, retrospective or prospective;
- per-model disagreement and missingness;
- baseline parity and compute/resource budget;
- confidence intervals and sample limitations;
- rights, equity and ecological impacts;
- all known failure modes and claim ceilings.

Allowed claims progress through explicit gates:

1. **Contract-consistent:** synthetic fixture passes.
2. **Reproducible:** independent replay reproduces the result.
3. **Retrospectively evaluated:** held-out historical data are evaluated without leakage.
4. **Prospectively evaluated:** predictions are timestamped before outcomes.
5. **Field-validated:** independent ground truth and operational context support the claim.
6. **Outcome-demonstrated:** intervention effects are measured against a credible counterfactual over a suitable follow-up horizon.

Passing a lower gate never implies a higher one.

## 16. Immediate next actions

1. Preserve this document as a research proposal; do not mark it canonical or validated.
2. Map the existing water, flood-forage, model-set uncertainty and emergency continuity contracts into a crosswalk.
3. Define a site/evidence manifest schema with explicit provenance and evidence classes.
4. Create a small synthetic scenario suite for service cascades and institutional continuity.
5. Reproduce one existing public climate benchmark and one public infrastructure benchmark before proposing model superiority.
6. Build the first site comparison only after selecting candidate coordinates and acquiring versioned authoritative data.
7. Seek one independent research or municipal/utility validation partner before making real-world performance claims.

**Success condition for V0.1:** a reviewer can reproduce the input lineage, identify every uncertainty and model disagreement, replay the deterministic analysis, see why a decision is or is not admissible, and distinguish a synthetic result from an observed or field-validated outcome.

 
The historical known-future protocol gives GRO a serious external decision-science baseline; its exact reproduction and multi-service extension are specified in [GRO historical known-future and cost-efficiency benchmark](GRO_HISTORICAL_KNOWN_FUTURE_AND_COST_EFFICIENCY_BENCHMARK_V0_1.md).

## 17. Companion experiment artifacts

The following files extend this research proposal with testable protocols and synthetic fixtures. They do not elevate the programme's claim ceiling:

- [Decision robustness and adaptive pathways experiment](GRO_DECISION_ROBUSTNESS_AND_ADAPTIVE_PATHWAYS_EXPERIMENT_V0_1.md): model uncertainty, robust decision criteria, adaptive pathways and robust viability.
- [Synthetic decision oracle](GRO_DECISION_ORACLE_SYNTHETIC_V0_1.json): three causal structures, five intervention options and fifteen outcome pairs.
- [Synthetic oracle results](GRO_SYNTHETIC_DECISION_ORACLE_RESULTS_V0_1.md): prototype consistency checks and decision-rule sensitivity calculations.
- [Manifest semantic-validation contract](GRO_MANIFEST_SEMANTIC_VALIDATION_V0_1.md): cross-field rules beyond JSON Schema.
- [Manifest semantic-validation cases](GRO_MANIFEST_SEMANTIC_VALIDATION_CASES_V0_1.json): one positive and twenty negative synthetic test vectors.
- [Standalone minimal synthetic manifest](GRO_MANIFEST_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json): explicit example input for semantic validation.
- [Finite-horizon robust viability oracle](GRO_ROBUST_VIABILITY_ORACLE_SYNTHETIC_V0_1.json): explicit finite state, action, model and disturbance transitions.
- [Robust viability oracle results](GRO_ROBUST_VIABILITY_ORACLE_RESULTS_V0_1.md): known-answer result and a common-cause counterexample.
- [Maritime/floating-site composition](GRO_MARITIME_FLOATING_SITE_COMPOSITION_V0_1.md): scenario adapter, service-contract boundaries, baselines, evidence receipts and claim limits.
- [Historical known-future and cost-efficiency benchmark](GRO_HISTORICAL_KNOWN_FUTURE_AND_COST_EFFICIENCY_BENCHMARK_V0_1.md): exact reproduction plan for the 2026 Luton DMDU benchmark, then multi-service, objective-regime and held-out extensions.
- [Partial-observability viability oracle](GRO_PARTIAL_OBSERVABILITY_VIABILITY_ORACLE_SYNTHETIC_V0_1.json): finite set-valued observation and policy test fixture.
- [Partial-observability policy-tree results](GRO_PARTIAL_OBSERVABILITY_POLICY_TREE_RESULTS_V0_1.md): passive-versus-diagnostic known-answer results and the reachable policy tree.
- [Three-sensor fault-budget benchmark](GRO_THREE_SENSOR_FAULT_BUDGET_BENCHMARK_V0_1.md) and [synthetic fixture](GRO_THREE_SENSOR_FAULT_BUDGET_SYNTHETIC_V0_1.json): one-fault correction, two-fault ambiguity and common-mode counterexamples, exercised through the existing set-valued evaluator.
- [Persistent sensor-domain recovery benchmark](GRO_PERSISTENT_SENSOR_DOMAIN_RECOVERY_BENCHMARK_V0_1.md) and [synthetic fixture](GRO_PERSISTENT_SENSOR_DOMAIN_RECOVERY_SYNTHETIC_V0_1.json): persistent shared/independent power-domain failures, ambiguous no-signal observations and a conservative repair-action counterfactual.
- [Measurement evidence governance contract](GRO_MEASUREMENT_EVIDENCE_GOVERNANCE_CONTRACT_V0_1.md), [Draft 2020-12 schema](GRO_MEASUREMENT_EVIDENCE_SCHEMA_V0_1.json), [minimal synthetic record](GRO_MEASUREMENT_EVIDENCE_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json) and [13 adversarial cases](GRO_MEASUREMENT_EVIDENCE_VALIDATION_CASES_V0_1.json): measurement-time freshness, uncertainty, calibration lineage, timing integrity, provenance and sensor failure-domain identity. An independent JavaScript semantic reference matched 13/13 expected rule-code sets; full Draft 2020-12 engine execution and a Rust semantic validator remain unclaimed.
- [Governed objective-regime contract](GRO_OBJECTIVE_REGIME_GOVERNANCE_CONTRACT_V0_1.md): authorized prospective priority changes, protected-invariant amendments and historical scoring rules.
- [Objective-regime adversarial cases](GRO_OBJECTIVE_REGIME_VALIDATION_CASES_V0_1.json): fourteen synthetic positive and negative governance cases.
- [Objective-regime Draft 2020-12 schema](GRO_OBJECTIVE_REGIME_SCHEMA_V0_1.json) and [minimal synthetic example](GRO_OBJECTIVE_REGIME_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json): strict record shape and runnable positive input.
- [Objective-regime Rust validator](../../../crates/tools/gro-decision-evaluator/src/objective_regime.rs) and [CLI](../../../crates/tools/gro-decision-evaluator/src/bin/gro-objective-regime-validator.rs): cross-field chronology, protected-invariant and historical scoring checks with explicit legal/signature non-claims.
- [Evaluator crate README](../../../crates/tools/gro-decision-evaluator/README.md): commands, receipt semantics and claim limits.
- [Decision evaluator source](../../../crates/tools/gro-decision-evaluator/src/lib.rs) and [viability evaluator source](../../../crates/tools/gro-decision-evaluator/src/viability.rs): deterministic Rust implementations with adversarial unit tests. The [information-state viability evaluator](../../../crates/tools/gro-decision-evaluator/src/information_state.rs) computes set-valued observation-consistent policies without assigning probabilities to model structures.

The decision oracle's model weights are illustrative and unqualified. Budgeted comparisons use explicit lifecycle-cost ceilings. The 21 manifest semantic cases and 14 objective-regime cases are wired into Rust unit tests; these tests are authored but have not been executed in this pass. Neither semantic validator performs JSON Schema Draft 2020-12 validation or source/authority authentication.

## 18. Executable prototype status

A Rust workspace crate now implements:
- strict deserialization of the static synthetic decision oracle;
- completeness checks for the model/action matrix and population/service coverage;
- recomputation of service-floor feasibility and violation sets rather than trusting fixture flags;
- per-model loss and regret, minimax loss and minimax regret;
- explicitly labelled expected-loss sensitivity under unqualified weights;
- matched lifecycle-cost envelopes;
- finite-horizon robust viability with one action per observed state, tested across every registered model and disturbance;
- partial-observation viability over model/state belief sets, with a shared observation vocabulary, bounded state/action/disturbance dimensions, complete reachable policy rules and separate reachable-versus-possible belief counts; a sensor fault-budget fixture now checks that three sensors tolerate one arbitrary bit fault and five sensors tolerate two (both preserve the 2/3/4 reachable belief counts and five policy rules), while excess faults and common-mode inversion fail closed; independent JavaScript replay performed, Rust integration test authored but Rust compilation/test execution remains unverified.
- cross-field manifest semantic validation with 21 frozen positive/negative test vectors and an explicit semantic-only receipt; v0.1 conservatively rejects decision expected-loss/CVaR, model-admissibility, field-validation and outcome-demonstration claims pending typed evidence contracts;
- governed objective-regime semantic validation with fourteen frozen positive/negative cases; validates canonical UTC chronology, authority-record presence, non-reused regime IDs, prior protected-invariant snapshots, separate protected-invariant amendments and event-time scoring; receipts explicitly disclaim signature and legal-authority authentication; It has a Draft 2020-12 structural schema, minimal synthetic input, Rust CLI and test vectors; the structural schema is not invoked by the CLI.
- persistent sensor-domain state and a repair-action counterfactual: independent JavaScript replay over a three-step horizon yields 2/2 viable initial beliefs with conservative repair, versus 0/2 when repair actions are removed; the policy tree contains 2/7/8/8 reachable beliefs and 17 rules. A Rust regression test encodes the negative control; compilation/test execution is unverified.
- deterministic SHA-256-bound JSON receipts.

The targeted crate test command is registered in the repository CI workflow. The manifest and objective-regime semantic CLIs do not run JSON Schema Draft 2020-12 validation or authenticate sources, signatures or legal authority; those remain separate gates. In v0.1 it also refuses decision-level expected-loss/CVaR, model-admissibility, field-validation and outcome-demonstration claims because the current schema cannot bind the necessary probability, feasibility, measurement and counterfactual evidence. Objective-regime semantics similarly validate record consistency only and do not establish lawful mandate or democratic legitimacy. Source and test cases are committed, but Rust compilation, rustfmt and test execution remain unverified; no queued CI job is treated as passing. The first executable gate is still runner or local-toolchain confirmation. Synthetic tests do not establish physical or field validity.
