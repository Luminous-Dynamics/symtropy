# AquaFabric Africa — Basin Model Qualification Protocol v0.1

**Status:** research protocol; no new solver and no site model qualified  
**Date:** 2026-12-20  
**Owner:** Symtropy physical modelling and engineering qualification  
**Programme:** Sol-Atlas AquaFabric Africa #1049  
**Claim ceiling:** This protocol defines benchmark design and integration boundaries. It does not establish measured basin yield, forecast skill, sustainable groundwater abstraction, project feasibility, water quality, legal allocation or field performance.

## 1. Purpose

Establish a fair, reproducible way to qualify hydrological and water-infrastructure models used by AquaFabric Africa. The comparison target is not an abstract "best model". It is a declared physical task, control volume, service boundary, evidence class, decision horizon and operating envelope.

The core question is whether a model provides more reliable, decision-relevant information than transparent baselines and established specialist tools, on matched evidence and held-out conditions, while preserving conservation, uncertainty and ecological constraints.

Symtropy owns deterministic physical accounting, model adapters, solver qualification and engineering evidence. Sol-Atlas owns spatial source and asset context. Mycelix owns measurement/provenance/authority and rights evidence. Symthaea consumes qualified outputs for decision support. No second GIS, rights registry, source catalogue or decision-authority system is introduced here.

## 2. Paradigm shifts

1. **From model leaderboard to decision-qualified model.** Evaluate only after the task, control volume, forecast horizon, information set and action consequence are frozen.
2. **From one universal skill threshold to catchment-conditioned benchmarks.** Report lower and upper reference performance for comparable catchments, regimes and observation density. A single NSE/KGE cutoff is not universal across ephemeral, regulated, groundwater-dominated and data-sparse basins.
3. **From point forecast to calibrated uncertainty.** A forecast is incomplete without interval coverage, sharpness, calibration, conditional performance and out-of-distribution behaviour.
4. **From annual average to event/regime decomposition.** Flood peaks, low flows, drought onset, seasonal timing, baseflow and ordinary flows have different consequences and must be reported separately.
5. **From model complexity to observability and identifiability.** More parameters cannot recover states unsupported by sensors, gauges, well logs or independent field measurements.
6. **From isolated solvers to nested conservation.** Catchment, reservoir, conveyance, treatment, district, use, wastewater, return flow and aquifer interfaces must compose without double-counting internal transfers.
7. **From forecast-driven action to evidence-gated options.** Models may recommend investigation or scenario comparison; only authorised operators and competent authorities may approve or operate infrastructure.
8. **From synthetic scale to external validity.** Huge synthetic corpora are useful for software stress testing but do not demonstrate transfer to a new basin, utility, season or sensor network.

## 3. Model/task lanes

A benchmark manifest must select one or more lanes, not pool unlike tasks into a composite score.

| Lane | Task | Candidate reference engines / methods | Required distinction |
|---|---|---|---|
| H1 | Rainfall-runoff and streamflow | Persistence, seasonal climatology, conceptual bucket, SWAT+, calibrated regional models, ML sequence models | Catchment, flow regime, lead time and gauge support |
| H2 | River hydraulics and flood inundation | HEC-RAS and independently surveyed event records | Geometry, boundary conditions, roughness, structures and event |
| H3 | Groundwater flow and storage | MODFLOW 6, conceptual aquifer model, observed wells and pumping tests | Aquifer type, boundary assumptions, abstraction and dependent ecosystems |
| H4 | Urban distribution hydraulics | EPANET/WNTR, utility model, calibrated residual baselines | Topology revision, demands, pressure control, sensors and leakage hypotheses |
| H5 | Reservoir operations | Approved operator policy, HEC-ResSim where suitable | Inflow forecasts, operating constraints, releases and environmental flows |
| H6 | Agricultural water productivity | FAO AquaCrop, farm practice and observed field plots | Crop, soil, irrigation duty, weather and actual consumptive use |
| H7 | Nested water accounting | Analytical fixtures, Symtropy SI ledger, cross-scale conservation references | Interface identity, boundary cancellation, units and uncertainty |

Reference software must be pinned by exact version, executable/container digest, configuration, input, solver settings and licence. A tool's availability does not imply that it is suitable for every lane. Do not represent the existing Symthaea single-bucket land-water baseline as a groundwater, routing or full land-surface model.

