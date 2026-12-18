# Exact rectangular-prism forward operator — v0.2

Date: 17 December 2026

## Scope and coordinate contract

The new standalone Rust module evaluates the Newtonian acceleration of one homogeneous, axis-aligned rectangular prism.

- Coordinates: local Cartesian easting, northing, elevation-positive-up, metres.
- Prism bounds: west < east, south < north, bottom < top.
- Density contrast: kg/m³.
- Outputs: east, north and **down-positive** vertical acceleration, mGal.
- Constants: G = 6.67430×10⁻¹¹ m³ kg⁻¹ s⁻²; 1 m/s² = 10⁵ mGal.

The public interface is `Prism`, `Observation`, `GravityVectorMgal`, and `prism_gravity_mgal` in `rust/src/prism.rs`.

## Numerical method

The implementation evaluates the closed-form rectangular-prism corner antiderivatives. For negative logarithm arguments, it uses the conjugate identity to reduce cancellation. Terms with zero coefficients are omitted before evaluating logarithms, preserving symmetry on coordinate planes. Non-finite inputs, invalid bounds and singular corner/edge-extension evaluations fail explicitly.

The public function is only a forward operator. It does not apply latitude, free-air, Bouguer, terrain, tidal, drift, datum, regional-field or instrument corrections.

## Validation evidence

The Python reference is compared to an independent 24-point tensor Gauss–Legendre integral of Gρ(source−observation)/r³:

- 17 prism/observation cases;
- 51 component comparisons;
- maximum absolute difference: 9.2371×10⁻¹⁴ mGal;
- mean absolute difference: 1.5413×10⁻¹⁴ mGal.

Metamorphic controls include centre/off-axis reference values, horizontal reflection, density linearity and sign, translation invariance, adjacent-prism superposition, and source-free finite-difference Jacobian symmetry/zero trace.

The Rust implementation includes nine unit tests. This local execution environment has no Cargo/Rust compiler, so those tests require the updated exact-head GitHub workflow. The prior PR head's CI success does not qualify this new code.

A pinned Harmonica 0.7.0 / Choclo 0.3.1 parity test compares east, north and down-positive vertical acceleration at canonical and randomized external points. It is skipped locally without Harmonica; do not report parity as passed until the updated CI job succeeds.

## Limitations

- Axis-aligned prisms only; no rotated polyhedra, tesseroids or terrain mesh.
- No gravity-gradient tensor yet.
- No inversion or posterior inference.
- Analytic corner formula is not defined at all prism-edge/vertex singular configurations; those cases fail closed.
- The local quadrature test validates the Python expression against numerical integration; it does not compile or execute the Rust binary.
- The Harmonica comparator is a planned external parity lane until its updated CI run completes.
- NOAA vertical sign/CRS semantics remain unresolved. No historical station is transformed or passed to this operator by this change.
