# Rider–Cycle–Load Trace Benchmark Protocol v0.1

## 1. Comparison unit

The primary unit is a complete test run with a stable trace ID and immutable configuration digest. Record vehicle architecture, geometry/inertia digest, tire type/pressure, brake/assist configuration, rider pseudonym/experience stratum, cargo masses/positions/attachment classes, maneuver/speed/grade/surface, sensor calibration and clock uncertainty, and run outcome including aborts, instability, contact loss and sensor failure.

Never compare runs unless relevant configuration and operating conditions match or differences are explicitly modeled.

## 2. Partitioning and leakage prevention

The first split is by rider pseudonym: one rider belongs to calibration, validation or holdout, never more than one. For stronger transfer claims, add vehicle-configuration-disjoint and route/surface-disjoint cohorts. Never randomly split adjacent samples from the same time series between train and test.

## 3. Instrumentation and clock discipline

Each channel declares units, sensor identity, nominal rate, clock domain, offset to session reference, synchronization uncertainty, calibration status and measurement uncertainty. Preserve each original channel on its native clock. A resampled/fused product must be a separate derived artifact containing source hashes, alignment transform, interpolation method/parameters, dropped/invalid sample counts and software/configuration digest.

## 4. Signal and model metrics

For each signal and validation domain report MAE, RMSE, normalized RMSE with declared normalization (e.g. observed p95–p5), peak magnitude error, peak-time error, phase/latency error, residual autocorrelation/distribution, 90%/95% predictive-interval coverage and width. Report per-rider, per-vehicle, per-load, per-maneuver and per-surface results. Pooled averages are secondary. Preserve failed and non-convergent cases.

## 5. Mission-cycle metrics

Compare speed–acceleration joint probability distributions, marginal distributions, stop/start count and dwell-time distribution, p95/p99/max acceleration and braking demand, route duration/distance/elevation gain/idle time, battery energy per completed task including failed/aborted attempts, and peak power/temperature excursions where instrumented. Show raw and transformed distributions side by side; smoothing must not erase safety-relevant peaks.

## 6. Provisional targets

| Metric | Initial target | Evidence required |
|---|---:|---|
| Raw artifact checksum coverage | 100% | Every referenced file matches declared SHA-256 |
| Sample accounting | 100% | Declared sample count equals raw rows; anomalies reported |
| Rider split leakage | 0 | Negative-control manifests rejected |
| Corruption negative controls | 100% rejected | Bad hash, non-monotonic time, duplicate IDs |
| False-safe on frozen infeasible controls | 0 | Independent failure corpus; unknown never coerced to safe |
| Nominal 95% prediction interval coverage | 92–98% | Held-out measured runs plus interval width |
| Dynamic-signal NRMSE / peak error | Establish baseline first | Sensor repeatability, calibration and held-out physical runs |
| SAPD RSS for mission synthesis | Aspirational <=2.1% only on comparable protocol | Multi-route held-out data, same binning/metric; preserve peaks and stops |

These are research targets, not regulatory limits. The 2.1% SAPD result is from one 2026 Florence route study and is not a direct leaderboard comparison without matching data, bins and validation.

## 7. Staged validation

1. T0: schema, hash, row count, timestamp, sample-rate, split-leakage and negative-control validation.
2. T1: characterize sensor noise, calibration uncertainty, mounting/orientation, clock offset/drift and repeated-measurement variance.
3. T2: controlled low-energy course trials after independent safety review; use repeated measures and counterbalanced order where suitable.
4. T3: naturalistic mission data spanning stops, grades, curves, surfaces and rider experience.
5. T4: external replication with held-out routes, riders and vehicle architectures.

Set cohort size using variance/power analysis, not by copying a small study.

## 8. Claim discipline

Synthetic data proves software contract only. Published-derived data reproduces only source-limited information. Measured evidence is only as strong as calibration, protocol, sample design and data quality. A validated model applies only within its validated domain. Vehicle safety or competitor-superiority claims require matched physical tests, uncertainty bounds and independent review.
