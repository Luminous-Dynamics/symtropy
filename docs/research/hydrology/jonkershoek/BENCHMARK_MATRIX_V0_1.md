# Jonkershoek benchmark matrix v0.1

| Track | Primary question | Baselines / comparators | Holdout | Mandatory reporting |
|---|---|---|---|---|
| Historical paired-catchment response | What changed in catchment hydrology conditional on rainfall and documented interventions? | Descriptive; pre-treatment paired regression; catchment trend/seasonality; hierarchical/event-study alternatives where supported | Catchment periods, treatment transitions, sensitivity windows | Catchment-level response, FDC, low/high flow, recession, pre-fit, uncertainty, fire/rotation/instrument sensitivity |
| Modern deterministic forecast | Can discharge be forecast at a declared lead time using only issue-time information? | Persistence; training-only climatology; seasonal/diurnal climatology; lagged regression; admitted conceptual rainfall-runoff model; admitted ML model | Rolling-origin chronological; event-block held-out | MAE/RMSE/bias; NSE/KGE where appropriate; event timing/peak/duration/volume; per-regime results |
| Modern probabilistic forecast | Are discharge/event probabilities calibrated and useful? | Empirical training distribution; calibrated regression/state-space; process-model ensemble | Same frozen event/time splits | CRPS/CRPSS; Brier/Brier skill; reliability; sharpness; coverage/width; rare-event uncertainty |
| Observation/process adequacy | Can state change be separated from sensor/rating/missingness change? | Stable observation operator; drift/calibration alternative; independent sensor/reference measurement | Held-out calibration intervals and deliberate sensor-change controls | Identifiability rank/abstention; bias; calibration residuals; missingness; rating-curve version; timestamp and unit audit |
| Hydrological regime | Does a model reproduce process-relevant low/high/seasonal regimes? | Flow-duration curves; recession/baseflow references; seasonal and event baselines | Held-out seasons and event episodes | Q quantiles, low-flow duration, peak magnitude/timing, recession constants where identifiable, volume closure |
| Cross-catchment transfer | Does knowledge transfer to another basin/catchment? | Global vs catchment-conditioned parameter/model baselines | Leave-entire-catchment-out; donor/recipient pairs | Per-catchment metrics; worst-stratum result; transfer degradation; OOD/abstention |
| Ecological composition (later gate) | Do hydrological changes explain an independently measured ecological outcome? | Null/ecological context baselines, existing #5173/#5780/#5379 domain models | Spatial/temporal matched independent sites | Direct endpoint-specific metrics; causal assumptions; measurement support; uncertainty; no streamflow-only ecological proxy |

## Qualification rules

- No one scalar score. Physical conservation, data rights, causal assumptions and evidence integrity remain independent gates.
- A model comparison is valid only when dataset version, target, support, issue time, predictor availability, split and score definition match.
- All preprocessing and calibration are training-only.
- Event episodes are split as units; iid time-step bootstrap is not presumed valid.
- A result that cannot be identified, transported or verified is `NOT_IDENTIFIABLE`, `NOT_COMPARABLE` or `NOT_RUN`, not a zero or pass.
- No universal NSE/KGE threshold. Use the catchment-conditioned attainable-reference envelope in #5338.
