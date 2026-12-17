# Paradigm and SOTA roadmap — v0.2

Date: 17 December 2026

## Strategic thesis

Move from a gravity inversion program to an evidence-qualified geophysical decision system. It should preserve plausible geological explanations, state what the survey actually identifies, expose model inadequacy and recommend the next measurement. Deterministic physics tools must do the numerical work; LLM/agent orchestration must not invent corrections or self-certify quality.

## Paradigm shifts

### 1. Model sets, not one density image

Maintain between-family uncertainty (cavity, contact, fold, intrusion, basin, mixed geology) separately from within-family parameters (density, depth, strike, dip, thickness, geometry). Multiple models that explain the data equivalently must remain multiple explanations.

### 2. Decision functionals, not only voxels

Pre-register quantities such as target mass contrast, top depth, volume, corridor intersection or change between epochs. A functional is decision-grade only after independent calibration; voxel-wise coverage does not imply functional coverage.

### 3. Global/local adaptive parameterization

Use a low-dimensional global series for smooth regional structure, then add local cells/interfaces where observations warrant detail. Select model complexity using training/validation data only. Compare cell, Chebyshev, implicit interface and hybrid bases on identical forward physics.

### 4. Survey design as sequential experimentation

After each new observation, update the posterior and re-plan. Distinguish family information gain, joint parameter information, decision VOI, D-optimality and robust information gain. Cost includes access, travel, permits, setup, base ties, calibration, repeats, instrument uptime and crew time.

### 5. Multi-physics with measured coupling

Gravity, magnetics, EM/resistivity, seismic, boreholes and surface geology can reduce ambiguity. Density–susceptibility or velocity–density relationships must be measured, estimated, stress-tested and ablated—not imposed as convenient constants.

### 6. Evidence-bounded agents

A data steward validates units/CRS/datum/rights; deterministic solvers compute; independent critics run holdouts and negative controls; a survey planner proposes observations; domain experts own geological interpretation and decisions. Agent success includes provenance completeness, QC escape rate and expert-intervention rate—not persuasive prose.

## Recent literature and industry comparators

- **Intelligent geophysical inversion / multi-agent collaboration**, Journal of Geophysical Prospecting (2026), DOI 10.1016/j.jgp.2026.07.001. Relevant for orchestration and tool/QC separation.
- **SimPEG**: deterministic 3-D integral gravity forward/inverse workflows, sensitivity weighting and sparse regularization.
- **Harmonica / Choclo**: independent prism/tesseroid physical forward models; current first parity target.
- **InDIA structural-GP**: Bayesian structural prior for compatible 2-D gravity profiles; do not claim 3-D equivalence.
- **Chebyshev series Bayesian inversion**: September 2026 Shendi–Atbara work; current Luminous tests are concept-aligned, not exact replication.
- **Stochastic geometry / FFT level-set inversion**: GJI 2026; compare only when structural information and borehole inputs are matched.
- **INR and CNN/Transformer methods**: continuous and learned representations; require blind geology, matched modalities and held-out tests.
- **USGS GSadjust**: repeat-gravity network adjustment baseline, not a density-inversion comparator.

## Proposed qualification targets (not achievements)

### Forward physics
- Prism component parity ≤1×10⁻⁶ mGal against pinned Harmonica at non-singular points.
- Independent volume quadrature ≤1×10⁻⁷ mGal where convergence supports it.
- Density scaling, superposition, translation invariance and source-free field invariants pass.
- Add gravity gradients only with separate singularity semantics and independent parity.

### Inversion and adequacy
- At least 30 independent pilot seeds per family; final sample count based on power analysis.
- Spatial-block and leave-family-out tests; no random station-only split.
- Report predictive NLL/CRPS, RMSE/MAE, density recovery only where truth exists, functional error, interval width/coverage, runtime and memory separately.
- In-domain 90% functional coverage target 85–95% per family, with sharpness.
- OOD sensitivity ≥90% at ≤5% in-family false abstention across at least 10 independent morphology/noise/CRS/footprint shifts.
- Multiple indistinguishable density models must not collapse to a single overconfident interpretation.

### Acquisition
- Compare uniform, expert, D-optimal, target variance, family EIG, joint-state EIG, decision VOI and robust EIG.
- Target ≥10% decision-value improvement at matched full field cost, paired confidence intervals excluding zero over ≥30 seeds and multiple cost priors.
- Include access, travel, terrain, setup, calibration, base ties, instrument failures and crew logistics.

### Evidence pipeline
- 100% of derived outputs trace to raw-data and processing hashes.
- Zero silent CRS/unit/vertical-sign transformations.
- Zero blind-truth leakage into model selection or survey planning.
- Report QC escape rate on adversarial metadata, corrupted rows and OOD geology.

## Immediate sequence

1. Qualify exact-head Rust prism tests and Harmonica parity.
2. Add a SimPEG adapter lane with explicit z-sign and g/cc↔kg/m³ conversions.
3. Add independently validated gravity-gradient components.
4. Add higher-order mesh quadrature and convergence studies.
5. Build global/local inversion with posterior predictive checks.
6. Test gravity+magnetics with uncertain petrophysical coupling.
7. Keep NOAA vertical semantics fail-closed until source/originator evidence resolves EPSG:5715 versus `sea_level_elev_m`.
8. Require independent geophysical review before geological or engineering interpretation.

## Claim boundary

Forward-kernel agreement is not inversion quality. A close fit is not unique geology. Historical observed gravity is not an anomaly product or ground truth. A model is not a geotechnical safety assessment.
