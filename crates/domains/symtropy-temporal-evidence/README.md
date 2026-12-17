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

The coefficient is optimal only under its stated local-linear moment model. It is not universally optimal under unmodelled dependence, heavy tails, nonstationarity, nonlinear radiance variation or calibration shift.

## Important integration contract

- Covariance and gradient must use the same coordinate space and units.
- Motion calibration must use a sequence-disjoint cohort.
- The current/history cross-covariance must be estimated or independently validated; do not assume zero.
- The default Mahalanobis threshold 9.21034 corresponds to the 99th percentile of chi-square with two degrees of freedom only under an approximately Gaussian residual model.
- The crate is a CPU/statistical reference. It does not implement a render pass, temporal storage, a neural model or GPU scheduling.

See the repository benchmark and research note for the paired synthetic results and limitations.
