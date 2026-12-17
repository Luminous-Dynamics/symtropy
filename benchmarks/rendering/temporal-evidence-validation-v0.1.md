# Temporal evidence reference validation — 0.1

## Local authoring host

- Linux x86_64
- GCC 14.2.0
- Clang 17.0.0
- Rust/Cargo/rustfmt: unavailable locally
- Naga/wgpu/GPU: unavailable locally

## Rust model

- Engine-neutral package: symtropy-temporal-evidence, edition 2024, Apache-2.0 OR MIT.
- 29 authored unit tests across the base model and advanced module.
- Includes covariance/observation-noise validation (including zero-variance cross-covariance rejection), calibrated mean and covariance, conformal finite-sample rank, Hessian moment propagation, multimodal mixture priors, surface-identity posterior, midpoint rejection and explicit 16-hypothesis capacity enforcement.
- Rust unit tests are not claimed compiled or executed locally. The branch adds a focused workflow and a root CI test step to compile and run them with Rust 1.96.0.

## Joint correspondence/noise C++ reference

- 9 synthetic scenarios; 256 independent evaluation episodes per scenario.
- 8,192 residuals for motion-model fit and 8,192 separate residuals for coverage validation.
- GCC 14.2.0 and Clang 17.0.0 strict C++20 warnings-as-errors builds passed.
- GCC/Clang result CSVs are byte-identical and match the checked-in result fixture.
- Both compilers passed reduced ASan/UBSan smoke runs (4 evaluation episodes and 1,024 fit samples per scenario).

## Higher-order/conformal C++ reference

- Gaussian and 5%-contamination motion residual populations.
- 4,096 model-fit samples, 4,096 separate conformal-score samples and 32,768 evaluation samples per population.
- Gaussian chi-square coverage in the contaminated population was 96.87%; split-conformal marginal score coverage was 99.24%. Conformal accepted 84.82% of labelled contaminants, proving marginal coverage is not semantic correspondence correctness.
- Three local-quadratic radiance regimes; 500,000 samples each. Second-order weighting nearly matches the empirical-moment optimal linear coefficient in the test model; it materially helps curvature-dominated and mixed anisotropic regimes and adds little in the gradient-dominated regime.
- GCC/Clang result CSVs are byte-identical.
- Both compilers passed reduced ASan/UBSan smoke runs (512 fit/score samples and 1,000 curvature samples per scenario).

## Claim boundary

These are deterministic statistical CPU experiments with synthetic residuals, known local derivatives and controlled current/history noise moments. They do not establish renderer integration, GPU cost, image quality on game captures, or superiority to DLSS/FSR/XeSS/STAR-NT. The conformal result assumes exchangeability, and the second-order result assumes a local quadratic radiance response with approximately Gaussian coordinate error.


## Multimodal correspondence reference

- Two- and three-mode synthetic residual populations; 8,192 model-fit samples, 8,192 independent score-calibration samples, and 32,768 evaluation samples per scenario.
- The single global Gaussian accepts the deliberately unsupported midpoint between two surface modes in 100% of the test cases.
- The mode-preserving mixture rejects the midpoint by mixture-density score; the expected-surface posterior independently rejects it.
- Genuine mode acceptance after the conformal score and 0.90 identity-posterior gates: 98.98% (bimodal) and 98.92% (trimodal).
- Wrong identity acceptance on genuine samples: 0% in both controlled scenarios.
- GCC/Clang strict C++20 output is byte-identical to the checked-in fixture.
- GCC and Clang reduced ASan/UBSan runs passed separately.
- This does not estimate mixture count or fit modes from renderer data; modes and identities are supplied to the scorer. GPU cost and candidate overflow are not measured.

- The mode-preserving Rust model now rejects empty hypothesis sets and explicit overflow above 16 modes; no silent truncation is permitted in the reference API.


## Sparse hypothesis storage estimator

- C++ storage-budget estimator compiled with GCC 14.2.0 and Clang 17.0.0 using strict C++20 warnings-as-errors.
- Outputs are byte-identical and match the checked-in 36-row fixture.
- The accounting model assumes the current CPU reference record size of 56 bytes per extra hypothesis, a 4-byte active-pixel index, and a 1-bit/pixel ambiguity mask. It excludes alignment, allocator metadata, scratch buffers, synchronization and history storage; the GPU record may be packed differently.
- At 1080p with 10% ambiguous pixels and two extra hypotheses, the sparse CPU-reference-layout estimate is 23.19 MiB versus 221.48 MiB dense.
- At 1440p under the same configuration, the estimate is 41.22 MiB versus 393.75 MiB dense.
- This is arithmetic storage budgeting only, not a measured GPU allocation or bandwidth result.
