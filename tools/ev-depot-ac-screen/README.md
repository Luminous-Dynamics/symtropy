# EV Depot AC Screen v0.1

A dependency-free Rust reference for a **balanced positive-sequence radial constant-PQ AC power-flow screen**. It is scoped as an independent feasibility gate for depot charging studies under [#2139](https://github.com/Luminous-Dynamics/symtropy/issues/2139); it is not a complete distribution-system simulator.

## Run

```bash
cargo fmt --manifest-path tools/ev-depot-ac-screen/Cargo.toml -- --check
cargo test --manifest-path tools/ev-depot-ac-screen/Cargo.toml --locked
cargo clippy --manifest-path tools/ev-depot-ac-screen/Cargo.toml --all-targets --locked -- -D warnings
```

## Inputs and sign conventions

- Three-phase base power in MVA.
- Line-to-line base voltage in kV.
- Positive-sequence branch R/X in ohms per phase.
- Bus P/Q positive for consumption; negative for generation/injection.
- Branch ampacity in three-phase line amperes.
- Slack voltage in per-unit, angle fixed at zero.
- Slack-bus injection must be zero; source P/Q/S is solved from the downstream network.
- Branches must be directed outward from one slack bus to form a rooted radial tree.

## Solver and outputs

The backward/forward sweep iterates constant-PQ bus currents and branch voltage drops. It reports per-bus voltage magnitude/angle, branch-current magnitude/loading, source P/Q/S, transformer apparent-power loading and series resistive losses. Convergence and feasibility are separate states. Non-finite intermediate arithmetic rejects rather than yielding a feasible result.

The charging screen evaluates a finite set of candidate active-power increments at one bus. A caller must provide explicit branch/transformer loading ceilings and voltage headroom. The returned selected value is exact only over that candidate grid and this balanced model. The grid is resource-bounded to 100,001 candidates.

## Independent balanced cross-check

The isolated CI includes a pinned `pandapower==3.5.6` comparison on the three-bus balanced fixture. It compares bus voltages, branch currents, source P/Q and real losses against the Rust reference. This is a balanced positive-sequence cross-check only; it does not validate phase unbalance or real depot data.

Run locally with:

```bash
cargo run --locked --manifest-path tools/ev-depot-ac-screen/Cargo.toml --example base_case > /tmp/ev-depot-rust-result.json
python -m pip install -r tools/ev-depot-ac-screen/requirements-crosscheck.txt
python tools/ev-depot-ac-screen/scripts/crosscheck_pandapower.py --rust-result /tmp/ev-depot-rust-result.json
```

## Hard boundaries

- Non-convergence is `IndeterminateNonConvergence`, never a pass.
- Voltage, branch thermal and transformer limits are hard, non-compensatory gates.
- Reverse source power is signed; line thermal loading uses current magnitude.
- No hidden default reserve percentage exists.
- A finite-difference loss factor is not a DLMP; this crate does not compute nodal market prices.
- The safety screen is an offline planning/evaluation function, not a charger controller.

## Exclusions

No unbalanced phases, neutral, phase mutual coupling, transformer vector groups/taps, regulators, capacitor banks, inverter Volt/VAR controls, short-circuit/protection, harmonics, thermal transients, topology switching, AC-OPF, settlement, tariff or grid-connection approval. No live dispatch control is provided.

The next validation step is a matched external-engine comparison on this balanced fixture, then phase-aware validation on version-pinned IEEE 13/34/123-node feeders using OpenDSS, pandapower and/or PowerModelsDistribution.
```
