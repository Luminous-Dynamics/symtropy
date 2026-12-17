# Multimodal temporal correspondence integration — 0.1

## Why a mixture is not just a larger covariance

A pixel near an occlusion, repeated texture, motion boundary or disocclusion can have multiple plausible motion explanations. Collapsing those alternatives into one global mean/covariance can place the mean between the real surface locations. A Gaussian ellipse then treats the unsupported midpoint as a plausible correspondence.

## Representation

A MotionHypothesis contains:

- persistent surface identity;
- prior probability;
- canonical-coordinate motion residual mean;
- full 2-D covariance in the same canonical-coordinate units.

MotionHypothesisSet normalizes positive priors, validates every covariance as SPD, and evaluates the full mixture density using log-sum-exp.

## Two independent acceptance conditions

1. Mixture-density nonconformity score must pass a held-out split-conformal threshold.
2. Posterior probability summed over all modes belonging to the expected persistent surface identity must exceed a separately calibrated semantic-risk threshold.

The first provides marginal score coverage under exchangeability. The second checks whether the expected surface is actually supported by the observations. Do not use one as a substitute for the other.

A surface may own multiple modes, for example after non-rigid deformation or uncertain surface mapping. Its posterior is the sum of those mode probabilities. A different surface identity must never inherit its history.

## Renderer integration

The render adapter remains responsible for generating candidate motion hypotheses, stable surface identity and canonical point anchors. This crate does not invent a GMM or estimate the number of modes. It scores a bounded set supplied by the renderer/flow stage.

The existing Bevy render graph and render-evidence receipt contracts remain authoritative. A future GPU implementation must measure:
- candidate count per pixel and overflow;
- bytes per candidate and lookup bandwidth;
- log-sum-exp / posterior evaluation cost;
- p50/p95/p99 latency;
- false expected-surface acceptance and true-surface rejection;
- sequence-level image error and ghost area-time.

Do not silently merge modes when capacity is exceeded. Preserve identity, or fall back to the established single-mode conservative path with an explicit ambiguity reason.

## Required adversarial scenes

- Two surfaces moving in opposite directions at a hard occlusion boundary.
- Repeated texture with two valid optical-flow modes.
- Three contributors with unequal prior probabilities.
- A low-prior but correct surface mode.
- Two hypotheses belonging to one persistent surface.
- A midpoint between two modes that belongs to neither surface.
- Mode birth/death, topology/LOD transition and camera cut.
- Calibration/evaluation sequence shift.

The synthetic benchmark shows the global Gaussian accepts the deliberately impossible midpoint while the mode-preserving model rejects it. That is a controlled demonstration, not a production result.


The initial CPU reference is bounded to 16 hypotheses per sample. If the renderer sees more candidates, it must report overflow and use an explicit conservative fallback. It must not silently merge different contributor identities.


The first GPU-facing capacity policy is bounded to 16 hypotheses per sample. The sparse storage benchmark retains the dominant surface in the existing G-buffer path and allocates extra hypothesis records only for pixels marked ambiguous. The reference estimator assumes 56 bytes per hypothesis, 4 bytes per sparse pixel index, and a 1-bit/pixel mask. This is a lower-bound memory model; actual tile-local buffers, scratch, alignment and synchronization must be measured.
