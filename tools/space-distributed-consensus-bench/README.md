# Correlation-aware distributed information fusion and finite-round consensus

This is the first executable linear-Gaussian slice of [#8331](https://github.com/Luminous-Dynamics/symtropy/issues/8331), under the wider network/measurement programme in #8329.

## The shared-prior double-counting failure

For common prior information `(Lambda0, eta0)` and conditionally independent sensor evidence increments `(DeltaLambda_i, Deltaeta_i)`, the centralized information oracle is:

`Lambda* = Lambda0 + sum_i DeltaLambda_i`

`eta* = eta0 + sum_i Deltaeta_i`

Each local posterior includes the same prior:

`Lambda_i = Lambda0 + DeltaLambda_i`

`eta_i = eta0 + Deltaeta_i`

Summing local posteriors without correction yields `N Lambda0 + sum DeltaLambda_i`, counting the prior N times. The exact common-prior correction is:

`sum_i Lambda_i - (N-1) Lambda0`

and similarly for the information vector. The correction is valid only when the common-prior identity and the independent-evidence assumptions are established. A mismatched prior identity is a hard rejection.

## Unknown cross-correlation

When cross-correlation between local estimates cannot be certified, summing posterior information is not justified. The benchmark separately evaluates multi-agent Covariance Intersection (CI): a deterministic grid search over the four-agent weight simplex maximizes log-determinant information with nonnegative weights summing to one.

CI is intentionally not expected to match the independent-measurement centralized oracle. Its purpose is conservative fusion under unknown cross-correlation. The fixture checks that its covariance dominates the centralized covariance in the positive-semidefinite order for this controlled example.

## Distributed information consensus

Each agent initializes a 5-value evidence state:
- `DeltaLambda_00`
- `DeltaLambda_01`
- `DeltaLambda_11`
- `Deltaeta_0`
- `Deltaeta_1`

Agents exchange these evidence increments through a symmetric Metropolis mixing matrix. After K rounds, each node multiplies its consensus average by N and adds the common prior once. The report includes per-agent residuals against the centralized oracle and payload accounting.

The four-agent fixtures cover line, ring, star, complete, and disconnected two-pair topologies. The sweep runs 0, 1, 2, 4, 8, 16, 32, 64 and 128 rounds. Payload accounting is 5 float64 values (40 bytes) per directed message, excluding protocol framing, headers, authentication and transport overhead. These are analytical byte counts, not measured network latency.

A disconnected graph is always reported as `NO_GLOBAL_CONSENSUS`, even if some component happens to have a small local residual.

## Frozen numerical control

The shared prior is non-diagonal:

`P0 = [[4.0, 1.2], [1.2, 2.25]]`

Four agents observe independent scalar linear measurements with different H rows and noise variances. For this exact fixture:
- naive posterior summation covariance trace is about 85.7% of the centralized oracle trace (overconfident);
- common-prior-corrected information fusion matches the centralized estimate/covariance to floating-point precision;
- CI returns a covariance strictly more conservative than the centralized independent-evidence oracle;
- complete graph consensus is exact after one round;
- connected sparse graphs converge as rounds increase;
- disconnected pairs never claim global consensus.

## Seeded truth Monte Carlo

The separate Python Monte Carlo script draws 20,000 states from the common prior and four independent scalar observations with seed 20261220. The current reference run gives:
- Centralized batch: RMSE 0.474, mean NEES 1.99, 95% coverage 95.0%.
- Prior-corrected sum: identical to centralized batch to floating-point precision.
- Naive posterior sum: RMSE 0.545, mean NEES 3.00, 95% coverage 86.3% (overconfident).
- Covariance Intersection: RMSE 0.624, mean NEES 1.16, 95% coverage 99.4% (conservative).

The Monte Carlo output includes Wilson intervals for coverage. These are seeded analytical trials, not a cislunar filter evaluation, physical sensor calibration or flight navigation result.

## Run

From the repository root:

```sh
cargo fmt --manifest-path tools/space-distributed-consensus-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-distributed-consensus-bench/Cargo.toml
cargo clippy --manifest-path tools/space-distributed-consensus-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-distributed-consensus-bench/Cargo.toml -- \
  research/spacecraft/distributed-consensus-known-answer-v0.1.json \
  > /tmp/distributed-consensus-rust.json
python -m pip install numpy==2.2.6
python3 scripts/space-distributed-consensus-challenger.py \
  --fixture research/spacecraft/distributed-consensus-known-answer-v0.1.json \
  --output /tmp/distributed-consensus-python.json
python3 scripts/space-distributed-consensus-parity.py \
  --rust /tmp/distributed-consensus-rust.json \
  --python /tmp/distributed-consensus-python.json
python3 scripts/space-distributed-consensus-monte-carlo.py \
  --fixture research/spacecraft/distributed-consensus-known-answer-v0.1.json \
  --trials 20000 --seed 20261220 \
  --output /tmp/distributed-consensus-monte-carlo.json
```

Rust uses fixed 2×2 information algebra, deterministic simplex CI search and Metropolis average consensus. Python independently uses NumPy matrix operations. The parity check compares posterior values, CI weights/PSD gap, all finite-round residuals, graph dispositions and communication payloads.

## Next steps

1. Add stale/duplicate/out-of-order packet controls and clock/ephemeris common-mode errors.
2. Add packet loss and time-varying graphs.
3. Compare consensus filters against centralized EKF and independent local filters under prior misalignment.
4. Compose evidence provenance with #8316 CR3BP measurement windows and #8329's navigation information budget.

## Scope ceiling

This is a 2D linear-Gaussian information-bookkeeping and average-consensus contract. It does not prove nonlinear EKF consistency, mixture-filter calibration, real communication latency, Byzantine resilience, cislunar navigation accuracy, or flight safety. CI's conservatism is checked only for the frozen analytic example.
