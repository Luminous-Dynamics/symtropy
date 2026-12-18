# Shot-grouped simultaneous conformal calibration v0.1

**Implementation:** research/fusion-assurance/src/shot_conformal.rs  
**Status:** dependency-free finite-sample utility with authored Rust tests; CI execution pending.

## Why calibration must be shot-grouped

FEC rows represent shots, and each shot contains a temporally correlated sequence of EFIT frames and 65×65 flux maps. Treating each frame or pixel as an independent calibration sample exaggerates the effective sample size.

The correct exchangeability unit for this benchmark is the complete shot. This utility accepts one maximum standardized residual score per calibration shot:

\[
s_i = \max_{t,R,Z}\frac{|y_i(t,R,Z)-\hat y_i(t,R,Z)|}{\hat\sigma_i(t,R,Z)}.
\]

For scalar outputs, the maximum is over the selected scalar/time domain. The score definition must be frozen before examining the final evaluation set.

## Finite-sample split-conformal rank

For n independent calibration shots and target miscoverage alpha, use:

\[
k=\left\lceil (n+1)(1-\alpha)\right\rceil.
\]

Sort the per-shot scores and select the k-th order statistic. If k>n, the correct conformal quantile is positive infinity, yielding a vacuous interval rather than a false confidence claim.

For 95% nominal coverage:
- n=10 gives k=11 and an unbounded interval;
- n=19 gives k=19 and a finite interval using the maximum calibration score;
- larger calibration cohorts give less extreme quantile estimates.

The implementation returns the quantile, alpha, number of independent shots and order-statistic rank. The prediction interval is the model centre plus/minus quantile times the model-predicted scale.

## Assumptions and boundaries

The finite-sample guarantee requires exchangeability between calibration shots and future evaluation shots within the same claimed validity domain. It does not require independence between frames or pixels inside one shot because their maximum is reduced to one shot-level score.

It does not protect against:
- machine/domain shift;
- changes in diagnostic configuration or calibration;
- future operating regimes outside calibration support;
- target-label leakage in the residual definition;
- tuning the model or uncertainty scale using the conformal calibration set.

A DIII-D conformal quantile is not automatically a MAST quantile. The public FEC MAST test set contains no released target labels; do not claim empirical MAST coverage from DIII-D calibration alone.

## Recommended FEC protocol

1. Split DIII-D training shots into disjoint model-fit, uncertainty-calibration and model-selection partitions.
2. Fit the predictor and heteroscedastic scale model without using conformal calibration shots.
3. Freeze architecture, preprocessing, score definition and hyperparameters.
4. Compute one maximum standardized residual per calibration shot over all target frames and selected output coordinates.
5. Fit the conformal quantile once.
6. Freeze the complete predictor + calibration artifact and evaluate coverage/interval width on independent DIII-D shots.
7. Report nominal coverage, empirical shot-level coverage with binomial confidence interval, median/90th-percentile interval width, abstention rate and failures.
8. Treat MAST as a separate blind transfer domain. Without target labels, report OOD/uncertainty diagnostics, not measured coverage.

## Proposed targets (not measured)

- 95% nominal simultaneous shot coverage with a held-out empirical coverage gap no larger than 3 percentage points when the evaluation cohort is sufficiently large for a useful confidence interval.
- Report the full coverage-versus-width curve, not only one nominal point.
- Report coverage by operating regime, shape, density and machine wherever independent labels exist.
- No silent finite-width interval when calibration sample size is insufficient.

The objective is not simply wider intervals. The objective is calibrated coverage at the narrowest useful width, with explicit abstention where support is insufficient.
