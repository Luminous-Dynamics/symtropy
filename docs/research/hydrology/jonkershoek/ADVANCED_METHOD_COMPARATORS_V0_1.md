# Advanced hydrological method comparators for Jonkershoek v0.1

**Purpose:** identify the strongest relevant method families and define fair reproduction rules. This document is a comparator register, not evidence that Symtropy has reproduced or exceeded any published result.

## 1. Catchment-conditioned attainable-performance envelopes

**Seibert, Vis & Pool (2026),** “Setting the bar: benchmarks for model performances in large-sample hydrology,” *Hydrology and Earth System Sciences* 30, 5857–5871. [https://doi.org/10.5194/hess-30-5857-2026](https://doi.org/10.5194/hess-30-5857-2026)

Why it matters:
- Demonstrates substantial catchment-to-catchment variation in attainable model performance.
- Separates lower performance references from optimistic calibrated upper references.
- Connects attainable skill to catchment and observation attributes.
- Warns against one global NSE/KGE acceptance threshold.

Jonkershoek implication: use #5338's lower/upper benchmark ladder, but derive the envelopes from this catchment and its actual observation quality. The paper's 1,000-member HBV-light lower-bound stabilization finding is a replication hypothesis for its evaluated setup, not a universal sample count requirement.

## 2. Architecture comparisons must be task-specific

**Liu et al. (2025),** “From RNNs to Transformers: benchmarking deep learning architectures for hydrologic prediction,” *Hydrology and Earth System Sciences* 29, 6811–6828. [https://doi.org/10.5194/hess-29-6811-2025](https://doi.org/10.5194/hess-29-6811-2025)

The paper compares LSTMs and multiple Transformer architectures across hydrological tasks including regression, forecasting, autoregression, spatial cross-validation and zero-shot forecasting. Its findings do not support a universal “Transformer is better” rule: LSTM performed strongly in simpler regression tasks, while attention-based methods became more competitive in more complex forecasting and transfer tasks.

Jonkershoek implication:
- Keep persistence, training-only climatology and lagged regression as mandatory B0 baselines.
- Include LSTM and attention/Transformer comparators only after exact feature availability, issue time, cadence and temporal splits are frozen.
- Report performance by lead time and event regime; do not pool unlike tasks.

## 3. Learned process representations inside constrained hydrological structures

**Liu et al. (2026),** “Extracting interpretable representation of catchment hydrological processes with deep learning,” *Hydrology and Earth System Sciences* 30, 7691–7718 (published 8 December 2026). [https://doi.org/10.5194/hess-30-7691-2026](https://doi.org/10.5194/hess-30-7691-2026)

The study combines temporal-difference-loss regularization with an LSTM inside a mass-conserving generic bucket architecture (TDLR). It extracts time-varying functional representations associated with process roles such as runoff generation, subsurface flow, routing, canopy interception and evapotranspiration. The authors evaluate three Taiwanese mountain catchments and explicitly discuss limitations of process interpretation and transfer.

Why this is a stronger research opportunity:
- It does not merely ask which neural architecture forecasts best.
- It asks whether learned representations can generate process hypotheses while retaining a constrained hydrological structure.
- It creates a bridge between forecast skill, process diagnostics and independently testable scientific hypotheses.

Critical claim boundary:
- A learned representation is not automatically a uniquely identified physical mechanism.
- The paper explicitly treats process interpretations as hypotheses that need independent tests.
- The authors note that additional evidence such as groundwater levels, hydraulic gradients, tracers and hydrochemistry may be needed to discriminate competing subsurface explanations.
- The results from three Taiwanese mountain catchments are not direct evidence of transfer to Jonkershoek.

Jonkershoek research proposal:
1. Reproduce a simple conceptual/process baseline under #5338/#450 first.
2. Reproduce the TDLR paper's bounded reference cases or record NOT_RUN with exact source/access blockers.
3. Only then test a TDLR-like constrained learned-function comparator on Jonkershoek.
4. Keep the physical water ledger and model residuals independent of the learned representation.
5. Use the historical paired-catchment design, rainfall/streamflow, soil moisture, and any admitted groundwater or tracer observations to test competing process hypotheses.
6. When several process explanations fit the same observations, report non-identifiability and select a discriminating additional measurement through the existing value-of-information / identifiability owners (#5349 and related measurement-design work).

## 4. Event forecasting and probabilistic verification

The World Meteorological Organization's *Guidelines on the Verification of Hydrological Forecasts* (2025) provide the evaluation framework for hydrological forecasting. Use proper scoring rules and verify reliability, sharpness, resolution and uncertainty; CRPS is appropriate for continuous predictive distributions and Brier score for declared threshold-event probabilities.

Do not rank models using only deterministic RMSE or a single classification accuracy. For Jonkershoek:
- continuous discharge: MAE/RMSE/bias plus CRPS/CRPSS and interval coverage/width;
- event probability: Brier/Brier skill and reliability;
- event outcome: onset/peak/end timing, peak magnitude, duration/volume, false alarms and missed events;
- rare-event uncertainty: event-block resampling and explicit small-sample uncertainty.

The 4.076 m³/s threshold is the Ecoforecast project's V-notch-wall proxy. It is not a validated operational warning threshold. Threshold-event model evaluation must therefore be described as evaluation against the project-defined proxy unless a qualified authority supplies and validates an operational definition.

## 5. Matched tournament protocol

A method is eligible for SOTA comparison only when it matches the comparator on:
- exact dataset content identity, licence and version;
- gauge, variable, unit and native observation cadence;
- forecast issue-time semantics and lead time;
- predictor availability and preprocessing information set;
- chronological/event split and held-out events;
- missing-data and quality-flag policy;
- scoring definition, aggregation and event grouping;
- compute, calibration budget and permitted training data.

All normalization, imputation, feature selection, hyperparameter tuning and probability calibration must be training-only. Hold out entire event episodes. A spatial/catchment transfer claim requires an entire independent catchment holdout.

## 6. Proposed research contribution

The strongest plausible contribution is not a new standalone LSTM/Transformer/TDLR engine. It is a reproducible **process-aware hydrology qualification workflow** that composes:

1. catchment-conditioned lower/upper attainable-performance references;
2. matched specialist forecasting baselines;
3. mass/conservation and numerical-validity gates;
4. observation-operator and rating/sensor uncertainty;
5. identifiable vs non-identifiable process hypotheses;
6. independent measurement selection / value of information;
7. ecological composition only when direct ecological endpoints and matched spatial/temporal support are available.

This composes #5338, #461, #445, #450, #5349, #5285, #5173 and #5780. It does not create a parallel hydrology solver or process model.

## Sources

- Seibert, J., Vis, M. & Pool, S. (2026). [Setting the bar: benchmarks for model performances in large-sample hydrology](https://doi.org/10.5194/hess-30-5857-2026). *HESS*, 30, 5857–5871.
- Liu et al. (2025). [From RNNs to Transformers: benchmarking deep learning architectures for hydrologic prediction](https://doi.org/10.5194/hess-29-6811-2025). *HESS*, 29, 6811–6828.
- Liu et al. (2026). [Extracting interpretable representation of catchment hydrological processes with deep learning](https://doi.org/10.5194/hess-30-7691-2026). *HESS*, 30, 7691–7718.
- WMO (2025). [Guidelines on the Verification of Hydrological Forecasts](https://library.wmo.int/records/item/69587-guidelines-on-the-verification-of-hydrological-forecasts).
