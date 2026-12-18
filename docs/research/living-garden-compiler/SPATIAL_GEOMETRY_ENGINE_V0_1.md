---
title: Spatial Geometry Engine
version: 0.1
status: prototype-specification
date: 2026-12-18
---

# Spatial Geometry Engine v0.1

## Purpose

Provide a deterministic, dependency-free first geometry gate for household garden layouts. It answers a narrow question: do proposed rectangular reserved envelopes fit within a surveyed rectangular site envelope and remain separated from one another under declared clearances?

It does not determine whether the property is legally buildable, whether a garden is safe, or whether an unrecorded feature is absent.

## Coordinate contract

- Every coordinate and dimension is expressed in metres.
- All geometry in one evaluation uses one right-handed, site-local metric frame.
- The caller supplies a non-empty coordinate_frame_id linked to survey provenance, origin, axis orientation, and the transformation from the source CRS.
- Heading is radians counter-clockwise from local positive X.
- This module does not convert latitude/longitude, UTM, cadastral parcels, or other CRSs.
- Do not mix elevations, map-grid coordinates, screen pixels, and site-local plan coordinates.

The geometry kernel currently supports an axis-aligned rectangular site boundary. Irregular or multipart property boundaries must not be approximated by a rectangle and presented as exact. They require a later polygon implementation with validated topology and hole semantics.

## Feature model

Every spatial feature has:
- stable non-empty identifier;
- center point;
- physical/mature width and depth;
- heading;
- non-negative edge clearance.

The feature's reserved envelope is a rectangle expanded by its clearance on all four local edges. This is conservative at corners relative to a rounded circular buffer. For mature trees, the supplied footprint must represent the relevant mature canopy/root/access envelope, not merely the nursery pot. For paths and work zones, width/depth must represent the required clear usable envelope. Fixed obstacles such as walls, tanks, sheds, pipes, and utility access zones must be included in the feature inventory.

## Evidence gates

A geometrically clear result is emitted only when:
1. boundary survey review is PASS; and
2. required fixed-feature/obstacle inventory review is PASS; and
3. no feature violates the site boundary clearance; and
4. no two reserved envelopes overlap.

FAIL on an evidence gate or any geometric conflict produces BLOCKED. UNASSESSED evidence with no known conflict produces UNASSESSED, never CLEAR. A conflict remains BLOCKED even when other survey evidence is unknown.

PASS must mean a reviewer has checked the actual survey/inventory and its provenance. It must not mean that data was entered into a form.

## Algorithm

- Validate finite coordinates, dimensions, heading, and clearances.
- Reject zero/negative physical dimensions and duplicate IDs.
- Build the four corners of each clearance-expanded oriented rectangle.
- Check every corner against the site's inset boundary rectangle.
- Compare every pair of expanded oriented rectangles with the separating-axis theorem (four local rectangle axes).
- Normalize issues by stable feature IDs so the report is invariant to input feature insertion order.
- Use a 1e-9 m tolerance only for floating-point roundoff. This is not a statement about survey accuracy.

The pairwise phase is O(n²). This is appropriate for small household layouts; spatial indexing is a later optimization and must preserve exact results.

## Deliberate exclusions

- arbitrary polygons, holes, concave boundaries, and parcel topology;
- round/capsule footprints and true Euclidean clearance buffers;
- elevation, terrain, slope, drainage, visibility, shadow, and solar-ray calculations;
- root-zone competition or biological interaction;
- legal easements, fire access, building regulations, and underground utility detection;
- construction tolerances or a survey-accuracy certificate;
- autonomous placement or work authorization.

No CLEAR result is a construction permit or proof of suitability. It is only a pass for the geometry and evidence contract implemented here.

## Verification plan

The v0.1 test suite covers:
- separated footprints;
- exact clearance-envelope contact;
- overlap reports with stable IDs;
- rotated rectangle intersection;
- rotated boundary containment;
- unknown obstacle inventory fail-closed behavior;
- conflict precedence over unassessed evidence;
- duplicate IDs;
- zero dimensions;
- non-finite heading.

The exact v0.1 validation result is recorded in [SPATIAL_GEOMETRY_VALIDATION_REPORT_V0_1.md](SPATIAL_GEOMETRY_VALIDATION_REPORT_V0_1.md): 37 Rust unit tests, two fixture integration tests, and 277/277 static plus seeded randomized cases independently matched with Shapely 2.1.2 / GEOS 3.13.1 on commit `1704df442ffb6e7e2727a96138f0eb69237b6f7c`.

Further tests should expand the frozen corpus with adversarial near-tangencies, randomized near-parallel angles, extreme magnitudes, and alternate geometry classes. Translation, quarter-turn rotation, and stable feature-permutation invariants are already covered by Rust unit tests. Do not extrapolate this result beyond the rectangular v0.1 contract.

## Upgrade path

1. Polygon site boundaries with robust predicates and explicit holes.
2. Polygonal/round keep-out zones and true distance queries.
3. Terrain/grade and drainage catchments from surveyed elevations.
4. Sun/shadow horizons and seasonal solar geometry.
5. Accessibility and maintenance reach envelopes.
6. Multi-objective placement optimizer with a bounded, reproducible evaluation budget.
7. Field feedback that updates only parameters supported by observations.

Keep the geometry kernel separate from species suitability, legal status, water/soil safety, and Symtropy's general ecology runtime.
