# Multimodal temporal correspondence experiment — 0.1

## Failure mode

A single Gaussian can summarize a multimodal motion residual distribution with a broad covariance ellipse whose mean lies between valid modes. That mean can be a location where no surface correspondence exists. A large covariance is not an adequate substitute for preserving discrete correspondence alternatives.

## Model

Each motion hypothesis carries:

- persistent surface identity;
- prior probability;
- 2-D canonical-coordinate residual mean;
- full symmetric positive-definite 2-D covariance.

For residual r, the mixture density is p(r) = sum_k pi_k N(r; mu_k, Sigma_k). A held-out split-conformal threshold is applied to the negative twice-log mixture density. Separately, posterior mass is summed by persistent surface identity. History is accepted only when both the mixture score and the expected surface posterior pass their configured thresholds.

The score threshold provides marginal mixture-density coverage under exchangeability. The identity posterior is a separately calibrated semantic decision rule; it is not implied by conformal coverage.

## Synthetic protocol

- Two scenarios: symmetric bimodal and unequal-prior trimodal.
- 8,192 samples for model fit, 8,192 separate samples for conformal score calibration, and 32,768 evaluation samples per scenario.
- Gaussian per-mode residuals with narrow covariance and spatially separated means.
- Compare one global Gaussian with chi-square(2) 99% threshold against a mode-preserving mixture with conformal density threshold and 0.90 expected-surface posterior threshold.
- Evaluate genuine-mode acceptance, an impossible midpoint between the first two modes, and wrong-identity acceptance for otherwise valid samples.

## Results

| Scenario | True-mode acceptance: global Gaussian | True-mode acceptance: mixture + identity | Impossible midpoint: global accepts | Impossible midpoint: mixture density accepts | Impossible midpoint: expected identity accepts | Wrong-identity acceptance |
|---|---:|---:|---:|---:|---:|---:|
| Bimodal symmetric | 99.59% | 98.98% | 100% | 0% | 0% | 0% |
| Trimodal unequal | 96.59% | 98.92% | 100% | 0% | 0% | 0% |

The midpoint is deliberately labelled as surface 11 even though it lies between different surface modes. The global Gaussian accepts this point because it sits near the global mean. The multimodal density and surface posterior both reject it.

## Execution

GCC 14.2.0 and Clang 17.0.0 strict C++20 warnings-as-errors outputs are byte-identical. Separate reduced ASan/UBSan smoke runs also pass. Source and exact CSV are included in the repository.

## Limitations

This is a constructed two-/three-mode Gaussian benchmark with known modes and persistent identities, not a production renderer capture. It does not estimate the number of modes, fit a GMM from real flow fields, model temporal mode birth/death, or measure GPU storage/search cost. In a real renderer, candidates must be tied to the renderer's surface IDs and canonical anchors. A high mixture density must never authorize reuse of a different contributor's history.

The next tests must add overlapping modes, a low-prior but correct mode, scene shifts, topology/LOD changes, occlusion, candidate truncation, and a mode-estimation baseline. Measure false identity acceptance, wrong-point radiance loss, history coverage, bytes/pixel, lookup cost and p99 latency.


The Rust reference enforces a maximum of 16 hypotheses per sample. Empty sets and overflow are explicit errors. This bounds the reference data structure; it does not qualify any particular GPU storage strategy.
