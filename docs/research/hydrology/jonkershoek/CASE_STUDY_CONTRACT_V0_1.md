# Jonkershoek paired-catchment and modern hydrology case-study contract v0.1

**Status:** research contract; source metadata checked; empirical data not yet imported or reanalyzed  
**Parent:** [#5338 HYDRO-CONTEXTUAL-BENCHMARK-001](https://github.com/Luminous-Dynamics/symtropy/issues/5338)  
**Case tracker:** [#8136](https://github.com/Luminous-Dynamics/symtropy/issues/8136)

## 1. Research question

Can Symtropy's existing hydrology qualification infrastructure reproduce and independently assess (a) the long-term hydrological response to staggered afforestation in the Jonkershoek paired-catchment experiment and (b) modern streamflow forecasts using the SAEON Langrivier/Dwarsberg observation system, while preserving observation uncertainty, hydrological context, causal assumptions and ecological claim boundaries?

These are related but separate scientific tasks:

- **Historical intervention-response inference** concerns long-horizon changes across catchments and land-cover regimes.
- **Modern forecasting** concerns future discharge and threshold-event probability at specified lead times using information available at forecast issue time.

A successful forecast does not establish a historical causal effect. A historical treatment-response estimate does not establish operational forecast skill.

## 2. Site history and historical design

The Jonkershoek experimental site was established in 1935. The published site history describes six neighbouring catchments that originally supported fynbos; five were successively afforested with Pinus radiata at eight-year intervals from 1940 to 1980, while one catchment remained as the fynbos control. The work is a long-term paired-catchment experiment, not a randomized trial.

Primary anchor:
- Slingsby, J.A. et al. (2021), “Jonkershoek: Africa's oldest catchment experiment — 80 years and counting,” *Hydrological Processes*. [https://doi.org/10.1002/hyp.14101](https://doi.org/10.1002/hyp.14101)

The sequence above is a site-level summary only. Exact catchment identities, planting/afforestation dates, areas, plantation rotations/harvests, gauge changes and control chronology must be recovered from the primary site records. Do not infer these details from an overview figure or a secondary README.

### Historical identification risks

- One retained control provides limited independent untreated counterfactual information.
- Treatment is staggered, not randomized.
- Catchments may differ in area, geology, elevation, aspect, vegetation, rainfall exposure and pre-treatment runoff response.
- Rainfall, fire, plantation rotation/harvest, roads, abstraction, gauge/weir configuration and rating-curve changes may coincide with apparent response changes.
- Autocorrelation and catchment-level dependence make time steps or individual measurements inappropriate as independent treatment replicates.
- Instrument and measurement changes can mimic physical regime shifts.

The analysis must report the assumptions needed for causal interpretation and include sensitivity to pre-treatment window, control choice, forcing data, treatment chronology and measurement regime. If assumptions are not supported, describe associations and abstain from causal language.

## 3. Modern observational regime

The modern candidate observations are listed in the dataset register:

- Langrivier g2m07a Weir streamflow average, m³/s; SAEON identifier `obsdb.0000.0057`.
- Langrivier Weir 8B rainfall, mm; SAEON identifier `obsdb.0000.005a`.
- Dwarsberg automated weather station hourly rainfall, mm; SAEON identifier `obsdb.0000.002d`.

The metadata pages report different coverage endpoints and spatial locations. The streamflow record's exact native cadence, timestamp semantics, rating-curve status, uncertainty and quality flags must be read from the export and source metadata. Do not infer cadence from the unit or variable name.

The Langrivier and Dwarsberg stations are spatially distinct. Do not assume that one rainfall series is catchment-representative without a precipitation representativeness analysis. A rain gauge's proximity alone does not establish forcing adequacy.

### 3.1 External processed comparator

The public [Ecoforecast Africa Jonkershoek streamflow project](https://github.com/ecoforecast-africa/streamflow_jonkershoek) is pinned for reproduction to commit:

`78dd4a990a041ce9dd82a855bd2c2673bc94b034` (2025-07-09).

Its README documents processed files:
- `data/data_hourly_2025-07-09.csv`: 115,413 rows, 8,286,941 bytes, Git blob SHA `270b31542e23f68883b8e3777ba3467ce178d5c4`.
- `data/data_daily_2025-07-09.csv`: 4,839 rows, 501,270 bytes, Git blob SHA `8e2c8dbd302fbaf548d61ecb429cfcb084c269bc`.
- Hourly and daily metadata files are also listed in the dataset register.

The row counts are README-reported. The file identities and sizes are from the pinned Git tree. These processed files are a reproducibility starting point, not the original SAEON source records and not an independently validated analysis.

The published preprocessing script requires a source audit before reproduction. Among other transformations, it:
- filters streamflow rows whose minute component is `30`;
- maps multiple soil-moisture sensor identifiers into three nominal depth labels;
- uses `pivot_wider(..., values_fn = mean)` to aggregate repeated timestamp/variable values;
- converts/aggregates streamflow to daily mean values;
- joins weather and streamflow on timestamps.

These choices may be defensible, but their implications must be quantified. Reproduce the published pipeline unchanged as one comparator, then run explicitly declared alternatives. Do not silently adopt the processed output as ground truth.

## 4. Benchmark track H — historical hydrological response

### Candidate estimands

Freeze an estimand before fitting. Examples include:
- catchment-specific change in annual/seasonal runoff yield conditional on rainfall;
- changes in flow-duration-curve quantiles and low/high-flow behavior;
- change in recession/baseflow characteristics;
- response trajectory relative to a contemporaneous control and pre-treatment paired-catchment relationship;
- lag/transition effects after afforestation, harvest/rotation and fire.

Do not combine these into one universal treatment coefficient.

### Candidate baselines

1. Descriptive pre/post and paired-catchment plots, with no causal claim.
2. Pre-treatment paired-catchment regression / rainfall-runoff relationship, frozen before post-treatment comparison.
3. Catchment-specific trend and seasonal baseline.
4. Hierarchical or partial-pooling model with catchment-level structure, only if the sample supports it.
5. Interrupted time-series/event-study formulations where treatment chronology and pre-trend diagnostics are adequate.
6. Sensitivity models for rainfall, fire, harvest/rotation, instrumentation and control choice.

A synthetic-control or donor-pool method is admissible only if the actual donor pool and pre-treatment fit support it. One control catchment is not automatically a valid synthetic-control pool.

### Required diagnostics

- Pre-treatment fit and residual structure.
- Stability of paired catchment relationship before intervention.
- Catchment-area and rainfall normalization assumptions.
- Treatment chronology and lag specification.
- Flow-duration curves and seasonal distributions.
- Low-flow, high-flow, peak and recession changes.
- Sensitivity to fire, harvest/rotation and gauge/rating changes.
- Effective independent catchment/event count and cluster-aware uncertainty.
- Negative-control periods/outcomes where defensible.

## 5. Benchmark track F — modern streamflow forecasting

### Forecast task declaration

Every run must declare:
- target gauge and measured variable;
- forecast issue-time convention;
- lead time(s);
- temporal aggregation;
- event threshold and its scientific/operational status;
- predictor availability at issue time;
- training/calibration cutoffs;
- event definition and censoring convention;
- treatment of missing, flagged and out-of-range observations.

### Baseline ladder

- **F0:** persistence, training-only climatology and seasonal/diurnal climatology fitted only on training data.
- **F1:** lagged regression/regularized regression using only issue-time-available predictors.
- **F2:** existing Symtropy conceptual rainfall-runoff/recession profiles where admitted by #5338/#450.
- **F3:** admitted tree/boosting or sequence models, only after data/time splits and features are frozen.
- **F4:** probabilistic/state-space/state-assimilation models with explicit observation-error and sensor-bias models.

The Ecoforecast workflow is a reproduction comparator, not automatically the strongest baseline. Reproduce its exact commit and feature/cleaning definitions before modifying it. The deep-learning or sequence-model leaderboard begins only after simple and process baselines are honest and competitive.

### Split policy

- Use chronological rolling-origin evaluation.
- Keep entire storm/event episodes in one split; do not let the same event appear in training and test through adjacent time steps.
- Fit normalization, gap treatment, feature selection and calibration using training data only.
- Do not use same-timestep target or post-issue-time weather observations as forecast predictors.
- Keep a final untouched temporal holdout.
- For catchment transfer, hold out entire catchments where the dataset supports it; adjacent time windows at one gauge do not establish spatial transfer.

## 6. Observation model and sensor identifiability

Observed discharge is not hidden physical truth. Treat a record as:

[
y_t = h(x_t, 	heta_{mathrm{sensor}}, c_t) + epsilon_t
]

where (x_t) is the hydrological state, (h) the observation operator/rating relation, (	heta_{mathrm{sensor}}) sensor/rating parameters, (c_t) calibration/configuration state and (epsilon_t) measurement error.

A change in (y_t) may reflect a physical state change, a sensor/rating change, or both. When those explanations are not identifiable from the available observations, report the ambiguity and request a discriminating calibration/field measurement rather than force a state update.

## 7. Metrics — no single scalar score

### Forecast skill
- MAE/RMSE/bias, NSE/KGE (where their assumptions and target support are appropriate).
- CRPS/CRPSS for continuous probabilistic discharge forecasts.
- Brier score and Brier skill for threshold-event probabilities.
- Reliability/calibration, sharpness and interval coverage/width.

### Event skill
- event probability of detection, false-alarm ratio and critical success index;
- onset, peak and end timing error;
- peak magnitude error;
- duration and volume above threshold;
- separate left/right boundary-censored events from complete episodes.

### Hydrological behavior
- cumulative water-volume bias and declared control-volume residual;
- flow-duration-curve and low/high quantile error;
- recession/baseflow metrics where supported;
- seasonal water yield and peak attenuation/timing.

### Historical response
- catchment-specific effect estimates and intervals;
- pre/post paired relationship residuals;
- sensitivity to pre-treatment window, control, forcing, treatment schedule and instrumentation;
- flow-regime and catchment-stratum results.

Use the WMO hydrological forecast verification guidance for probabilistic evaluation and rare-event sampling uncertainty. Report sample size and effective independent event count.

## 8. SOTA comparison and stretch objectives

Use the published lower/upper attainable hydrological benchmark approach described by Seibert, Vis & Pool (2026), *Hydrology and Earth System Sciences* 30, 5857–5871 ([10.5194/hess-30-5857-2026](https://doi.org/10.5194/hess-30-5857-2026)), through the existing #5338 owner. Do not use a universal NSE/KGE pass threshold.

A candidate model advances only if it:
1. is compared on identical data, response, lead time, split, observation support and scoring rule;
2. beats the strongest admissible baseline with paired uncertainty across independent event blocks;
3. improves at least one preregistered decision-relevant outcome without materially degrading critical low/high-flow or water-balance safeguards;
4. maintains uncertainty calibration and reports worst-stratum performance;
5. adds value that justifies additional data, compute, calibration and maintenance burden.

Do not freeze a percentage-improvement stretch target before the actual baselines, sample size and uncertainty are measured.

## 9. Composition into Luminous

- **Symtropy #5338/#461/#445/#450:** owns hydrology qualification, physical solver validity and catchment-conditioned performance envelopes.
- **Existing Basin/One-Water/Universal Matter owners:** retain canonical water stocks, fluxes and physical authority. This case study does not create a parallel water state.
- **Symtropy #5173/#5780/#5379/#245/#252:** ecological and plant/fungal composition only through already qualified, typed interfaces.
- **Sol-Atlas:** source-bound location, catchment and observation provenance.
- **Mycelix:** custody, licensing, attribution, approvals and review evidence; custody does not prove scientific validity.
- **Symthaea:** hypothesis generation, causal discrimination, OOD detection and value-of-information proposals; it does not invent physical measurements or authorize interventions.

## 10. Claim ceiling

This contract does not establish historical causal effects, reproduce the Ecoforecast workflow, qualify the 4.076 m³/s proxy as an operational flood warning, demonstrate field forecasting skill, validate ecological outcomes, or authorize water-control decisions.
