# Space range observability benchmark

This standalone crate evaluates a small synthetic, local **angles-only bearing Fisher-information matrix (FIM)** known-answer fixture for CFI-Space issue [#8310](https://github.com/Luminous-Dynamics/symtropy/issues/8310).

It is the executable first slice of [#8308](https://github.com/Luminous-Dynamics/symtropy/issues/8308). It does not replace #7929's resolved-target SE(3) FIM or implement an orbital propagator.

## Model boundary

- Target follows a constant-velocity Cartesian model.
- Observer positions are fixed and known in one inertial frame.
- Measurement is a unit line-of-sight vector with isotropic tangent-plane angular noise.
- State coordinates are dimensionless: z = [r0/L, v0*T/L].
- FIM is evaluated locally at the known-answer truth state.
- No target-attitude, photometric, clock, observer-ephemeris, orbital-perturbation or sensor-model uncertainty is included.

The benchmark intentionally uses only three analytical controls:

| Scenario | Expected local rank | Expected nullity | Meaning |
|---|---:|---:|---|
| Single observer, transverse motion | 5 | 1 | Joint positive scaling of initial position and velocity leaves all bearings unchanged |
| Single observer, constant line of sight | 4 | 2 | Range and radial-speed directions remain unobservable |
| Two observers, known transverse baseline | 6 | 0 | The idealized known baseline breaks the single-observer scale gauge |

The rank threshold is relative to the largest singular value and is frozen in the JSON fixture. The Rust evaluator performs a one-sided Jacobi SVD directly on the whitened sensitivity matrix; it does not form the Gramian before computing the spectrum. The receipt includes all six singular values, the upper triangle of the dimensionless FIM, nullity and scale-gauge residual. The independent Python challenger uses NumPy/LAPACK SVD, providing a different numerical algorithm. It does not reduce observability to trace or determinant.

## Run

From the repository root:

```sh
cargo fmt --manifest-path tools/space-range-observability-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-range-observability-bench/Cargo.toml
cargo clippy --manifest-path tools/space-range-observability-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-range-observability-bench/Cargo.toml -- \
  --fixture research/spacecraft/range-observability-known-answer-v0.1.json
python -m pip install numpy==2.2.6
python3 scripts/space-range-observability-challenger.py \
  --fixture research/spacecraft/range-observability-known-answer-v0.1.json
```

The Rust evaluator and NumPy/LAPACK challenger independently assemble the sensitivity matrix and compute its spectrum using different SVD algorithms. The dedicated workflow compares the quantized FIM and singular-value reports byte-for-byte.

## Interpretation ceiling

This is a synthetic local-linearization test of a constant-velocity bearing model. FIM rank is not global identifiability, a posterior covariance, calibrated coverage, estimator accuracy, a flight dynamics model, or evidence that a relative-orbit action is safe. The next research increment should add independently qualified orbital state-transition models and uncertain observer geometry only after this small fixture remains stable.
