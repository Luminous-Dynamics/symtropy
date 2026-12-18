# Fusion Equilibrium Challenge: Starter Baseline Audit and Research Bets

**Date:** 2026-12-18  
**Upstream starter pinned:** Sophelio/fusion-equilibrium-challenge-starter @ 823f6eef1f527e1b5566a8fc1e952da6e2fadf43  
**Status:** source audit complete; sample Parquet bytes not yet downloaded/inspected in this authoring environment.

## 1. What the official starter already does

The pinned upstream starter contains more than a toy baseline:

- A shot-level train/validation/test split in experiments.py. It does not randomly split adjacent timesteps across sets.
- DIII-D magnetics interpolated onto EFIT timestamps, with the upstream DIII-D Ip timebase fix applied.
- Optional Thomson-scattering features.
- PCA compression of 65×65 flux maps, fitted on training frames only.
- Linear regression, RidgeCV, random forest and sklearn MLP models.
- PyTorch SimpleMLP, convolutional decoder and lightweight U-Net decoder.
- Per-scalar Ridge regressors for EFIT scalar labels.
- A local scoring program using the competition's own copied scoring modules, with perfect and zero prediction controls.

The baseline pipeline samples a subset of DIII-D training shots, builds one feature vector per EFIT timestamp, then trains framewise models. Its input features are primarily the 21 DIII-D coil/current signals; Thomson profiles are optional. It has no recurrent/state-space temporal model in these baseline classes. It is a sound reproducible starting point, not a complete answer to the cross-machine challenge.

Important boundary: the starter's experiments.py path is DIII-D-focused. Its fixed signal list is not a sufficient MAST adapter. MAST requires its own coil map, machine geometry and Thomson channel alignment, and there is no MAST training split.

## 2. The real objective is not pixel regression alone

The official metric v3.2.0 is:

S = 0.55 R²_psi + 0.15 R²_(q95,betaN) + 0.10 (1 - D_LCFS) + 0.20 Consistency

The final two terms give 30% of the score to boundary extraction and the consistency of seven quantities derived from the predicted flux map:
R_axis, Z_axis, elongation, upper/lower triangularity, volume and internal inductance.

Therefore:
- optimise and report the official composite and all four components;
- do not equate high pixel R² with a valid equilibrium;
- do not submit separate heads for quantities the scorer derives from psi;
- submit only psi, q95 and betaN;
- avoid fixed-decimal rounding; the upstream validator documents severe losses to consistency from rounding even when flux R² remains very high.

## 3. Data-correction and integrity requirements

The official data_fixes.py is pinned and treated as an upstream dependency, not reimplemented from prose.

- DIII-D plasma-current timestamps: apply fix_d3d_ip_times per shot. Do not shift all shots indiscriminately.
- MAST core Thomson: apply align_mast_thomson_core to drop the uncalibrated extra channel and align 130 channels to 130 radii.
- Inputs are resampled to each row's actual efit_times; target EFIT frames are never interpolated.
- Shot IDs, order, dataset revision and source checksums must be preserved.
- The six local demo Parquet files are Git LFS objects. A 132-byte pointer is not an ingested Parquet file.

The pinned manifest records the exact upstream code Git blobs and all six LFS SHA-256 object IDs and byte lengths. The checkout validator refuses unmaterialized LFS pointers when run with --require-lfs.

## 4. Public state of the art and relevant prior art

### Fusion Equilibrium Challenge final results

Published 2026-11-14:
https://fusion-equilibrium-challenge.sophelio.io/results/

- Leading DIII-D composite: S = 0.997330; flux-map R² = 0.999949.
- Best MAST transfer result in the shared first place: MAST S = 0.876103 with DIII-D S = 0.922797.
- The official scorer's DIII-D admissibility gate is 0.85. The organisers explicitly noted the transfer ratio can reward a weaker DIII-D denominator and shared podium places with entries meeting a stricter DIII-D S >= 0.90 bar.

We should report absolute DIII-D and MAST scores, the ratio only as a secondary descriptor, and adopt DIII-D S >= 0.90 as our own transfer-claim floor.

### A public physics-first MAST reference

Anulum's public methods report describes a MAST zero-shot pipeline that is not simply a DIII-D neural net transferred to MAST. It combines:
- vacuum flux from the MAST coil set, using released geometry and currents;
- a plasma-current contribution fitted to measured plasma current and equal-flux constraints at equal Thomson electron temperature;
- q95 read from the resulting map;
- betaN estimated from Thomson pressure with a total/electron-pressure factor calibrated on DIII-D.

