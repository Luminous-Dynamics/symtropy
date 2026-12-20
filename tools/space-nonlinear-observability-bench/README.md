# Space nonlinear observability contract benchmark

This standalone crate validates the numerical and semantic boundary between:
- first-order local sensitivity;
- covariance-conditioned sigma-point regression (SP-EOG style);
- second-order directional response (HOG style);
- globally indistinguishable branches under the same nonlinear observation.

It is the executable first slice of [#8313](https://github.com/Luminous-Dynamics/symtropy/issues/8313), informed by López, Kulik & McMahon, *Observability Considerations for Cislunar Angles-Only Relative Navigation*:
https://hanspeterschaub.info/Papers/Lopez2026.pdf

## Explicit model

The fixture uses the analytic scalar observation:

`h(x) = a x + b x^2 + noise`

with a Gaussian belief `x ~ N(m, P)` and measurement standard deviation `sigma`.

Its exact local derivatives are:
- `h'(m) = a + 2 b m`
- `h''(m) = 2 b`

The benchmark computes:
- whitened first-order response `fo = |h'(m)| / sigma`;
- sigma-point-regression effective sensitivity from a Van der Merwe 3-point rule;
- whitened second-order response `so = |h''(m)| / sigma`;
- direction-specific linearity-breakdown scale `epsilon* = 2 fo / so`;
- covariance/curvature exposure `eta = gamma sqrt(P) / epsilon*`;
- an exact quadratic alias partner `x2 = -a/b - x1`, where `h(x2) = h(x1)`.

The zero, finite, unbounded and undefined epsilon cases are different typed dispositions. An undefined or unbounded radius is never serialized as a fabricated finite number.

## The key negative control

For `h(x)=x^2` at mean `m=0` with a symmetric Gaussian:
- first derivative is zero;
- symmetric sigma-point regression is also zero;
- second derivative is nonzero;
- positive and negative states remain exactly measurement-indistinguishable.

The correct output is therefore: first-order null, second-order informative, and **RETAIN_BOTH**. Curvature reveals that a linearization is insufficient; it does not establish global uniqueness.

## Run

From the repository root:

```sh
cargo fmt --manifest-path tools/space-nonlinear-observability-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-nonlinear-observability-bench/Cargo.toml
cargo clippy --manifest-path tools/space-nonlinear-observability-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-nonlinear-observability-bench/Cargo.toml -- \
  --fixture research/spacecraft/nonlinear-observability-known-answer-v0.1.json
python3 scripts/space-nonlinear-observability-challenger.py \
  --fixture research/spacecraft/nonlinear-observability-known-answer-v0.1.json
```

The Rust and Python implementations independently compute the scalar sigma-point regression, derivative, curvature, alias and typed dispositions. The workflow compares quantized reports byte-for-byte.

## Scope ceiling

This is an analytic scalar contract test, not a CR3BP relative-orbit model, operational estimator, calibrated probability model, or navigation safety result. Its purpose is to prevent semantic mistakes before the tools are extended to vector-valued measurement maps and spacecraft nonlinear dynamics.
