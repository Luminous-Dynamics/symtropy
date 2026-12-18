# Symtropy Oceans: finite-volume reference kernel v0.1

**Status:** draft research implementation submitted for review.  
**Claim ceiling:** one-dimensional scalar discrete identities only.

## Why this slice

The repository already has symtropy-fluid, but its current force calculation
contains explicit placeholders and the package is not in the root workspace.
It is an SPH-oriented scaffold, not a qualified ocean-circulation solver. The
Oceans programme should not imply otherwise or build geophysical claims on
unfinished pressure/viscosity terms.

This first native Rust slice is a separate symtropy-oceans domain crate. It
implements two small operators with explicit discrete contracts:

1. piecewise-constant finite-volume remapping across non-aligned partitions;
2. cell-average update from signed face fluxes and declared source rates, with
   an auditable inventory budget.

The crate is standard-library-only. This keeps the numerical reference
independent of visualization, GPU, Bevy, data ingest, and model-training
layers. Geometry and physical units must be supplied explicitly by future
layers.

## Discrete contracts

For cell averages q_i on one-dimensional edges x_i:

    I(q) = sum_i q_i (x_(i+1) - x_i).

Remapping must preserve this integral to floating-point tolerance for a common
source/target domain. The remapper performs overlap integration, not point
interpolation.

For face fluxes positive toward increasing x:

    q_i' = q_i - dt (F_(i+1/2) - F_(i-1/2)) / dx_i + dt S_i.

The inventory identity is:

    I(q') - I(q) = dt (F_left - F_right) + dt I(S).

The tests challenge closed-domain telescoping and open-boundary accounting.
Incomplete face-flux or source vectors are rejected rather than silently
replaced with zero.

## What this does not establish

- 2-D/3-D or spherical finite-volume geometry;
- C-grid staggering or vector-invariant momentum discretization;
- well-balanced pressure-gradient treatment;
- stratification, Boussinesq/compressible equations, turbulence closure, sea ice,
  waves, wetting/drying, estuaries, rivers, or biogeochemistry;
- stability, convergence order, positivity preservation, or real-ocean accuracy;
- compatibility or performance equivalence with MOM6, MPAS-Ocean, NEMO,
  FESOM2, or Oceananigans;
- forecast skill or observational validation.

A globally closed inventory can still arise from physically wrong local fluxes.
A separate local interface/profile diagnostic and independent physical tests
are required. Conservation residual is necessary but not sufficient.

## Validation plan

The new crate is a root workspace member. Existing CI runs formatting,
workspace invariants, Clippy and workspace checks. A specific CI step runs the
crate tests under the pinned repository Rust toolchain. Exact-head formatting,
Clippy and test completion are required; queued or missing runs are not passes.

Next numerical work:

1. Add 2-D Cartesian face/area/volume representation and verify telescoping
   divergence over arbitrary connected cell complexes.
2. Add nonorthogonal and curvilinear geometry with explicit metrics.
3. Add C-grid staggered fields and discrete kinetic-energy / potential-vorticity
   diagnostics before momentum forecast claims.
4. Establish a remap-divergence commuting test on manufactured nested meshes.
5. Add wet/dry and partial-cell negative controls with explicit bathymetry and
   wet-mask lineage.
6. Reproduce a matched low-cost case from an established model before beginning
   the Agulhas regional evaluation.

## Competitive interpretation

Conservative remapping and finite-volume flux accounting are established
techniques; Symtropy is not claiming to invent them. MOM6 uses a C-grid and
generalized vertical-coordinate/ALE formulation. Oceananigans maintains a
public performance dashboard with advection, closure, grid, precision and
resolution sweeps. Our opportunity is to create small, independently tested,
repository-native operators composable with Oceans evidence and qualification,
then extend them only where matched experiments expose a specific weakness.

## References

- MOM6 overview: https://www.gfdl.noaa.gov/mom-ocean-model/
- MOM6 generalized vertical coordinates: https://mom6.readthedocs.io/en/main/General_Coordinate.html
- Oceananigans performance dashboard: https://numericalearth.github.io/OceananigansBenchmarks/
- Argo data access: https://www.argodatamgt.org/DataAccess.html
- SWOT ocean data products: https://www.aviso.altimetry.fr/en/data/products/sea-surface-height-products/global
