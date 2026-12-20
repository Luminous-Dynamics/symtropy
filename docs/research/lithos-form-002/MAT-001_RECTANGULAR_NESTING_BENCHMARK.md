# MAT-001 — Exact Rectangular Slab Nesting Benchmark v0.1

**Status:** synthetic exact-reference corpus; no physical stone or scan data.

## Purpose

Irregular reclaimed-stone nesting mixes scan registration, defect mapping, mesh reconstruction, cutting tolerance, tool access, material variability and structural suitability. Before combining those factors, establish a small exact reference problem.

This is a deliberately bounded baseline, not a production stone optimizer. It uses rectangular slab stock, rectangular target parts, fixed thickness, orthogonal placement, 90-degree in-plane rotation, perimeter margins, kerf and optional rectangular no-cut zones.

## Frozen stock and part

Stock: 1,200 × 600 × 100 mm. Perimeter margin: 10 mm. Kerf: 5 mm. Density, strength and provenance are unknown because this is a synthetic fixture.

Target part: 550 × 280 × 100 mm. Plan area: 154,000 mm². Allowed rotations: 0° and 90°.

The margin interior is 1,180 × 580 mm = 684,400 mm². Four pieces require 616,000 mm² and fit as two columns and two rows:

- Width: 550 + 5 kerf + 550 = 1,105 mm.
- Height: 280 + 5 kerf + 280 = 565 mm.

Five pieces cannot fit by area: 770,000 mm² exceeds the 684,400 mm² interior. Four-part plan-area yield relative to the full 720,000 mm² slab is 85.56%. At constant thickness this is also the idealized volume ratio. It is not a measured recovery, mass, carbon or fabrication result.

## Exact cases

| Case | Constraints | Requested | Exact maximum |
|---|---|---:|---:|
| RNS-001 | Margin and kerf | 4 | 4 |
| RNS-002 | Margin, kerf and 20 mm full-height no-cut stripe | 4 | 4 |
| RNS-003 | Same as RNS-002 | 5 | 4 |
| RNS-004 | Target width exceeds usable interior | 1 | 0 |

RNS-002's no-cut stripe divides the usable interior into two 580 mm-wide regions. Two parts fit vertically in each region. RNS-003 is infeasible for all five requested parts by area bound.

## Deterministic search baseline

The crate now contains a bottom-left rectangle-packing baseline. It processes parts by descending area and stable ID, searches 0°/90° orientations, proposes positions from stock, no-cut and placed-part edges, and validates each candidate placement against margin, kerf, thickness and exclusion zones. It computes no-cut-zone union area without double counting and returns a conservative area-based upper bound.

The algorithm is a deterministic heuristic, not an exact optimizer. It reports `upper_bound_attained` only when its placed count reaches the valid area upper bound. The frozen fixture test now runs the search for RNS-001 through RNS-004. These are authored tests; they must pass the exact-head Cargo workflow before being treated as executed evidence.

## Comparison arms

Compare a human/fabricator layout, bottom-left or shelf heuristic, guillotine heuristic where applicable, exact exhaustive search, LITHOS search, and any external tool that can represent the same constraints.

Freeze all inputs and record algorithm/tool version, settings, placements, rotations, cut order, runtime, candidate count and rejected-placement reasons.

## Metrics

- Placed part count and completion fraction.
- Plan-area yield relative to full stock and usable stock.
- Kerf, perimeter and no-cut waste.
- Remaining offcut area and geometry.
- Number of cuts and cut-order complexity.
- Overlap, margin, kerf and no-cut violations.
- Runtime and human adjustment time.
- Deterministic replay.

## Acceptance

RNS-001 and RNS-002 place four parts. RNS-003 rejects the fifth and reports a maximum of four. RNS-004 rejects the part. No overlaps or constraint violations are accepted. A heuristic is not called optimal unless compared with the exact result.

## Path to real stone

Expand progressively to measured 2D polygons, 2.5D slab surfaces, mesh stock with defect/no-cut maps, B-rep solids and tool access, grain and discontinuity constraints, multi-block assemblies, then fabrication and as-cut scan comparison.

A scan-derived mesh is not ground truth merely because it is detailed. Each stage needs known or independently measured fixtures.

## Research target

On this synthetic corpus, require 100% agreement with the exhaustive maximum and zero false-feasible placements. The proposed 10 percentage-point improvement in qualified recovered-component yield applies only to later matched studies using real scanned stock and expert baselines—not to this synthetic benchmark.
