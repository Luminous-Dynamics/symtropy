# symtropy-oceans

A deterministic Rust reference crate for conservative finite-volume operators.
The base finite-volume operators are one-dimensional and scalar:
conservative remapping of piecewise-constant cell averages and a finite-volume
update driven by declared face fluxes and cell source rates.

This is **not** a general circulation model, three-dimensional ocean solver,
data-assimilation system, or forecast product. It is a numerical foundation
whose invariants can be tested before adding spherical geometry, full C-grid
momentum, stratification, wetting/drying, turbulence closures, or observations.

A separate `mimetic` module adds a first 2-D oriented cell-complex operator for
depth-integrated water transport. It exposes a cell-centred metric divergence
and advances water depth with the same area/face-length/incidence operator.
`RectilinearGrid2d` now derives cell areas, face lengths, face centres, and
canonical +x/+y unit normals from nonuniform Cartesian coordinate edges; its
face-orientation reversal keeps geometry normals and incidence signs in sync.
Manufactured cases cover uniform x/y throughflow on a nonuniform rectangular
mesh, sinusoidal and quadratic streamfunction flows, and constant-divergence
linear expansion. A frozen machine-readable mesh/flux fixture is checked by a
Rust test. It remains a topology/metric conservation kernel, not a full C-grid
momentum scheme or a geometric mesh validator.

## Scope and conventions

- Edges are finite, strictly increasing coordinates defining contiguous cells.
- Each value is a cell average over the corresponding interval.
- Face fluxes are signed positive in the increasing-coordinate direction.
- Source rates are per unit coordinate length per unit time.
- The coordinate is an abstract one-dimensional measure, not longitude,
  latitude, or physical distance until a geometry layer supplies metrics.
- Accumulation order is deterministic; compensated sums reduce, but do not
  eliminate, floating-point roundoff.
- Invalid or incomplete input returns an error. Missing fluxes are never
  silently replaced by zero.

## Operators

Conservative remapping integrates source/target cell overlaps and divides by
target-cell measure. The report includes source and target inventories and
their absolute residual.

The finite-volume update is:

    q_i(t + dt) = q_i(t)
                  - dt / width_i * (F_(i+1/2) - F_(i-1/2))
                  + dt * S_i

Boundary exchange is dt * (F_left - F_right); source exchange is the
integrated source rate times dt. The closure residual compares observed
inventory change against these declared exchanges.

Conservation does not prove that a flux is physically correct. A constant but
wrong face flux can conserve perfectly. Local flux profiles, constitutive
physics, stability, accuracy, and observation agreement require separate tests.

## Tests

    cargo test --locked -p symtropy-oceans --all-targets
    cargo clippy --locked -p symtropy-oceans --all-targets -- -D warnings
    cargo fmt --all -- --check

Tests include non-aligned remap partitions, deterministic randomized partition
pairs, domain mismatch and invalid-input controls, telescoping internal fluxes,
open-boundary exchange, source accounting, nonuniform-cell cases, 2-D internal
face cancellation, cell-centred divergence, manufactured streamfunction and
linear-expansion fields, rectilinear metric/normal derivation, geometric face
orientation covariance, invalid coordinate-edge controls, discrete divergence
theorem, nonuniform metric use,
discrete boundary exchange, constant-state periodic flow, orientation and
permutation invariance, a frozen mesh/flux manifest, and invalid/non-manifold
topology.
These tests verify discrete identities; they do not establish real-ocean
accuracy.

## Next steps (not implemented here)

1. Generalize the one-dimensional measure to explicit cell volumes and face
   areas on 2-D/3-D curvilinear and spherical meshes.
2. Add vector momentum and C-grid staggering contracts; scalar tracer remapping
   is not a momentum scheme.
3. Verify discrete divergence/remap commutation on manufactured meshes.
4. Add wet/dry masks, partial cells, bathymetry and open-boundary conditions.
5. Compare with MOM6, MPAS-Ocean, NEMO, FESOM2 and Oceananigans only under
   matched grids, forcing, precision, boundaries and verification cohorts.
6. Integrate observational uncertainty and provenance as a separate layer.