## 4. Qualification sequence

### 4.1 Task contract

Before running any solver, freeze:
- physical question and intended decision;
- spatial support and control-volume geometry;
- temporal support, timestep, warm-up and forecast lead;
- units, datum, coordinate reference system and time convention;
- exogenous inputs and what would have been observable at prediction time;
- boundary conditions, abstractions, returns and transfers;
- held-out site, catchment, season, event or instrument;
- data evidence class: observed, derived, modelled, synthetic, withheld or unscorable;
- uncertainty sources, calibration and measurement error;
- versioned model, implementation, configuration and execution environment.

A benchmark run with missing control-volume or time support is INDETERMINATE, not a pass.

### 4.2 Data and split integrity

Use temporal, spatial and event-aware splits. Randomly splitting adjacent time windows from the same station is not evidence of transfer. Prevent leakage through interpolated observations, future gauge corrections, derived covariates, calibration data and duplicated event records.

Required test families:
- forward-in-time holdout;
- whole-catchment holdout;
- cross-climate / cross-season holdout;
- sensor dropout and gauge relocation;
- missingness and delayed telemetry;
- extreme-event and low-flow slices;
- source-product/version shift;
- out-of-envelope forcing;
- adversarial unit, CRS, datum and time-zone errors.

Report excluded and missing records, not only retained samples.

### 4.3 Physical closure

Every model must declare its control volume and water-balance terms. At minimum, distinguish precipitation, surface inflow, groundwater exchange, external transfer, abstraction, evapotranspiration, discharge/return flow and observed storage change where those terms apply.

Internal transfers cancel only when the two adjacent control-volume records refer to the same canonical transfer identity, compatible units and overlapping time windows. Residuals remain signed and unclassified until investigated. Do not force closure by redistributing residual into runoff, leakage, evaporation or "other".

Compose with:
- Symtropy PR #8260 — SI-unit physical water ledger;
- Symtropy PR #8047/#8066 — conservative finite-volume and water-domain exchange references;
- Sol-Atlas PR #1048 — nested cross-scale water conservation composition;
- Mycelix PR #7084 — legal rights and environmental-flow evidence, not physical balance.

### 4.4 Baseline tournament

At minimum include:
1. persistence / last observation;
2. seasonal or climatological naive baseline;
3. transparent conceptual model appropriate to the process;
4. current incumbent workflow, if available;
5. established specialist solver with matched inputs;
6. conventional calibrated statistical model;
7. contemporary ML comparator (LSTM/TCN/GNN/Transformer only where suited to task);
8. proposed Symtropy model or composed workflow;
9. human expert baseline under the same information and time budget where decisions are compared.

Pin each model's tuning budget, human hours, compute, input information, calibration protocol and evaluation split. An inaccessible or unversioned comparator is NOT_EVALUATED, never assigned a zero score.

## 5. Metrics

No single metric can certify hydrological usefulness.

| Dimension | Measures |
|---|---|
| Continuous flow | MAE, RMSE, bias, KGE/NSE where appropriate, log-flow error, flow-duration-curve error |
| Event response | Peak magnitude/timing error, threshold detection, event precision/recall, missed-event cost |
| Low-flow service | Q95/Q90 or locally agreed flow quantiles, zero-flow duration, threshold reliability |
| Probabilistic skill | CRPS, interval coverage, interval width/sharpness, calibration by regime |
| Conservation | Signed residual, absolute residual, uncertainty-normalised residual, partition invariance |
| Spatial generalisation | Held-out catchment degradation, spatial bias, support mismatch |
| Robustness | Performance under dropout, drift, missing data, climate covariate shift and out-of-envelope cases |
| Decision utility | Regret, avoided service loss, resource use, decision reversals and value of information |
| Ecological/service effects | Environmental-flow deviation, service continuity and impacts on least-served cohorts |

