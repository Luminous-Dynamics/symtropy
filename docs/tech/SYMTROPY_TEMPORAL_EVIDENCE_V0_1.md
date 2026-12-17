# Symtropy temporal evidence: integration and research contract

## Role in the rendering architecture

The temporal-evidence crate is an engine-neutral statistical model. It is not a renderer, denoiser, neural network, frame generator, or replacement for DLSS/FSR/XeSS. It consumes correspondence and radiance statistics produced by an adapter, and returns an explicit reuse decision plus a history coefficient.

Integration should follow the existing Bevy-owned render graph and the engine-neutral render contract. It must not introduce a second render graph, a direct wgpu renderer, or a new rendering scheduler.

The current render-contract and render-evidence work should remain authoritative for backend profiles, resource receipts and paired benchmark captures. This crate contributes an algorithm and per-sample statistics, not another competing receipt schema.

## Data contract

Every value entering the model must state its coordinate system and units.

- Motion residual: current canonical surface coordinate minus reprojected history canonical coordinate.
- Covariance: full symmetric 2x2 covariance in the exact same coordinate system and units as the residual.
- Residual mean: fitted systematic motion bias in that same coordinate space.
- Radiance gradient: per-channel scene-linear radiance derivative with respect to the same coordinates.
- Radiance Hessian: per-channel symmetric second derivative, only when its estimate is valid.
- Observation noise: current variance, history variance and centered current/history cross-covariance, in linear-radiance units squared.
- History epoch: camera/reset epoch, surface identity/generation, chart revision, material/illumination/exposure revisions, contributor identity and frame age. The statistical coefficient cannot make an invalid identity or stale epoch valid.

Unknown units, unknown chart revisions, stale calibration, malformed covariance, or missing dependencies must fail closed or fall back to current-only reconstruction.

## Calibration protocol

Use three independent cohorts:

1. **Fit cohort:** estimate motion-residual mean and covariance.
2. **Score cohort:** compute nonconformity scores after fitting; calculate the split-conformal threshold.
3. **Evaluation cohort:** measure coverage, semantic false-history acceptance, radiance error and image quality.

Do not fit a residual model and report coverage on the same samples. Keep calibration/evaluation sequences disjoint by scene, not merely by frame. Recalibrate by hardware/runtime, renderer version, quality mode and scene regime when evidence shows these factors shift the residual distribution.

Split conformal gives marginal coverage under exchangeability. It does not guarantee conditional coverage, correct correspondence, or low loss for every accepted sample. Report contaminant/outlier acceptance separately.

## Selective second-order activation

The first-order gradient model remains the low-cost baseline. The Hessian path should only activate where a measured curvature/uncertainty score predicts a meaningful reduction in temporal error.

Candidate policy:

- compute a low-cost first-order estimate;
- estimate curvature only in tiles/pixels with large projected motion variance or high local curvature proxies;
- compare the second-order history coefficient with the first-order coefficient;
- skip Hessian work where the predicted coefficient delta or expected MSE reduction is below a calibrated minimum;
- measure Hessian acquisition, storage, bandwidth and GPU cost in the total budget.

The quadratic formula assumes approximately Gaussian coordinate error and a locally quadratic radiance response. It is not a universal bound for discontinuities, visibility edges, alpha-coverage changes or higher-order texture.

## First Bevy integration milestone

1. Add a small validation scene with controlled surface identity, known current-to-previous motion and reference captures.
2. Expose canonical point, motion residual, depth, normal, chart/material/illumination/exposure revisions and scene-linear color through a narrow adapter.
3. Record raw residual samples and calibration receipts without changing the renderer output.
4. Compare fixed history, first-order calibrated weighting, second-order weighting and conformal rejection offline.
5. Only after calibration and output parity pass should the decision affect history blending in a render pass.
6. Keep current-only and established temporal baselines available as negative controls.

## Required evidence

For each run, capture repository commit, scene/sequence hash, device/driver/API, Bevy/backend version, render/output extent, jitter, motion units/direction, depth convention, color space, pre-exposure, alpha semantics, residual calibration ID, score-calibration ID, selected cutoff, history coefficient distribution, reject reasons, p50/p95/p99 GPU time, bytes/pixel, VRAM and energy/frame.

A run missing the effective vendor path or coordinate convention is not eligible for an industry comparison.

## Stop conditions

Do not promote this model if:
- residual calibration shifts materially between scenes or camera regimes;
- conformal acceptance admits too many semantically wrong correspondences;
- Hessian estimation costs more than the quality gain it recovers;
- an established TAA/TAAU or vendor path performs better at matched total GPU cost;
- the additional statistics increase p99 latency or memory pressure beyond the target budget.

The correct result may be to use the simpler first-order model or no additional history model for a given scene class.


## Linux RTX 2070 benchmark path

The target Linux renderer should not assume Streamline is its DLSS path. NVIDIA's DLSS SDK/NGX programming guide documents Linux loading and Vulkan integration; Streamline 2.14.16's guide specifies Windows as its host environment. Investigate direct NGX DLSS Super Resolution in the Vulkan renderer and verify feature availability at run time. Benchmark Super Resolution only on RTX 2070; do not include Frame Generation or Multi Frame Generation.

The platform comparison must distinguish:
- Native NGX DLSS Super Resolution, when the driver/runtime query confirms support.
- XeSS-SR cross-vendor shader implementation, where the GPU/runtime supports the required path.
- AMD FSR 4.1.2 ML path only on supported AMD hardware. On the RTX 2070 API fallback is analytical FSR 3.1.6, and must be labelled accordingly.
- Native-resolution and spatial/temporal baselines.

Every run records the selected implementation, model/effect version, driver, API, hardware and SDK. SDK version alone is not sufficient to identify the effective path.


## Updated RTX 2070 Linux baseline

For this target, use direct NGX/DLSS Vulkan integration rather than assuming Streamline. Query effective runtime support and record the selected preset. DLSS 4.5 Super Resolution supports all GeForce RTX generations; Model M/L's second-generation transformer has a greater performance impact on RTX 20/30 because they lack native FP8. Preserve Model K as the first-generation transformer baseline. Do not mix Frame Generation into the SR lane.

AMD ML FSR Upscaling 4.1.2 is not the RTX 2070 path; the SDK falls back to analytical FSR 3.1.6 on unsupported hardware. Benchmark ML FSR 4 on an eligible AMD GPU separately.
