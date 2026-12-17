# NEREID preliminary engineering research

This directory contains a deliberately scope-limited, reproducible screening model and architecture records for NEREID SKYSEA: a proposed system comprising HAVEN (ocean-going residential vessel), AETHER (hybrid airship), SWIFT (local VTOL) and SKYPORT (prepared-site/service network).

## Important status

This is a research package, not a vehicle design, flight-control system, stability analysis, certification substantiation, or manufacturing definition. All geometry and mass inputs marked as illustrative are hypotheses. No CAD, CFD, FEA, wave-basin, flight, or certification results are implied.

## Package

- `screening/`: dependency-free Rust library for transparent first-order physics calculations.
- `ARCHITECTURE_AND_DECISIONS.md`: system boundary and architecture decision records.
- `BENCHMARKS_AND_VERIFICATION.md`: comparable metrics and verification gates.
- `SOURCES_AND_OPEN_QUESTIONS.md`: references, evidence caveats, and unresolved design questions.

## Run

```bash
cargo test --manifest-path research/nereid/screening/Cargo.toml
cargo run --manifest-path research/nereid/screening/Cargo.toml
```

The crate is an independent nested Cargo workspace. It does not modify the Symtropy root workspace or engine crates.

## Governing rules

1. A unit test establishes code behaviour for that test; it does not validate physical fidelity.
2. Aerostatic support is calculated against dry vehicle mass using the density difference between displaced ambient air and lifting gas.
3. Gas mass is reported separately and included in gross mass. It must not be subtracted twice.
4. Atmospheric inputs include pressure, temperature, humidity, cell temperature/pressure and helium mole fraction.
5. The ideal-gas and prolate-spheroid models are screening approximations only.
6. Unknown, non-finite, or physically invalid inputs fail closed.
7. Permanent installed mass, removable mission payload, consumables, occupants, and transferable payload must be accounted exactly once.

## Robust-envelope screen

`screening/src/robust.rs` evaluates a deterministic 128-corner envelope over dry mass and atmospheric/cell bounds, sizes a fixed helium volume to the largest corner requirement, then reports the resulting support, free-lift and ground-reaction range. It is not Monte Carlo reliability analysis and does not model correlated weather or unmodelled nonlinear physics.

See `RESEARCH_UPDATE_2026-12-17.md` for recent literature translation and current programme decisions.

## Ballonet-aware model and MDO research

`static_support_state_with_ballonets` explicitly accounts for ballonet-air mass and external displacement under a simplified envelope-volume assumption. See `BALLONET_MDO_AND_MATERIALS_RESEARCH.md` for limitations, slosh model requirements, envelope coupon qualification, dynamic MDO and comfort research.

## Equivalent ballonet slosh mode

`screening/src/slosh.rs` adds a single-degree-of-freedom linear equivalent slosh mode using an RK4 integrator with at least 50 substeps per undamped natural period and per viscous damping time constant. Effective mass, damping and stiffness are calibration inputs. This is a modal building block only: not a nonlinear free-surface model, not a multi-compartment coupling model, and not coupled to airship 6-DOF dynamics.

Run the additional examples:

```bash
cargo run --manifest-path research/nereid/screening/Cargo.toml --example robust_sweep
cargo run --manifest-path research/nereid/screening/Cargo.toml --example ballonet_slosh
```

## Coupled 6-DOF / ballonet acceleration kernel

`screening/src/coupled6dof.rs` solves the instantaneous linearized generalized-acceleration system for a caller-supplied symmetric positive-definite 6x6 body mass matrix and up to 12 equivalent ballonet modal coordinates. It includes translational and lever-arm rotational coupling. Modal coordinates are assumed independent/diagonal (normally one dominant mode per compartment); cross-coupled modes require full modal mass/damping/stiffness matrices. It returns accelerations only; the caller must supply external wrenches and integrate states. It omits nonlinear aero/hydro terms, Coriolis/gyroscopic terms, variable-mass derivatives, and fluid/structural dynamics.

See `COMPETITIVE_BASELINE_AND_INTEGRATION.md` for ADaPT and STRATOS comparisons and the benchmark-first integration plan.

See `COUPLED_6DOF_AND_COMPETITIVE_BASELINE_v19.md` for the coupled acceleration equations, ADaPT/STRATOS comparison, new thermal sensitivity work and v1.9 execution status.
