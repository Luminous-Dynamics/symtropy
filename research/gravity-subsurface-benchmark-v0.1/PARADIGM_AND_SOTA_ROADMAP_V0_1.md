# Paradigm and SOTA roadmap — gravity subsurface benchmark v0.1

## Current research position

The current contribution is a safe historical-data ingestion boundary and a reproducible benchmark contract. It is not a new gravity inversion solver and it has not been shown to outperform established geophysical methods.

The immediate differentiator should be a complete scientific workflow that combines:
- source-safe, metadata-preserving observations;
- independently verified forward physics;
- multiple competing geological model families;
- calibrated uncertainty and explicit non-identifiability;
- adaptive measurement design;
- decision-specific outputs;
- reproducible evidence and lineage.

## Recent external research comparators (2026)

These are distinct method families and should not be collapsed into a single leaderboard:

1. **Structural-GP Bayesian inversion / InDIA** — GJI paper published 12 September 2026. The published study reports 2-D gravity inversion with structural Gaussian-process priors, multiple synthetic geological cases and noise variants. Its assumptions/dimensionality must be respected in matched comparisons.
   - https://academic.oup.com/gji/advance-article/doi/10.1093/gji/ggag375/8792960
   - DOI: 10.1093/gji/ggag375

2. **3-D stochastic-geometry gravity inversion with FFT acceleration** — GJI published 18 November 2026. Uses implicit level-set geological interfaces, spatially correlated perturbations in the frequency domain and integrates gravity, drillhole lithology and geological diagrams.
   - https://academic.oup.com/gji/advance-article/doi/10.1093/gji/ggag504/9089872
   - DOI: 10.1093/gji/ggag504

3. **Bayesian series-expansion inversion** — September 2026 Shendi–Atbara Basin paper compares cell-based and Chebyshev representations for 3-D gravity inversion. Relevant to dimension reduction and global/local resolution trade-offs.
   - https://www.sciencedirect.com/science/article/pii/S2590197426000558
   - DOI: 10.1016/j.acags.2026.100371

4. **Implicit neural representations (INR)** — Scientific Reports, 4 June 2026. Continuous density field trained using a physics-based forward loss; useful representational comparator, but its evaluation conditions and ground-truth access must be matched.
   - https://www.nature.com/articles/s41598-026-55960-5
   - DOI: 10.1038/s41598-026-55960-5

5. **Higher-order total variation** — Journal of Applied Geophysics, March 2026. Strong classical regularization comparator for complex boundaries.
   - https://www.sciencedirect.com/science/article/pii/S0926985126000315
   - DOI: 10.1016/j.jappgeo.2026.106123

6. **Physics-guided multi-scale CNN** — GJI 2026. Deep learning comparator for 3-D density inversion.
   - https://academic.oup.com/gji/article/246/1/ggag163/8666059
   - DOI: 10.1093/gji/ggag163

7. **Survey-extent sensitivity** — 2026 GJI Eastern Goldfields study indicates inferred density models can change with survey footprint and regional treatment. This becomes an explicit robustness dimension.
   - https://academic.oup.com/gji/
   - Pin the exact article, data and version in a benchmark source manifest before formal reproduction.

## Proposed paradigm shift: global/local adaptive geological representation

Research a hybrid representation with:
- low-dimensional global series coefficients for large-scale basin and regional structure;
- local implicit or voxel patches for compact anomalies and sharp interfaces;
- explicit interface/level-set variables where topology matters;
- model-family ensembles (cavity, contact, dipping body, fold, intrusive body, mixed geology);
- a model-discrepancy component for omitted sources, regional residuals and observation-operator error.

The representation is selected/refined only using available observations and declared priors. Held-out truth remains unavailable to inference and acquisition policy.

Hypothesis: a global/local hybrid may retain series-space efficiency for smooth regional structure while preserving localized anomaly detail without forcing one global resolution everywhere.

This is a research hypothesis, not a demonstrated improvement.

## Required external parity baselines

Forward:
- analytic rectangular prism solutions;
- Harmonica / Choclo;
- independent finite-volume quadrature and finite-difference derivative checks.

Inverse:
- weighted smooth L2;
- sparse IRLS / first- and higher-order TV;
- SimPEG gravity integral/sensitivity workflows;
- Bayesian cell-based inversion;
- Bayesian series expansion;
- InDIA structural GP where dimensionality and assumptions match;
- 3-D stochastic-geometry / FFT model where inputs and priors are available;
- implicit neural representation;
- physics-guided CNN/Transformer;
- proposed global/local hybrid.

