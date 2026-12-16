# Symtropy Water and Fluids: verification, validation and benchmark roadmap v0.1

**Owners:** Symtropy #8065 / #8066; ocean discretization #8047 / #8048; observation cohort #8046.  
**Related:** hydraulic-energy #4395; EPANET-Rust differential qualification #4398; pump/leak/service work #4959 / #4963 / #5018 / #5069 / #5951; WaterLoop #5862 / #5941; Mycelix Water #6927 / #6928 / #6933 / #6948.  
**Status:** research protocol. No physical water model or field intervention is qualified by this document.

## 1. Strategic position

Do not build one universal water simulator. Build a **federated water assurance system** in which specialist models remain responsible for their own physics and share typed, time-supported, provenance-carrying boundary exchanges.

The assurance chain is:

`source and rights → observation/metrology → specialist model → boundary exchange → independent numerical checks → service/ecological consequence → reproducible evidence`

A balanced exchange is necessary but not sufficient: a wrong local flux can conserve globally. A model-data match is not independent validation when the same observations were assimilated or used to calibrate the model. An internal ledger entry is not a legal water right, an independent lab release, or a physically metered volume.

The major research opportunity is to combine:
- conservative numerical exchange between ocean, estuary, river/catchment, groundwater, treatment and pressurized-network models;
- model-specific verification and observed-data validation;
- independent provenance and metrology;
- non-compensatory service and ecological floors;
- explicit abstention when support, quality, uncertainty or authority is unknown.

## 2. What the current SOTA says

### Ocean modelling

MOM6 is a major open ocean-modelling reference, using a horizontal C-grid and dynamic vertical-coordinate/ALE techniques. The MOM6 verification guidance distinguishes code verification (dimensional consistency, process-count invariance, restart reproducibility) from validation (realistic simulations and operationally relevant physical features). It also describes unit-rescaling tests in which the governing equations are transformed by powers of two to expose dimensional inconsistencies. See:
- https://www.gfdl.noaa.gov/mom-ocean-model/
- https://mom6.readthedocs.io/en/main/api/generated/pages/Testing.html
- https://github.com/mom-ocean/MOM6

For barotropic shallow-water verification, Bishnu et al. provide a useful suite: coastal Kelvin wave, inertia-gravity wave, planetary and topographic Rossby waves, barotropic tide, and a nonlinear manufactured solution, with spatial and temporal convergence studies. These are better comparators for a future ocean dynamical core than a conservation-only toy test. See https://doi.org/10.1029/2022MS003545.

### Catchment hydrology

Caravan standardizes meteorological forcing, observed streamflow and catchment attributes across 6,830 basins, with daily records spanning 1981–2020. It aggregates seven regional large-sample datasets and is explicitly extensible. It is a strong external benchmark for catchment-scale hydrology, but daily lumped catchment observations do not validate sub-hourly river hydraulics, estuarine exchange or South African local conditions by themselves. See:
- https://www.nature.com/articles/s41597-023-01975-w
- https://hydrological.org/datasets/caravan/

A 2026 Water Resources Research study tested hydrological robustness across 1,347 German catchments by perturbing meteorological inputs and comparing HBV with an LSTM. It found KGE degradation and MSE increases under the tested FGSM perturbations, without widespread catastrophic failures for that specific perturbation family. This motivates controlled input-robustness curves; it does not establish universal robustness of either model family. See https://doi.org/10.1029/2026WR043726.

### Pressurized water networks and leakage

The 2026 systematic review of ML-based water-leak detection included 90 studies and found major heterogeneity in data generation, validation and metrics. In its reviewed corpus, pressure sensing dominated; flow/metering and transient modalities were much less represented. Only 9 studies clearly reported temporal or independent holdouts, while 42 had missing or insufficiently described validation procedures. Reusing a network topology is not the same as reusing a standardized dataset: leak magnitudes, demands, sensors, noise and evaluation conditions can differ. See https://doi.org/10.3390/w18182267.

A public benchmark collection for water-distribution networks supplies 1,394,400 hours of normal-operation data across networks including Anytown, Modena, Balerma, C-Town, D-Town, L-Town and several KY networks. BattLeDIM/L-Town, LeakDB and acoustic datasets provide complementary task substrates; they should not be blended into one undifferentiated score because they measure different phenomena. See https://doi.org/10.3390/engproc2024069050.

**Implication:** a headline detection accuracy is not enough. We must separately report detection, localization, false alarms, time-to-detect, leak-size sensitivity, pressure/service impact, uncertainty and performance under unseen networks and sensor layouts.

## 3. Benchmark layers and acceptance gates

The thresholds below are proposed qualification targets, not published SOTA claims. They must be frozen before a benchmark run and justified against numerical precision, measurement uncertainty and the intended use.