The page reports a Development-phase public-fold MAST score (not the final hidden-test result) and discloses development-fold comparisons. Its public code and archived package are valuable for a reproducible baseline comparison, not as evidence that our method has beaten it.

Method report:
https://anulum.github.io/fusion-equilibrium-challenge/METHODS_REPORT.html

### Physics-informed operator learning

Three relevant lines of prior art:

1. Bonotto et al., PlaNet (Fusion Engineering and Design, 2024), a convolutional physics-informed neural operator for Grad-Shafranov equilibrium/separatrix reconstruction:
https://doi.org/10.1016/j.fusengdes.2024.114193

2. Ding et al., Physics-informed Neural Operator Learning for Nonlinear Grad-Shafranov Equation (ICML/PMLR 2026), combining data anchors with PDE residuals and a Transformer-KAN Neural Operator. The paper reports mean relative RMSE 1.27% and millisecond inference on EXL-50U operational equilibrium data. This is a different device/task/dataset, so its number is not directly comparable to the FEC composite:
https://proceedings.mlr.press/v306/ding26w.html

3. Yoo et al. (arXiv, June 2026), cross-device Grad-Shafranov operator learning across eight analytically generated Solov'ev configurations. The paper reports sub-4% mean relative L2 error with 100 labelled target equilibria. This is useful synthetic cross-geometry evidence, not yet equivalent to zero-shot experimental transfer:
https://arxiv.org/abs/2606.15512

These works mean we should not claim novelty for "a neural operator with a Grad-Shafranov loss" in isolation.

## 5. Research bets that could create a meaningful advantage

### A. Geometry-conditioned vacuum-flux prior

Convert each coil's current and geometry into its physical contribution over the shared (R,Z) grid, using validated axisymmetric Green functions. Learn the plasma-induced residual rather than asking a network to infer the entire flux field from an unstructured vector of coil amplitudes.

Acceptance:
- vacuum-only cases agree with an independent field/equilibrium reference;
- units, winding/turn conventions and coil orientation are tested;
- coil geometry perturbations and missing channels are explicit;
- DIII-D and MAST use the same physical representation, not a fixed positional coil vector.

### B. Physics-anchored residual operator

Use a coordinate-aware operator (Wavelet/Fourier/Transformer-KAN candidates) conditioned on machine geometry, coil-derived vacuum flux and Thomson profiles. Add a Grad-Shafranov residual where the required pressure/current source representation is available and uncertainty-qualified.

Do not treat electron pressure as total pressure without an explicit ion/impurity model. A physics-only model can converge to the wrong solution branch; data-only surrogates can have severe OOD tails. The research question is how to combine independent operational labels with PDE constraints without over-constraining the wrong branch.

### C. Causal temporal equilibrium estimator

The starter regressors map one time slice to one flux map. Investigate a causal state-space or sequence operator that uses recent coil/current/profile history, with:
- no future-time leakage;
- a fixed operational latency budget;
- explicit missing-signal masks;
- prediction continuity and change-point tests;
- separate per-frame and per-shot metrics.

The goal is not smoothing away real fast events. Compare temporal models with framewise baselines and preserve fast transient error metrics.

### D. Score-aware but physically constrained training

Train only the submitted scalars q95 and betaN as separate heads. Derive the axis/shape/volume/li metrics from psi just as the official scorer does.

Research:
- differentiable soft-LCFS and shape losses;
- profile/force-balance consistency losses;
- multi-task uncertainty weighting;
- scorer-aligned validation without fitting to public-test labels.

The exact official scorer remains the authority. Differentiable approximations are training aids, not replacement metrics.

### E. Cross-machine generalization with honest uncertainty

Use multi-geometry synthetic training and DIII-D labels, then zero-shot MAST. Preserve MAST as a blind target machine. Report:
- absolute S_DIII-D and S_MAST;
- all four official score components by machine;
- predictive intervals and empirical coverage;
- OOD detection / abstention;
- error by shape, current, density and operating regime;
- failures and dropped shots.

No MAST target labels may tune, normalize or select a supposedly zero-shot model.

### F. Independent physics validation

Challenge scoring alone is not a reactor-validity result. Where lawful and available, compare predicted equilibrium against independent diagnostics, equilibrium solvers, constraints and derived physical quantities. Keep model training labels, EFIT-derived labels and independent physical measurements separate.

## 6. Benchmark ladder