Repeat-gravity adjustment:
- USGS GSadjust as the external relative-gravity network adjustment baseline. It is not a density inversion baseline.

Do not declare a matched comparison unless forward operator, coordinate convention, station split, covariance, model domain, prior information, regularization access, compute budget and scoring code are aligned. Where parity cannot be achieved, report the incompatibility and present a descriptive comparison only.

## Benchmark design

### A. Known-truth synthetic tier
- At least 30 independent seeds per geological family after pilot variance analysis.
- Fine-grid 3-D truth, coarser inversion discretization, independent forward implementation.
- Families: basin, dipping contact, syncline/anticline, cavity, intrusive body, overlapping anomalies, and mixed out-of-family cases.
- Noise: independent, correlated spatial drift, regional trend, outliers, station-height errors, topographic mismatch and observation-operator perturbation.
- Include exact null-space and indistinguishable-model controls.

### B. Historical South African tier
- Keep raw NOAA observations distinct from reduced/anomaly products.
- Resolve horizontal CRS/datum, vertical ordinate semantics and gravity reduction history first.
- Acquire complete bytes and SHA-256; reconcile 14,559 row count.
- Compare against CGS only after inspecting readme, licence, spatial metadata and source overlap.
- Historical data support descriptive/exploratory validation, not density truth.

### C. Blind ground-truthed tier
- Independently surveyed site with boreholes or known cavity/structure geometry.
- Calibrated gravimeters, repeated occupations and common-base adjustment.
- Pre-registered blind stations, known changes and negative controls.
- External site evaluator scores withheld geometry and decisions.

## Required metrics

### Physics / forward operator
- analytic prism relative error;
- convergence under quadrature and mesh refinement;
- gravity-gradient tensor axis/sign convention;
- derivatives versus independent finite differences;
- runtime and peak memory.

### Prediction
- held-out gravity and gradient RMSE/MAE in explicit units;
- spatial residual correlation and spectral residuals;
- predictive log score / CRPS where distributions are supplied;
- coverage of predictive intervals at unseen stations.

### Model recovery (only where ground truth exists)
- density correlation and normalized RMSE;
- anomaly support precision/recall/F1;
- interface distance / Hausdorff-style boundary error;
- mass, volume, depth and roof-thickness functional error;
- resolution and cross-talk by spatial scale.

### Uncertainty / adequacy
- empirical 50/80/90/95% coverage per geological family;
- interval width/sharpness and proper scores;
- risk-versus-coverage for abstention;
- model-family/OOD detection with false-positive rates;
- prior sensitivity and survey-extent sensitivity;
- false-identifiability rate on exact null controls.

### Survey design
- budget-matched decision value / model discrimination per total field cost;
- compare random, uniform, expert-designed, D-optimal, A-optimal, nominal EIG, robust EIG and model-family discrimination;
- include access, travel, station setup, calibration, base ties, repeat occupations, terrain and instrument uptime;
- paired seed-level confidence intervals.

### Operational cost
- cost per calibrated useful observation;
- cost per decision-quality threshold;
- station count and survey time;
- battery/energy, instrument rental/ownership, mobilization, access and processing;
- analyst intervention and reproducibility cost.

## Proposed promotion gates

Targets remain provisional until pilot variance and sample-size requirements are measured and frozen.

- No false identifiability on deterministic null-space controls.
- Nominal uncertainty coverage assessed per family, not only pooled.
- OOD detection must not trade calibration away silently.
- At least 10% improvement in decision value per full field cost over the strongest budget-matched baseline, with paired 95% confidence intervals excluding zero and no declared calibration/false-positive regression.
- Independent reproduction from exact code, data, configuration and environment manifests.
- External baseline results only count after exact matched conditions and held-out data.

## South African data hard gate

The NOAA/NCEI Africa dataset page assigns EPSG:5715 (MSL depth, axis down), while its field name and generic dictionary semantics point toward height above sea level; the ASCII record lacks the separate sign field. The parser therefore preserves raw signed values and blocks conversion. Horizontal CRS/datum and gravity offset/reduction history remain unknown. See DATA_PROVENANCE_AND_CRS_GATE_V0_1.md and issue GRAV-SA-DATA-001.

## Claim ceiling

- Synthetic benchmark success is not field performance.
- Historical observed gravity is not a geological truth label.
- Good held-out field prediction does not prove a unique density model.
- Posterior precision is not resolution unless supported by the observation operator.
- A density anomaly is not automatically a cavity, ore body, groundwater body or safety hazard.
- No engineering, excavation or safety decision should rely on one gravity inversion alone.
