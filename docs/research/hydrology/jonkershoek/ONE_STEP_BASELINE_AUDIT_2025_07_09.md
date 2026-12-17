# One-hour-ahead baseline audit — pinned Jonkershoek processed snapshot

**Source:** Ecoforecast Africa `data/data_hourly_2025-07-09.csv` at commit `78dd4a990a041ce9dd82a855bd2c2673bc94b034`  
**Split:** training timestamps before 2022-01-01 00:00 +02:00; test timestamps at or after that time  
**Target:** next observed hourly Langrivier streamflow value  
**Status:** exploratory hindcast baseline on processed snapshot; not raw SAEON validation or operational forecast.

## Method

Three baselines are compared:
1. **Persistence:** use the previous valid flow only when its timestamp is exactly one hour earlier.
2. **Training mean:** use the mean valid streamflow before the chronological cutoff.
3. **24-hour seasonal naive:** use the observation exactly 24 hours earlier.

The event proxy is the external project's 4.076 m³/s V-notch-wall value. The persistence/seasonal event probability is deterministic (1 when the corresponding lagged flow exceeds the proxy, otherwise 0); the training-mean model uses the training-only event frequency. The Brier skill reference is this same training event frequency. Missing timestamps break lagged pairs. No interpolation, random split, same-time predictor or post-cutoff statistic is used.

## Results

| Baseline | Eligible test pairs | MAE (m³/s) | RMSE (m³/s) | Bias (m³/s) | Brier skill vs training event-rate reference |
|---|---:|---:|---:|---:|---:|
| 1-hour persistence | 28,370 | 0.01261 | 0.09233 | -0.0000067 | -0.2503 |
| Training mean | 28,370 | 0.10775 | 0.27034 | -0.02596 | 0 |
| 24-hour seasonal naive | 28,244 | 0.07298 | 0.29170 | -0.00040 | -1.0004 |

The training period contains 87,012 valid streamflow observations and 12 proxy exceedances (event rate 0.0001379). The test set has 28,370 valid target observations for persistence/training-mean comparisons and 8 proxy exceedances (event rate 0.0002820).

### Proxy-event confusion

| Baseline | True positives | False positives | False negatives | True negatives |
|---|---:|---:|---:|---:|
| 1-hour persistence | 3 | 5 | 5 | 28,357 |
| Training event-rate probability | 0 | 0 | 8 | 28,362 |
| 24-hour seasonal naive | 0 | 8 | 8 | 28,228 |

The training event-rate reference is not an operational alert: with a very low event rate, the 0.5 classification threshold yields no alerts. Brier scores must be interpreted alongside the very small event count, reliability, discrimination and decision cost. These data are insufficient to qualify an alert threshold.

## Interpretation

Persistence is a strong continuous-flow baseline at a one-hour horizon on this processed series, but its proxy-event Brier skill is negative relative to the training event-rate reference and it only detects 3 of 8 test exceedance observations. This illustrates why continuous hydrograph accuracy and rare-event detection are distinct objectives.

The 24-hour seasonal-naive baseline is weaker on this series and split. This does not establish that daily cycles are unimportant in other catchments; it only reports this particular fixed baseline.

## Claim ceiling

This is a retrospective baseline calculation against a processed third-party snapshot. It is not a prospective operational forecast, validated flood-event dataset, official warning threshold, raw SAEON reproduction, forecast calibration assessment, or SOTA comparison. Eight test proxy exceedances are too few for a stable estimate of extreme-event skill.