For hydrological model performance, compare each catchment/regime with lower and upper reference benchmarks. The 2026 HESS paper "Setting the bar: benchmarks for model performances in large-sample hydrology" (https://doi.org/10.5194/hess-30-5857-2026) is a relevant benchmark-design reference. A benchmark result must identify its comparison population and assumptions.

## 6. SOTA and industry comparison

### 6.1 Leakage / distribution networks

Compose with Symtropy's existing 2026 water-platform review at docs/research/water-observability/WATER_PLATFORM_2026_SOTA_GAP_AND_BENCHMARK_MATRIX_V0_1.md.

Do not claim superiority from a synthetic event-detection score alone. Existing repository research documents a large gap between event detection and pipe-level localization under sparse sensing, and evidence that active probing can change identifiability in a specific testbed. Reproduce exact topology, noise, split, candidate universe, budget and sensor coverage before comparing.

The defensible target is observability-qualified localization and independently verified intervention value:

sensor coverage → observability ceiling → detect → localize or abstain → select safe inspection → field confirmation → repair → matched follow-up service.

### 6.2 Catchment hydrology

Compare like with like: same catchments, forcing, reference data, split, lead time, calibration, missing-data policy and metric. Report catchment-conditioned lower/upper reference performance, not a single global winner.

### 6.3 Groundwater

Do not use GRACE/GRACE-FO total water-storage anomalies as local groundwater truth. Separate soil moisture, surface-water and other storage terms and validate against wells, pumping tests and hydrogeological conceptual models. A groundwater model cannot infer sustainable yield from recharge alone; include groundwater-dependent ecosystems and connected surface water.

### 6.4 Claims of beating SOTA

A defensible claim requires:
- exact public benchmark or controlled field task;
- matched information and compute/human budget;
- pinned comparator and reproducible run receipt;
- held-out site/season/event data;
- uncertainty and subgroup slices;
- independent review;
- all failures, abstentions and excluded cases reported;
- no physical field claim from synthetic-only evidence.

The aim should be better end-to-end engineering decisions and service outcomes, not an unqualified claim that Symtropy replaces HEC-RAS, MODFLOW, SWAT+, EPANET or AquaCrop.

## 7. Evidence tiers and claim ceilings

| Tier | Evidence | Maximum claim |
|---|---|---|
| T0 | Analytic known answers, schema fixtures, synthetic tests | Software/contract correctness |
| T1 | Controlled component/system bench | Bench performance in tested envelope |
| T2 | Independent field/lab measurements and holdout data | Method/site-specific performance |
| T3 | Approved supervised pilot with independent sampling | Site/season/profile-specific operational evidence |
| T4 | Replicated independent deployments and lifecycle monitoring | Replicated outcome only within demonstrated domain |

Higher tiers do not erase scope limitations. A CI pass at T0 is never described as field performance.

## 8. Proposed qualification gates

- 100% of frozen analytic conservation fixtures pass.
- 100% of malformed units, time windows, CRS/datum declarations, duplicate transfer identities and unsupported control-volume compositions are rejected or indeterminate.
- No model output is scored at finer spatial granularity than its evidence-supported observability ceiling.
- No missing, stale or conflicted critical input can increase a reported usable-water bound.
- Probabilistic models report coverage and sharpness by regime; uncalibrated probabilities are not called confidence.
- Every benchmark includes at least one held-out spatial and one held-out temporal or event slice where data permit.
- Baseline tournament and compute/human budgets are published before result inspection.
- No claimed SOTA improvement without matched comparator and independent reproduction.

These are protocol gates, not evidence that any current model has passed them.

## 9. Integration roadmap

1. Compose #8260 and #1048 for explicit physical accounting and cross-scale identities.
2. Reuse #8141 as a bounded paired-catchment data-quality and hindcast case, without overgeneralising its proxy threshold or rare-event sample.
3. Reuse #8047/#8066 for conservative exchange and finite-volume kernels; do not promote them to a full watershed/ocean solver.
4. Compose the existing Water Service Engineering evaluator and treatment-selection protocol (#8241); do not add a competing evaluator.
5. Add model adapters only after an explicit task contract and exact comparator version are frozen.
6. Require independent hydrologist / water-engineer review before T2/T3 claims.

## 10. Non-goals

- No new universal hydrology solver in this PR.
- No automated abstraction, valve, pump, dam or reservoir control.
- No basin water-surplus number or sustainable-yield certification.
- No water-quality, drinking-water or statutory approval.
- No SOTA superiority claim.
- No replacement for competent hydrologists, engineers, utilities, basin organisations or regulators.
