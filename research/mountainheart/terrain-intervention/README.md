# Mountainheart terrain-intervention reference benchmark v0.1

**Status:** proposed research instrument; analytical reference implementation; not a construction estimator.

## Purpose

Establish a small, dependency-free Rust reference for cut/fill accounting before adding GIS ingestion, terrain optimization, or site-specific assumptions. The benchmark makes one narrow question reproducible:

> Given a sampled terrain surface and a proposed planar design surface, what are the cut and fill volumes implied by the explicitly defined piecewise-planar mesh?

This is deliberately not a slope-stability, foundation, retaining-wall, drainage, ecological-impact, haulage, compaction, shrink/swell, or cost model.

## Mathematical model

- Input is a regular node grid with `nx >= 2`, `ny >= 2`, positive finite `dx_m` and `dy_m`, and row-major elevations in metres.
- Each rectangular cell is split into two triangles along the fixed `p00 -> p11` diagonal.
- The terrain is the piecewise-linear surface through those triangles.
- The design surface is `z_d(x,y) = a*x + b*y + c`.
- Signed depth is `d(x,y) = z_terrain(x,y) - z_d(x,y)`.
- Cut is the integral of `max(d, 0)` over the horizontal plan area.
- Fill is the integral of `max(-d, 0)` over the horizontal plan area.
- The signed reference integral is computed independently from the unclipped triangles.

For a linear depth field over a triangle, the integral is triangle area multiplied by the mean of its three vertex depths. The positive and negative portions are integrated by clipping the triangle at `d = 0` and triangulating the resulting convex polygon. Thus results are exact for this triangulated model, subject to floating-point arithmetic.

The conservation diagnostic is:

`abs(signed_reference_volume - (cut_volume - fill_volume))`

It is a numerical consistency check, not a physical conservation-of-mass claim. It should be near floating-point roundoff for valid inputs.

## Analytical fixtures

| Case | Grid / terrain | Design | Expected result |
|---|---|---|---|
| Flat zero | 2x2, all nodes 10 m | z=10 m | cut=0, fill=0 |
| Constant fill | 1 m x 1 m cell, all nodes 0 m | z=2 m | fill=2 m3 |
| Constant cut | 2 m x 3 m cell, all nodes 5 m | z=2 m | cut=18 m3 |
| Matching plane | 2x2 nodes sampled from z=x+2y | z=x+2y | cut=0, fill=0 |
| Mixed-sign | 1 m x 1 m cell, node depths [1,-1,-1,-1] | z=0 | cut=1/12 m3, fill=5/12 m3, signed=-1/3 m3 |

The tests also reject malformed dimensions, wrong elevation counts, non-finite values, and invalid grid spacing.

## Run

From the repository root:

```sh
cargo test --manifest-path research/mountainheart/terrain-intervention/Cargo.toml
cargo run --quiet --manifest-path research/mountainheart/terrain-intervention/Cargo.toml --bin mountainheart-terrain-reference
cargo fmt --manifest-path research/mountainheart/terrain-intervention/Cargo.toml -- --check
cargo clippy --manifest-path research/mountainheart/terrain-intervention/Cargo.toml --all-targets -- -D warnings
```

The executable emits a deterministic JSON summary for the built-in fixtures. No external crates are required.

## Explicit limitations

1. The fixed diagonal is part of the model. A different triangulation can produce different results for non-planar sampled terrain; diagonal sensitivity must be studied before comparing real sites.
2. The grid is assumed to represent the terrain faithfully. Survey accuracy, interpolation uncertainty, breaklines, cliffs, overhangs, and vertical datum are outside this crate.
3. The design is a single plane, not a building pad, stepped terrace, road, retaining system, or 3D grading design.
4. No topsoil stripping, unsuitable material, swell/shrink, compaction, moisture, reuse, haul distance, stockpile, or disposal is represented.
5. All valid grid cells are analyzed. There is no footprint or no-disturbance mask in v0.1.
6. No geotechnical or ecological acceptability is inferred from a small cut/fill value.
7. Results are analytical for the mesh, not surveyed, independently reviewed, commissioned, or physically verified.

## Next research gates

- Add a second diagonal and compare diagonal sensitivity on curved synthetic surfaces.
- Add explicit analysis masks and boundary semantics without silently treating missing cells as zero.
- Add volume uncertainty from elevation error bounds and grid resolution.
- Add terrain-to-design comparison for stepped pads and multiple grading regions.
- Add independent cross-checks against a trusted GIS / civil-earthworks implementation using shared synthetic fixtures.
- Only then ingest a real DEM or survey, retaining source, CRS, vertical datum, resolution, accuracy, timestamp, and transformation provenance.

## Claim ceiling

Passing unit tests establishes agreement with the stated analytical model for the tested cases. It does not establish survey accuracy, real-world cut/fill accuracy, buildability, geotechnical safety, environmental acceptability, regulatory compliance, or superiority to commercial civil-engineering software.
