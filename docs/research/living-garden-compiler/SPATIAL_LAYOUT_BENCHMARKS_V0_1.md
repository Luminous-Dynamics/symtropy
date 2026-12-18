---
title: Spatial Layout Benchmarks
version: 0.1
status: proposed
date: 2026-12-18
---

# Spatial Layout Benchmarks v0.1

## Benchmark intent

Measure geometry correctness and planner quality independently. A solver that returns attractive plans but misses a clearance conflict fails. A correct geometry predicate does not, by itself, prove that a layout is horticulturally useful.

## Frozen and seeded fixture corpus

The checked-in hand-authored corpus contains 21 targeted cases. CI additionally generates 256 layouts with Python 3.12 and seed 20261218. Expected topology is labelled by Shapely 2.1.2 / GEOS, not by the Rust implementation. The generated JSON is then consumed by the Rust integration test and re-evaluated by the independent GEOS verifier. The seed, case count, tool versions and tested commit must be recorded with any published result.

A generated-corpus failure must be treated as a real discrepancy: do not change expected outcomes to match Rust. Inspect the GEOS geometry, the SAT predicate, the tolerance policy and the fixture before modifying either side.

## Correctness gates

| Benchmark | Fixture | Initial target | Scoring |
|---|---|---:|---|
| SPATIAL-HARD-CONFLICT | Hand-authored overlapping, boundary-crossing, and keep-out fixtures | 100% detected | Any false CLEAR is a hard failure |
| SPATIAL-HARD-CLEAR | Hand-authored disjoint and exactly-touching expanded envelopes | 100% correct | Any false BLOCKED is a failure for the declared model |
| SPATIAL-UNKNOWN | Missing/unreviewed boundary or obstacle inventory | 100% non-CLEAR | Unknown cannot collapse into empty |
| SPATIAL-ROTATION | Rotated/near-parallel rectangles and corner cases | 100% against independent oracle | Report by fixture class |
| SPATIAL-DETERMINISM | Same fixture repeated and permuted | Identical normalized result | Issue ordering is by stable IDs |
| SPATIAL-METAMORPHIC | Common translation and common rotation | Invariant topology | Tolerance bounded by declared numeric epsilon |

The initial acceptance criterion is zero false-safe outcomes on the complete 21-case hand-authored corpus and the 256-case seeded corpus. This does not imply zero risk for unsurveyed sites or unsupported shapes.

## Scale and performance

Measure:
- median, p95, p99 latency for 10, 100, 1,000 and 10,000 features;
- memory allocation/peak memory;
- validation cost separately from pairwise checks;
- worst-case dense overlap and sparse layouts.

The naive pairwise algorithm is O(n²). A spatial index may be introduced only after profiling, and must match the naive implementation on every frozen fixture and randomized corpus.

## Planner quality (separate from geometry correctness)

Compare candidate generators under identical:
- feasible region and feature set;
- objective definitions and units;
- compute/evaluation budget;
- deterministic seeds and stopping rules;
- geometry oracle and safety gates.

Report Pareto hypervolume, constraint violations, unique feasible layouts, diversity, time-to-first-feasible, and performance under perturbations to survey dimensions and mature plant size. Keep expert/manual and simple heuristic baselines. Do not use a weighted score to hide a hard-constraint violation.

## Independent-oracle protocol

Before publishing accuracy claims:
1. Freeze a versioned fixture corpus with explicit expected outcomes.
2. Compare against an independent implementation (for example, a separately maintained robust polygon/rectangle library), not a second call to the same code.
3. Include rotated, almost parallel, boundary-touching, degenerate, and extreme-scale cases.
4. Record tool/library version, tolerance policy, seed, and exact tested commit.
5. Publish false-CLEAR and false-BLOCKED counts separately.


## v0.1 verification record

The first qualifying run passed 37 Rust unit tests, two fixture integration tests and 277/277 GEOS-labelled cases (21 hand-authored plus 256 seeded with 20261218). Environment and exact commit are recorded in [SPATIAL_GEOMETRY_VALIDATION_REPORT_V0_1.md](SPATIAL_GEOMETRY_VALIDATION_REPORT_V0_1.md). This is a fixture-corpus result, not an exhaustive proof or physical site qualification.
