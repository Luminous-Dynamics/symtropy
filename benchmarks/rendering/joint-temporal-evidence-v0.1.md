# Joint temporal correspondence and observation-noise experiment — 0.1

## Research question

When should a renderer reuse historical information, and at what weight, when motion is biased or anisotropically uncertain, radiance varies spatially, and current/history observation noise is correlated?

The experiment separates wrong-point correspondence from ordinary observation noise.

## Compared methods

- C0: current-only.
- F0: fixed history coefficient 0.72.
- N0: gradient-projected motion variance using the reported covariance, but assuming zero mean motion bias, zero current/history observation covariance, and no outlier gate.
- H0: fixed 0.72 with a 0.25-pixel Euclidean residual gate.
- J1: fit motion residual mean/full covariance on a disjoint calibration cohort; include current/history observation-noise cross-covariance; project uncertainty through local RGB gradients; penalize systematic radiance bias; reject 2-D Mahalanobis outliers at 9.21034 (chi-square(2) 99th percentile under a Gaussian residual model); clamp history coefficient to 0.90.

## Synthetic protocol

- Image domain: 64 × 32 samples on an analytic, spatially varying scene-linear RGB signal.
- Calibration cohort: 8,192 independent Gaussian motion residuals per scenario.
- Coverage validation cohort: 8,192 new residuals per scenario.
- Temporal image evaluation: 256 independent episodes per scenario, 2,048 pixels each.
- Motion residuals use Box–Muller Gaussian sampling and full 2×2 covariance with anisotropy/correlation; one scenario adds systematic mean bias.
- Observation noise is Gaussian RGB noise with known current/history correlation.
- Local gradients are finite-difference estimates of the analytic signal.
- Statistical unit: complete episode. Confidence intervals are episode-level paired normal intervals; pixels are not counted as independent observations.

## Main results

| Scenario | Current-only MSE | Fixed 0.72 MSE | Naive independent MSE | Hard gate MSE | Joint calibrated MSE | Joint vs fixed |
|---|---:|---:|---:|---:|---:|---:|
| Isotropic low | 0.00089956 | 0.00065581 | 0.00049901 | 0.00065322 | 0.00050069 | 23.64% |
| Anisotropic horizontal | 0.00089977 | 0.00094174 | 0.00057753 | 0.00076246 | 0.00057677 | 38.74% |
| Anisotropic vertical | 0.00090157 | 0.00220533 | 0.00074361 | 0.00086327 | 0.00073792 | 66.52% |
| Correlated diagonal | 0.00089839 | 0.00169219 | 0.00069070 | 0.00083668 | 0.00068709 | 59.38% |
| Underreported covariance | 0.00090106 | 0.00256244 | 0.00092487 | 0.00087922 | 0.00075561 | 70.50% |
| Overreported covariance | 0.00090003 | 0.00109237 | 0.00067439 | 0.00081456 | 0.00060744 | 44.38% |
| Systematic mean bias | 0.00090153 | 0.00109186 | 0.00062118 | 0.00085589 | 0.00061186 | 43.95% |
| Positive temporal noise correlation | 0.00089950 | 0.00109013 | 0.00083117 | 0.00095379 | 0.00081407 | 25.31% |
| Negative temporal noise correlation | 0.00089973 | 0.00069402 | 0.00037157 | 0.00063809 | 0.00036934 | 46.77% |

J1 reduces episode-paired MSE versus fixed 0.72 blending by 23.64%–70.50%. It is **not best in every case**: in the isotropic-low case, naive independent-gradient weighting gives MSE 0.000499006 versus J1 0.000500693 (J1 is approximately 0.34% worse than N0).

## Calibration coverage

On the independent validation cohort, calibrated 95% Mahalanobis coverage ranged from 94.74% to 95.34%; calibrated 99% coverage ranged from 98.73% to 99.08%. Deliberately underreported covariance had raw 95% coverage of 48.78%; after calibration it was 95.10%. Deliberately biased motion had raw 95% coverage of 63.53%; after calibration it was 95.29%.

## Interpretation limits

The C++ reference assumes known analytic radiance, exact local gradients, known per-scenario current/history noise correlation, disjoint calibration/evaluation cohorts drawn from the same distribution, and locally linear radiance over the motion footprint. It does not include camera cuts, disocclusion, topology/LOD transitions, contributor birth/death, transparency, refraction, volumetrics, GPU execution, or renderer integration.

The result motivates a real adapter/calibration experiment; it does not establish a win over DLSS, FSR, XeSS, STAR-NT or any production renderer.
