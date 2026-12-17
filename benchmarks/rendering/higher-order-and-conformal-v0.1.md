# Higher-order and conformal temporal evidence — 0.1

## Why this extension exists

The original joint model calibrates the mean and covariance of motion residuals, projects coordinate uncertainty through the first radiance derivative, and includes current/history observation-noise cross-covariance. Two assumptions remain limiting:

1. A Gaussian chi-square threshold can under-cover when motion residuals are heavy-tailed or contaminated.
2. A first-order radiance expansion can underestimate error on high-curvature texture or material response.

This increment tests two extensions independently.

## A. Split-conformal correspondence score calibration

The protocol keeps three disjoint cohorts:

- fit cohort: estimate residual mean and covariance;
- score cohort: compute nonconformity scores and the conformal upper threshold;
- evaluation cohort: measure marginal score coverage and contaminant acceptance.

The finite-sample rank is ceil((n + 1) * (1 - alpha)). If the rank exceeds the score cohort size, the threshold is infinity; the sample does not support the requested tail probability.

| Population | Fixed Gaussian chi-square(2) 99% coverage | Split-conformal coverage | Contaminant acceptance: Gaussian | Contaminant acceptance: conformal |
|---|---:|---:|---:|---:|
| Gaussian | 98.91% | 98.99% | n/a | n/a |
| 5% contaminated | 96.87% | 99.24% | 37.27% | 84.82% |

The Gaussian cutoff under-covers the contaminated evaluation population. Conformal calibration brings marginal coverage near the target, but accepts 84.82% of labelled contaminants. This is expected: conformal calibration covers the exchangeable score distribution; it is not a semantic mismatch classifier. A production gate still needs an explicit downstream loss or correspondence-quality target.

## B. Second-order radiance uncertainty

For local radiance expansion with gradient g, symmetric Hessian H, motion-error mean mu and covariance Sigma, the estimated channel mean shift is:

b = gᵀ mu + 0.5 * (tr(H Sigma) + muᵀ H mu)

For approximately Gaussian coordinate error, the estimated variance is:

V = (g + H mu)ᵀ Sigma (g + H mu) + 0.5 * tr((H Sigma)^2)

These terms augment the first-order radiance uncertainty. A minimum-MSE linear history coefficient uses V + b² alongside current/history noise variances and their cross-covariance.

500,000 Monte Carlo samples per scenario:

| Scenario | Fixed 0.72 MSE | First-order MSE | Second-order MSE | Empirical-moment optimum MSE | First-order weight | Second-order weight |
|---|---:|---:|---:|---:|---:|---:|
| Gradient dominated | 0.00729172 | 0.00227872 | 0.00227852 | 0.00227852 | 0.12972 | 0.12661 |
| Curvature dominated | 0.01214020 | 0.00521663 | 0.00236316 | 0.00236316 | 0.42395 | 0.07597 |
| Mixed anisotropic | 0.05771610 | 0.00309698 | 0.00246808 | 0.00246807 | 0.09152 | 0.01611 |

In this local quadratic model the second-order moments nearly reproduce the empirical-moment optimal coefficient. The gain is substantial in curvature-dominated and mixed anisotropic cases, and negligible in the gradient-dominated case. Therefore Hessian evaluation should be selective rather than mandatory at every pixel.

## Execution

- GCC 14.2.0 and Clang 17.0.0 strict C++20 builds passed (-Wall -Wextra -Wpedantic -Werror).
- GCC and Clang output CSVs are byte-identical.
- GCC and Clang AddressSanitizer/UndefinedBehaviorSanitizer reduced smoke runs passed.
- The Rust crate adds five tests for conformal rank/validation and second-order moment behavior. Root CI runs cargo test -p symtropy-temporal-evidence.

## Limits and required next tests

This is a synthetic statistical reference, not a renderer benchmark. The conformal test uses an exchangeable calibration/evaluation distribution; it does not solve scene shift or semantic mismatch. The curvature test uses a local quadratic radiance model and approximately Gaussian coordinate errors. Neither test measures GPU cost.

Next tests must include sequence/scene shifts, non-Gaussian and multimodal motion residuals, empirically labelled wrong-point matches, Hessian-estimation noise, nonquadratic HDR texture, motion quantization, disocclusion and contributor birth/death. Compare quality gains against gradient/Hessian generation cost, buffers, bandwidth, p95/p99 time and energy.