| Gate | Acceptance |
|---|---|
| E0 — Upstream identity | Exact starter commit, scorer blob and data-fix blobs verified |
| E1 — Sample integrity | Six LFS objects match SHA-256 + size; Parquet schemas and upstream data-fix helpers pass |
| E2 — Scorer harness | Official local_score perfect control exactly 1.0; zeros exactly 0.0 |
| E3 — Starter baseline | Reproduce official PCA/Ridge or published released baseline on grouped held-out DIII-D shots |
| E4 — Final reproduction | Reproduce a published finalist from its code/weight/data revision before claiming improvement |
| E5 — DIII-D gain | Improve DIII-D composite under unchanged scorer and frozen shot splits |
| E6 — MAST transfer | MAST absolute S >= 0.90 while DIII-D S >= 0.90; no MAST labels in model selection |
| E7 — Robustness | Repeated seeds, diagnostic dropout, timebase perturbation, OOD calibration, uncertainty coverage |
| E8 — Physical qualification | Independent diagnostics and declared Grad-Shafranov/model validity domain |

Stretch targets (aspirational, not measured): DIII-D S >= 0.9975 and MAST S >= 0.90. Because DIII-D is already near the ceiling, the main opportunity is improving MAST absolute performance without degrading DIII-D, while reducing uncertainty and failure tails.

## 7. Immediate execution sequence

1. Clone the exact pinned starter commit with Git LFS.
2. Run validate_fec_starter_checkout.py --require-lfs; this verifies all six actual Parquet samples and applies the upstream fixes.
3. Run the upstream local_score.py perfect and zeros controls.
4. Reproduce the starter baseline on a deterministic, shot-level held-out split.
5. Reproduce at least one published finalist package from a pinned code and weight revision.
6. Implement a geometry-conditioned vacuum-flux baseline, then a physics-anchored residual operator.
7. Keep MAST blind until the model and all preprocessing choices are frozen.

The full 98-GB corpus is not required for gates E0-E2; the six LFS sample shots total about 70.6 MB. The sample shots are pipeline fixtures only, not training data for zero-shot MAST claims.

## 8. Non-claims

The starter commit, Git blobs and LFS pointer metadata have been inspected remotely. The actual LFS Parquet bytes have not yet been downloaded or decoded in this environment. No official perfect/zero scorer run, starter model run, challenge score reproduction, MAST transfer result or physical validation is claimed by this audit.


## 9. Finite-area coil prior and current allocation

The pinned starter's machine geometry now makes a stronger physics prior possible than a generic current-vector model. The FEC README documents 19 lumped DIII-D rectangles and 812 MAST conductor elements, with coil_input_column linking each geometry row to a time-series current.

The research crate contains:
- circular thin-loop Green function in circular_coil.rs;
- finite-area rectangular Green-function integration with EFIT AF skew in rectangular_coil.rs;
- AF2 explicit rejection;
- explicit total-kA-turn and per-turn-kA conventions;
- mandatory per-coil distribution weights for total-kA-turn signals.

**Important correction to the first naive adapter:** geometry row count is not proof of equal branch current. The FEC README notes MAST P2 inner/outer branches are parallel-fed. The public mapping does not by itself provide per-branch current measurements. The implementation therefore requires explicit distribution weights for each coil_name and rejects weights that are missing, negative, non-finite or do not sum to one per input column. It does not default to equal current split.

The current dictionary says:
- DIII-D F-coil signals and MAST P2–P6 shaping-coil signals are already kA·turn.
- DIII-D ECOILA and bcoil are plain kA; ECOILA turn convention is ambiguous and bcoil is toroidal.
- MAST solenoid, TF and EFPS are plain kA and are excluded from this ampere-turn adapter pending an independently justified model.
- Plasma current is kA and requires a separate plasma-current representation; it is not a PF-coil source.

The current API has a KiloamperesPerTurn option for future datasets with an explicit per-conductor-turn convention. The present FEC manifest assigns no public signal to that convention.

See:
- RECTANGULAR_COIL_GEOMETRY_AND_CURRENT_CONVENTIONS_V0_1.md
- CIRCULAR_COIL_GREEN_FUNCTION_V0_1.md
- rectangular_coil_benchmarks.csv
- rectangular_coil_negative_controls.csv

The next physical-data gate is to download and checksum the six exact LFS samples, inspect the geometry/current rows, apply official timebase fixes, and compare the vacuum field against an independent EFIT/finite-element reference. Until that is done, this is a source-level analytic kernel and a qualification protocol, not a validated machine vacuum-field reconstruction.
