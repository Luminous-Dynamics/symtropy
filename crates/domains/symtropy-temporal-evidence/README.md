# symtropy-temporal-evidence

An engine-neutral Rust reference for calibrated temporal correspondence and history weighting.

The crate separates four terms that conventional temporal accumulation often collapses into one confidence heuristic:

1. Motion residual mean and full 2×2 covariance in a declared canonical-coordinate system.
2. Local scene-linear radiance gradients, projecting coordinate uncertainty into radiance error.
3. Systematic correspondence bias, which contributes squared radiance bias.
4. Current/history observation-noise covariance, because temporally adjacent samples are not necessarily independent.

For current measurement variance Vc, history measurement variance Vh, centered current/history noise covariance C, motion-induced radiance variance Vm = E[g^T Sigma g], and systematic bias contribution B2 = E[(g^T mu)^2], the unconstrained minimum-MSE linear history coefficient is:

w = (Vc - C) / (Vc + Vh + Vm + B2 - 2C)

The implementation validates covariance positive-definiteness and observation-noise positive-semidefiniteness, estimates residual moments from a calibration cohort, rejects Mahalanobis outliers, and clamps accepted history weight to an explicit policy ceiling.

The first-order coefficient is optimal only under its local-linear moment model. The advanced second-order API adds curvature terms under an approximately Gaussian coordinate-error model. Neither model is universally optimal under unmodelled dependence, distribution shift, higher-order radiance variation or calibration drift.

## Important integration contract

- Covariance and gradient must use the same coordinate space and units.
- Motion calibration must use a sequence-disjoint cohort.
- The current/history cross-covariance must be estimated or independently validated; do not assume zero.
- The default Mahalanobis threshold 9.21034 corresponds to the 99th percentile of chi-square with two degrees of freedom only under an approximately Gaussian residual model.
- The crate is a CPU/statistical reference. It does not implement a render pass, temporal storage, a neural model or GPU scheduling.

See the repository benchmark and research note for the paired synthetic results and limitations.


## Advanced correspondence and radiance models

The `advanced` module adds two optional extensions:

- **Split-conformal score threshold:** fit the motion residual model on one cohort, compute nonconformity scores on a second score-calibration cohort, and evaluate on a third cohort. Under exchangeability this provides finite-sample marginal score coverage. It does not guarantee conditional coverage or semantic correspondence correctness. In the contaminated-motion probe, a conformal threshold restored marginal coverage but accepted many labelled contaminants; acceptance/loss must be measured separately.
- **Second-order radiance jet:** per-channel gradient plus symmetric Hessian. For approximately Gaussian coordinate error, the second-order local expansion includes curvature-induced mean shift and the quadratic-form variance term `0.5 * tr((H Sigma)^2)`. Use `assess_history_with_jet` where curvature is material; retain first-order weighting where the extra derivative and runtime cost do not pay for themselves.

The local quadratic experiment found substantial improvements in curvature-dominated and mixed anisotropic cases, but little gain in a gradient-dominated case. Hessian estimation is therefore a candidate for selective activation, not an unconditional per-pixel requirement.


## Multimodal motion hypotheses

The `mixture` module represents more than one plausible motion field without collapsing the alternatives into a broad single Gaussian. Each hypothesis contains a positive prior, a 2-D residual mean and covariance, and a persistent surface identity.

For a sampled residual, the module computes a log-sum-exp mixture-density score and a posterior over surface identities. History is reusable only when both a held-out conformal score threshold and a separately calibrated expected-surface posterior threshold pass.

This matters at occlusion boundaries and repeated textures: the mean of two valid motion modes can lie between both surfaces. The mixture-density score rejects unsupported locations, while the identity posterior prevents one surface from borrowing another surface's history.

The synthetic bimodal/trimodal probe retained 98.98% / 98.92% of genuine mode samples while a single Gaussian accepted the impossible midpoint in 100% of the test cases. The mixture rejected those midpoints. This is a constructed proof-of-mechanism, not a real-renderer quality or GPU-cost result.


The reference hypothesis set is bounded to 16 modes per sample. Higher candidate counts return an explicit overflow error; adapters must not silently drop or merge different surface identities. The production renderer may use a smaller adaptive budget and record overflow frequency.


The first GPU-facing capacity policy is bounded to 16 hypotheses per sample. The sparse storage benchmark retains the dominant surface in the existing G-buffer path and allocates extra hypothesis records only for pixels marked ambiguous. The reference estimator assumes 56 bytes per hypothesis, 4 bytes per sparse pixel index, and a 1-bit/pixel mask. This is a CPU-reference-layout estimate, not a GPU byte-layout claim; actual GPU packing, tile-local buffers, scratch, alignment and synchronization must be measured.
