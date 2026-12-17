# LNR temporal reconstruction comparison matrix v0.1

**Status:** benchmark plan; no vendor or renderer result is claimed.

## Hardware/API lanes

### Lane A — Linux NVIDIA RTX 2070 (Turing), Vulkan

Run on the actual Linux workstation and record exact GPU SKU, VRAM, driver, Vulkan loader/runtime and kernel. NVIDIA's DLSS SDK documents direct NGX Linux support and Vulkan integration. Do not assume Streamline is the Linux path.

Required baselines:
1. Native-resolution reference.
2. Spatial-only baseline.
3. Engine temporal AA/TAAU baseline.
4. DLSS Super Resolution, runtime-supported model/preset. Keep Model K and second-generation Models M/L separate if selectable; RTX 20-series lacks native FP8 so M/L can have materially larger performance impact.
5. XeSS-SR 3.0.2 only if the runtime capability query confirms a supported cross-vendor implementation.
6. FSR 3.1.6 analytical path if tested via the AMD SDK fallback on unsupported NVIDIA hardware. Label it FSR 3.1.6, not ML FSR 4.

Do not benchmark DLSS Frame Generation as part of Super Resolution. The RTX 2070 lane is Super Resolution only.

### Lane B — AMD ML FSR 4.1.2

Use an eligible AMD GPU (RX 9000/7000/6000 or supported Ryzen processors, subject to SDK/driver requirements). Run the same frozen scenes, sequences, output resolution and camera paths as Lane A. Record the selected model/runtime DLL, driver version and whether the API loaded an app-shipped or driver-provided effect. Pin the effect version where supported.

This lane is where FSR 4.1.2 ML quality and cost can be fairly measured. It must not be inferred from the FSR 3.1.6 fallback on Lane A.

### Lane C — second NVIDIA generation

Where available, add a newer RTX 40/50 GPU to measure the native FP8 benefit of the second-generation DLSS 4.5 model. Keep image inputs, output resolution and the effective preset fixed. This lane isolates hardware acceleration from reconstruction algorithm changes.

## Frozen scene families

Each scene family must have a deterministic seed, versioned asset manifest, camera path, source resolution, output resolution, output/display transform and reference-frame digest.

| Scene | Stressor | Main failure metrics |
|---|---|---|
| TRANSLUCENT-CROSS-01 | Two independently moving transparent sheets cross a static high-frequency background | Cross-layer ghost area-time, wrong-layer history acceptance |
| MULTI-LAYER-DEPTH-01 | 1/2/4/8/16 overlapping contributors, varied alpha and partial screen coverage | Mode miss rate, contributor overflow, alpha leakage |
| REPEATED-TEXTURE-01 | Repeated patterns with two plausible flow modes | Wrong-surface posterior, false history accept |
| DISOCCLUSION-BIRTH-01 | Layer birth/death and foreground reveals background | Recovery frames, stale-history ghost duration |
| MOTION-CURVATURE-01 | Fine grids, foliage, hair, thin highlights and high-curvature HDR texture | Motion-residual-to-radiance error, Hessian overhead |
| CAMERA-RESET-01 | Camera cuts, fast rotation, dynamic resolution and jitter changes | Reset epoch correctness, stale camera history |
| SKIN-LOD-01 | Articulated deformation and topology/LOD mapping | Canonical point residual, mapping error, history coverage |
| SMOOTH-CONTROL-01 | Smooth static gradients and low-motion surfaces | Unnecessary rejection and smooth-scene regression |

A synthetic fixture is useful for oracle tests but cannot replace a real capture scene. Keep both.

## Required outputs

### Quality
- PSNR and MS-SSIM against fixed reference.
- LPIPS/FLIP for perceptual edge and material errors.
- ColorVideoVDP/HDR metrics when display conditions and transfer functions are calibrated.
- Per-layer and composite ghost persistence area-time.
- Disocclusion recovery frames and layer birth/death flicker.
- Thin-feature recall and alpha/coverage error.

### Correspondence and calibration
- Residual mean/covariance calibration (NEES coverage at 50/90/95/99%).
- Split-conformal score coverage on a disjoint sequence cohort.
- Semantic false-history acceptance by surface identity.
- Surface-identity posterior reliability / ECE.
- True-mode retention and wrong-mode selection.
- Selective risk-coverage curve and area under the risk-coverage curve (AURC).
- History rejection reason histogram.

Conformal marginal coverage must never be presented as semantic correspondence accuracy. Report false identity acceptance separately.

### Performance and resource
- CPU and GPU p50/p95/p99/max independently.
- Bytes/pixel/frame, total VRAM, memory bandwidth and candidate counts.
- Tile append, compaction, mixture-score and radiance-jet cost separately.
- Energy/frame and power/thermal state.
- Candidate-overflow and fallback counts.

## Proposed qualification targets (not achieved)

1. Zero wrong-identity reuse on gold negative controls.
2. <0.1% false expected-surface acceptance on a labelled held-out correspondence set, with confidence intervals.
3. Empirical residual coverage within ±1 percentage point of the declared 95%/99% marginal targets on held-out sequences.
4. At least 20% lower ghost area-time on three pre-registered mixed-motion scene families at equal total GPU time.
5. At least 10% lower sequence-level perceptual error on targeted multi-motion scenes while keeping smooth-control regression ≤2%.
6. No silent contributor/mode overflow; every overflow is counted and falls back.
7. p95 incremental cost ≤0.5 ms at 1440p for ≤4 active modes in selected pixels (stretch target, not a current measurement).
8. Report memory use against a frozen 8 GiB-class device budget; the CPU reference-layout estimate is not a GPU budget receipt.

## Statistical design

- Use sequences/scenes as independent units; frames/pixels are nested and correlated.
- Pair baseline/candidate captures from identical scene/camera/seed.
- Separate fit, score-calibration and final evaluation cohorts by scene/sequence, not by randomly splitting adjacent frames.
- Randomize run order and retain every run, including invalid/failed runs with reasons.
- Report paired sequence-level effect sizes and bootstrap confidence intervals.
- Pre-register primary metrics; hold out scene families from tuning.

## Decision rules

Promote a method only if it improves the quality/cost Pareto frontier against relevant strong baselines, survives the smooth-control set, and remains within memory/latency budgets. If a simpler temporal filter, per-pixel dominant-motion, STAR-NT-style transparency reprojection or vendor model matches it at lower cost, retain that simpler method.

No single leaderboard number is sufficient.
