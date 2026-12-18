# Gravity Subsurface Benchmark Protocol v0.1

## Scope

Terrestrial gravity-station ingestion and subsurface density inference. This is not an Earth-interior/geodynamo benchmark.

## Evidence tiers

### Tier A — analytical and synthetic known truth

Qualify forward operators, derivatives, inversion and identifiability using analytic prisms and simple bodies; irregular 3-D bodies, dipping contacts, synclines, cavities and overlapping anomalies; fine-grid truth with coarser inversion; held-out stations; correlated noise, regional trends, topography, drift and outliers; and exact null-space controls.

### Tier B — historical regional observations

NOAA Southern Africa observations can support parser qualification, spatial coverage diagnostics, data-quality analysis and exploratory prediction after source semantics are resolved. They contain no hidden geological truth labels. Do not score recovered density against an inferred map or present an inversion as independently validated geology.

CGS grids can be added after downloading and auditing readme, grids, licence/attribution and spatial metadata. Audit provenance overlap before treating NOAA and CGS as independent train/test sources.

### Tier C — blind ground-truthed survey

For field-performance claims, use an independently surveyed site with documented geology, boreholes or known void geometry, calibrated instruments, repeat occupations, common-base network adjustment and preregistered blind holdouts.

## Required baselines

1. Analytic prism/tesseroid forward references where appropriate.
2. Harmonica and Choclo independent forward implementations.
3. SimPEG gravity integral forward and inversion workflows.
4. Weighted least-squares smooth L2 and sparse IRLS.
5. Bayesian cell-based inversion.
6. Bayesian series-expansion inversion.
7. Structural Gaussian-process/geological-interface models where assumptions match.
8. Neural implicit representations and CNN/Transformer methods with leakage-resistant splits.
9. USGS GSadjust for repeat relative-gravity network adjustment; this is not an inversion baseline.

Do not claim a matched comparison unless methods share source data, datum transformations, observation operator, station splits, covariance, model bounds, prior information and scoring script. Report incompatibilities rather than force a false leaderboard.

## Metrics

### Forward physics
- Relative error against analytic cases.
- Grid-refinement convergence.
- Gravity-gradient tensor sign/axis convention.
- Derivative agreement against finite differences.
- Runtime and memory versus source/receiver count.

### Inversion and prediction
- Held-out gravity RMSE/MAE in mGal with predictive intervals.
- Density correlation/support metrics only when truth exists.
- Depth, mass and volume functional error with intervals.
- Residual spatial dependence.
- Prior and survey-extent sensitivity.
- Null-space recovery and false-identifiability rate.

### Uncertainty
- 50/80/90/95% interval coverage by geology and signal regime.
- Sharpness and proper scores such as CRPS/log score where available.
- Measurement, parameter, model-family and model-discrepancy uncertainty separately.
- Abstention quality: risk versus coverage and false-confident-decision rate.

### Survey design
- Decision-value/model-discrimination gain per total field cost.
- Budget-matched uniform, expert, D-optimal, A-optimal and robust policies.
- Paired confidence intervals over independent scenarios/seeds.
- Include access, travel, terrain, setup, calibration, base ties, repeat occupations and instrument uptime in cost.

### Reproducibility
Bind every result to exact code commit, configuration, source/derived-data digests, environment, seed, station split, units, CRS and preprocessing. Keep raw records, transformed records, estimates, statistical outputs and visualizations as separate artifact roles. Reuse Mycelix SCI-EVID semantics.

## Provisional targets

- Forward analytical error below 1e-8 relative for stable well-conditioned reference cases, with per-case precision limits.
- No false identifiability on exact rank-deficient controls.
- Interval calibration evaluated by family with preregistered tolerances.
- At least 10% better decision utility per total field cost than the strongest budget-matched baseline, with paired confidence intervals excluding zero and no calibration/false-positive regression.
- Independent reproduction from frozen manifests and source artifacts.

Promote targets to acceptance gates only after baseline variance and scenario counts are preregistered.

## Claim ceiling

Parser success is not data-quality certification. Forward-model parity is not inversion validation. Synthetic recovery is not field evidence. Held-out gravity prediction is not proof of unique density structure. A density model is not a geotechnical safety assessment.