# Vector-valued covariance-conditioned SP-EOG / HOG benchmark

This is the six-state analytic contract benchmark for [#8321](https://github.com/Luminous-Dynamics/symtropy/issues/8321). It advances the scalar quadratic fixture in #8315 to a full correlated six-dimensional belief and six-dimensional measurement.

## Model and purpose

The benchmark uses:

`h(x) = A x + 1/2 [x^T Q_1 x, ..., x^T Q_6 x]^T`

with a Gaussian belief `x ~ N(m, P)`, full symmetric positive-definite state covariance `P`, and full symmetric positive-definite measurement covariance `R`.

For n=6, the Van der Merwe unscented transform evaluates 2n+1 = 13 sigma points. The full covariance is factored as `P = L L^T`; points are generated using the columns of `sqrt(n+lambda) L`. The implementation does not diagonalize P and does not replace it with an axis-aligned approximation.

The weighted state/measurement cross-covariance is:

`P_xz = sum_i w_c(i) (chi_i - m) (h(chi_i) - zbar)^T`

The effective regression Jacobian is obtained by solving `P X = P_xz` with two triangular solves and taking `D = X^T`. It never explicitly forms `P^-1`.

For this quadratic map and symmetric sigma-point set, the independent analytic Jacobian is:

`J(m) = A + stack_i(Q_i m)^T`

SP-EOG regression should reproduce this exact Jacobian to floating-point tolerance. Measurement whitening uses a Cholesky solve with the full R, then direct SVD of `R^(-1/2) J`; the implementation does not use eigenvalues of a formed FIM for the spectral calculation.

## Higher-order directional diagnostics

For a unit direction u:

- `fo(u) = ||R^(-1/2) J u||`
- `c(u)_i = u^T Q_i u`
- `so(u) = ||R^(-1/2) c(u)||`
- `epsilon*(u) = 2 fo(u) / so(u)`, with explicit ZERO / FINITE / UNBOUNDED / UNDEFINED dispositions
- `sigma_P(u) = sqrt(u^T P u)`
- `eta(u) = 3 sigma_P(u) / epsilon*(u)`, with explicit unbounded and undefined cases

HOG is evaluated along all six right singular vectors and four frozen sphere probes. These ten directions are diagnostic probes only; they do not certify the global maximum curvature over the unit sphere.

## Frozen scenarios

1. **Correlated SPD full rank:** full off-diagonal P and R, nonzero mean, nonlinear cross terms.
2. **Near-degenerate full rank:** one deliberately weak linear direction, retained as full rank under the declared numerical threshold.
3. **Rank-five pure-even alias:** the sixth measurement is quadratic in x[5]. States +a e[5] and -a e[5] produce identical measurements; local curvature exists, but the branch policy must return RETAIN_BOTH.
4. **Curvature away from the weakest first-order direction:** the weakest linear direction is x[0], while the strongest second-order response is deliberately placed on x[1]. This prevents the implementation from assuming that least-observable first-order directions are automatically the most nonlinear.

## Run

From the repository root:

```sh
cargo fmt --manifest-path tools/space-vector-sp-eog-hog-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-vector-sp-eog-hog-bench/Cargo.toml
cargo clippy --manifest-path tools/space-vector-sp-eog-hog-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-vector-sp-eog-hog-bench/Cargo.toml -- \
  research/spacecraft/vector-sp-eog-hog-known-answer-v0.1.json \
  > /tmp/vector-sp-eog-hog-rust.json
python -m pip install numpy==2.2.6
python3 scripts/space-vector-sp-eog-hog-challenger.py \
  --fixture research/spacecraft/vector-sp-eog-hog-known-answer-v0.1.json \
  --output /tmp/vector-sp-eog-hog-python.json
python3 scripts/space-vector-sp-eog-hog-parity.py \
  --rust /tmp/vector-sp-eog-hog-rust.json \
  --python /tmp/vector-sp-eog-hog-python.json
```

The Rust implementation uses fixed-size arrays, Cholesky factorization/triangular solves and a one-sided Jacobi SVD. The independent challenger uses NumPy Cholesky and LAPACK SVD. The parity checker compares raw numerical receipts with declared tolerances and compares right-singular projectors rather than signed vectors, because singular-vector sign is arbitrary.

## Validation and claim ceiling

A passing result validates only the analytic six-state quadratic measurement contract, its covariance conditioning and the implementation parity. It does not establish:
- a calibrated posterior or correct mixture-filter mode probabilities;
- global identifiability from local first/second derivatives;
- cislunar orbit propagation or the paper's CR3BP results;
- flight sensor performance, closed-loop navigation improvement, maneuver safety or mission readiness.

The alias control is intentionally conservative: curvature never authorizes branch pruning when two hypotheses produce the same measurement.
