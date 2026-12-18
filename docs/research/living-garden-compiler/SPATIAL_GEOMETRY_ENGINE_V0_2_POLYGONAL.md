---
title: Polygonal Geometry Engine v0.2
version: 0.2
status: prototype-specification
date: 2026-12-18
---

# Polygonal Geometry Engine v0.2

## Supported model

- Site-local right-handed metric coordinates in metres.
- One or more disjoint simple parcel components.
- One exterior ring and zero or more interior rings (holes) per component.
- Simple polygon feature envelopes for beds, trees, work zones, paths and keep-outs.
- Concave boundaries and disconnected multipart sites.
- Positive-area overlap conflicts; shared boundaries alone are allowed.
- Boundary-survey and obstacle-inventory evidence gates remain mandatory.

The caller must supply the full reserved envelope, including the relevant mature tree canopy/root/access envelope or required construction and maintenance clearance. v0.2 does not calculate polygon buffers.

## Robustness contract

- robust::orient2d supplies adaptive-precision orientation signs for segment, winding and intersection predicates.
- Input coordinates remain IEEE-754 f64; orientation predicates do not turn coordinate acquisition, coordinate transforms or constructed sample points into exact survey data.
- Explicitly closed rings are required.
- Invalid rings, self-intersections, holes outside the shell, overlapping holes, and overlapping/touching parcel components are rejected.
- Site components and holes must be topologically valid before evaluation.
- A connected feature envelope must fit wholly in one component. It may not bridge separated parcel components or pass through a hole.
- The coordinate frame must be a declared metric frame; CRS conversion and cadastral provenance remain upstream obligations.
- Supported coordinate magnitude is capped at 10,000,000 site-local metres. A project requiring a different range must define a scale/normalization contract and new fixtures.

## Evidence semantics

A CLEAR result is emitted only when:
1. the boundary survey review is PASS;
2. the required obstacle inventory review is PASS;
3. every proposed feature lies inside one parcel component and outside its holes;
4. no feature interiors overlap;
5. no feature intersects a declared keep-out interior.

UNASSESSED never becomes CLEAR. A known conflict produces BLOCKED, even when another evidence gate is unassessed. A CLEAR result is only a pass for this modeled geometry. It is not a legal boundary opinion, build permit, utility locate, drainage approval, or safety certification.

## Deliberate exclusions

- polygon buffering and exact Euclidean clearances;
- auto-repair of invalid rings;
- geodetic or cadastral coordinate transformations;
- terrain, slope, runoff, drainage networks and water catchments;
- solar access and seasonal shadow horizons;
- underground services or utility detection;
- access law, easements, setbacks and code compliance;
- root-zone competition, biological interactions and species suitability.

## Verification

The independent Rust/GEOS test path must:
- compare the same static and seeded fixture corpus;
- label expected outcomes in Shapely/GEOS before Rust compilation;
- report false-CLEAR and false-BLOCKED independently;
- test concave crossings where all vertices may appear locally plausible;
- test holes wholly enclosed by a feature;
- test multipart component bridging;
- test shared boundary versus positive-area overlap;
- test invalid ring topology and coordinate limits.

No polygonal module is considered qualified until formatting, compilation, unit tests, integration corpus and independent GEOS comparisons pass on the same recorded commit.