### Gate A — exchange contract semantics (current T0)

Run the JSON Schema structural validation and the Rust semantic oracle as separate stages.

Required adversarial coverage:
- equal/opposite water exchange;
- independent constituent closure;
- sign reversal and wrong orientation;
- water volume closes while sediment/salt/contaminant does not;
- zero or non-overlapping producer/consumer temporal support;
- exchange interval outside either model support window;
- unknown boundary state or incomplete lineage;
- incompatible quantity-kind/unit pairing;
- medium transition without transformation;
- potable class without exact profile and release reference;
- replayed exchange IDs within a bundle;
- unknown uncertainty/correlation without silent independence assumptions.

**Target:** zero false acceptance on the frozen negative controls; all complete known-answer positives assessable; every unknown/partial state either not-assessable or invalid; no unknown silently converted to zero. The current v0.1 suite contains 39 authored Rust tests and a typed 12-case challenge catalogue. Eleven cases execute against the Rust receipt/bundle oracle; WEX-012 is explicitly deferred to #8048 because v0.1 does not carry an independently oriented face normal and global signed flux. Exact-head CI is required to qualify each revision.

### Gate B — discrete numerical verification

Use manufactured solutions and invariant tests before attempting field or forecast validation.

| Property | Proposed target |
|---|---|
| Synthetic water/constituent budget closure | Relative residual ≤ 1e-12 for well-conditioned f64 fixtures; report absolute residual as well |
| Observed/modelled exchange closure | Within declared combined uncertainty; do not loosen tolerances after viewing results |
| Sign and orientation metamorphism | Reversal of oriented face and signed flux leaves physical transfer invariant |
| Remap and mesh permutation | Inventory preserved under refinement/coarsening and admissible cell/face permutations |
| Positivity | No negative water depth, mass or concentration in test cases whose solution is physically non-negative |
| Spatial/temporal convergence | Observed order matches the scheme's formal order within a predeclared tolerance |
| Parallel/restart reproducibility | Invariants and frozen diagnostics preserved across process counts and restart boundaries |

MOM6-style unit rescaling should be added once the solver carries dimensional state and parameters. A factor-of-two transformation across time, horizontal length, layer thickness, vertical length, density and enthalpy is a strong way to expose hidden unit coupling. Do not apply unit scaling to the current normalized `symtropy-basin` state and call it physical dimensional validation.

### Gate C — ocean/coastal hydrodynamics

Use the published barotropic verification suite as the external reference target:
1. coastal Kelvin wave;
2. inertia-gravity wave;
3. planetary Rossby wave;
4. topographic Rossby wave;
5. barotropic tide;
6. nonlinear manufactured solution.

For each case, freeze analytic/reference solutions, domain, bathymetry, boundary conditions, grid family, time integrator, CFL policy and norm definitions. Report L1/L2/L-infinity error, phase/speed error, mass/volume closure, stability limit and spatial/time convergence independently. Do not treat a globally closed budget as proof of local velocity or pressure accuracy.

The current Symtropy Oceans crate is only 1-D scalar finite-volume reference machinery. The water-domain exchange oracle now adds a paired-domain semantic gate, but it still does not prove local flux accuracy or geometry covariance. The next meaningful advance is the 2-D oriented cell-complex/C-grid work in #8048, not extending the 1-D scalar core with unverified ocean physics.

### Gate D — catchment and river hydrology

Use Caravan as a large-sample external comparison where variable definitions and temporal resolution match. Add local South African observations through the existing Sol-Atlas / Agulhas evidence cohort and independently governed data providers; do not imply Caravan alone represents South African catchments.

Benchmark:
- KGE and NSE, but never as sole acceptance criteria;
- volume bias and water-balance closure;
- flood peak magnitude and timing;
- low-flow and flow-duration-curve error;
- uncertainty interval coverage and sharpness;
- performance stratified by climate/aridity, catchment scale, regulation and land-use change;
- robustness to bounded forcing perturbations, missing observations and sensor bias.

Use catchment-held-out and time-held-out evaluation, with explicit source/assimilation overlap. Randomly splitting daily windows from the same catchment is not a credible test of transfer to an unseen catchment.

### Gate E — water-distribution networks, pumps and leakage

Reuse the existing EPANET reference and the repository's differential qualification owner (#4398). Use standard networks and public scenario datasets, but freeze the exact network files, model version, demand patterns, sensor placement, leak generator, noise, valve/pump schedules and train/validation/test partitions.

Report separately:
- leak event recall and precision at an explicit false-alarm budget;
- false alarms per node-day or network-day;
- detection delay;
- top-k pipe localization and geodesic/topological localization error;
- leak-size estimation error;
- pressure and delivered-demand residuals;
- water balance and solver convergence;
- performance under unseen network topologies, leak locations, demands, sensor sparsity, sensor faults and distribution shift.

