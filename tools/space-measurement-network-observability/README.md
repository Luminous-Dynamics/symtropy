# Dynamic measurement diversity and observer-network observability benchmark

This benchmark is the first executable slice of [#8329](https://github.com/Luminous-Dynamics/symtropy/issues/8329).

It uses a planar, known-observer, constant-velocity relative-motion model. The state is:

`x = [r_x, r_y, v_x, v_y]`

with the exact state-transition matrix:

`Phi(t) = [[I, t I], [0, I]]`.

The state metric is explicit: `z=[r_x/L,r_y/L,v_x*T/L,v_y*T/L]`, with frozen reference length and time. Range and range-rate rows are whitened by their separately declared standard deviations, then stacked and analyzed by direct one-sided Jacobi SVD.

## Measurement derivatives

For relative position `rho = r - r_observer`, range `d = ||rho||`, and `u = rho/d`:

- Range: `h_range = d`, instantaneous Jacobian `[u^T, 0]`.
- Range-rate: `h_rate = u^T v`, with position derivative `(v-u(u^T v))^T/d` and velocity derivative `u^T`.

Each instantaneous row is multiplied by the exact constant-velocity STM to obtain sensitivity to the initial state. The benchmark computes the entire arc-prefix spectrum, time-to-full-rank and condition trajectory.

## Frozen controls

| Scenario | Snapshot / arc expectation |
|---|---|
| Two non-collinear observers, range only | Snapshot rank 2/4 |
| Same two observers, range + range-rate | Snapshot rank 4/4 |
| Two observers, range-only dynamic arc | Rank 2/4 at t=0; rank 4/4 after t=1 |
| One observer, range-only dynamic arc | Maximum rank 3/4; one rotational gauge remains |
| Collinear observers and radial target motion | Maximum rank 2/4; cross-track state remains unobservable |

The single-observer case is deliberate: a longer tracking arc does not magically resolve every symmetry. The collinear case is a stronger geometry failure. The multi-observer dynamic case shows the complementary value of arc length and observer diversity.

## Run

From the repository root:

```sh
cargo fmt --manifest-path tools/space-measurement-network-observability/Cargo.toml -- --check
cargo test --manifest-path tools/space-measurement-network-observability/Cargo.toml
cargo clippy --manifest-path tools/space-measurement-network-observability/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-measurement-network-observability/Cargo.toml -- \
  research/spacecraft/measurement-network-observability-known-answer-v0.1.json \
  > /tmp/measurement-network-rust.json
python -m pip install numpy==2.2.6
python3 scripts/space-measurement-network-observability-challenger.py \
  --fixture research/spacecraft/measurement-network-observability-known-answer-v0.1.json \
  --output /tmp/measurement-network-python.json
python3 scripts/space-measurement-network-observability-parity.py \
  --rust /tmp/measurement-network-rust.json \
  --python /tmp/measurement-network-python.json
```

## Scope ceiling

This is a planar analytical measurement/STM contract. It is not an orbital dynamics reproduction, unknown-observer navigation filter, distributed consensus filter, posterior consistency result, cislunar safety proof, or flight validation.

It establishes the numerical semantics needed for later comparison of:
- arc length versus range-rate;
- added observers versus added modalities;
- centralized versus decentralized fusion;
- observer/clock uncertainty and correlated information;
- communication budget versus estimation accuracy.

The CR3BP extension composes with #8316 after this controlled benchmark passes.