Use at least three data tiers: (1) synthetic EPANET scenarios; (2) laboratory/testbed evidence; (3) field observations. Never train and test on random windows generated from the same leak seed/topology and present that as out-of-network generalization. Keep pressure, flow, acoustics, transient measurements and smart-meter observations as distinct modalities before fusion.

### Gate F — service, quality and governance

Keep the service outcome as a vector, not one compensatory score:
- quantity delivered;
- profile-specific water quality release;
- continuity and restoration time;
- pressure/service adequacy;
- access and affordability;
- ecological flow / downstream availability;
- energy and treatment burden;
- uncertainty and evidence completeness.

A high detection score cannot compensate for a false potable-water release, unverified quantity, failure to meet a community minimum, or an unauthorized intervention. Mycelix Water's #6927/#6928 chronology/metrology programme and STEWARD authority/accounting issues #6933/#6948 remain distinct gates. No ledger allocation or H2O credit is physical flow evidence.

## 4. Paradigm shifts worth pursuing

1. **From a monolithic digital twin to a federation of conservation contracts.** Ocean, catchment, groundwater, treatment and WDN models keep their specialised equations; only typed boundary transfers cross model boundaries.
2. **From accuracy-only to evidence-conditioned prediction.** Every result declares whether it is measured, derived, assimilated, modelled, reanalysed or synthetic, with temporal support, covariance and source lineage.
3. **From aggregate service scores to non-compensatory service guarantees.** Hard floors for quality, quantity, access, ecology and safety cannot be averaged away by good performance elsewhere.
4. **From detection to verified intervention yield.** Evaluate water actually recovered after independently confirmed diagnosis and repair, net of false repairs, crew interference, pressure damage, treatment energy and service disruption.
5. **From model confidence to bounded abstention.** Missing support, contradictory sources, stale topology, unknown calibration or an unresolved boundary state yields not-assessable, not an optimistic estimate.
6. **From synthetic-only SOTA to matched multi-tier evidence.** Synthetic scenarios provide coverage and known answers; lab tests challenge sensor/physics assumptions; field data establishes external relevance.

## 5. Release sequence

- **T0 — executable exchange contract:** freeze the Draft 2020-12 schema and synthetic template; run structural validation separately from the Rust semantic oracle; execute all in-scope challenge cases by ID; require every deferred case to name its owner and missing representation; qualify the exact head across CI.
- **T1 — 2-D mimetic interface:** implement oriented face geometry, signed integrated flux, discrete divergence theorem, remap/divergence compatibility, and orientation covariance in #8048.
- **T2 — independent solver verification:** add the shallow-water benchmark subset and compare relevant operators with established references; do not claim MOM6 parity from a few manufactured tests.
- **T3 — catchment-to-estuary:** construct one bounded catchment/river/estuary case with explicit producer/consumer support windows, a known-answer manufactured transfer, then independent observation comparison.
- **T4 — pressurized network:** connect the qualified interface to the existing EPANET reference, then WaterLoop service accounting and independent post-repair verification.
- **T5 — evidence and field validation:** integrate versioned observational cohorts, Mycelix metrology and quality-release evidence; separate direct observations from reconstructions and model products.

Promotion requires exact-head tests, matched baselines, negative controls, frozen data splits, uncertainty accounting and independent review. A queued, skipped, cancelled, stale or unrelated workflow is not a pass.

## 6. External reference set

- MOM6 official model information: https://www.gfdl.noaa.gov/mom-ocean-model/
- MOM6 verification/validation and testing: https://mom6.readthedocs.io/en/main/api/generated/pages/Testing.html
- MOM6 source and test-suite repository: https://github.com/mom-ocean/MOM6
- Bishnu et al. (2024), *A Verification Suite of Test Cases for the Barotropic Solver of Ocean Models*: https://doi.org/10.1029/2022MS003545
- Kratzert et al. (2023), *Caravan – A global community dataset for large-sample hydrology*: https://www.nature.com/articles/s41597-023-01975-w
- Yang et al. (2026), *On the Adversarial Robustness of Hydrological Models*: https://doi.org/10.1029/2026WR043726
- Farah & Shahrour (2026), *Standardization and Benchmarking of Datasets and Evaluation Protocols for ML-Based Water Leak Detection*: https://doi.org/10.3390/w18182267
- Tello et al. (2024), *Large-Scale Multipurpose Benchmark Datasets for Assessing Data-Driven Deep Learning Approaches for Water Distribution Networks*: https://doi.org/10.3390/engproc2024069050

