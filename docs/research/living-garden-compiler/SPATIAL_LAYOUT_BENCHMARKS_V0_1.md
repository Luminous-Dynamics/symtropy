---
title: Spatial Layout Benchmarks
version: 0.1
status: proposed
date: 2026-12-18
---

# Spatial Layout Benchmarks v0.1

## Benchmark intent

Measure geometry correctness and planner quality independently. A solver that returns attractive plans but misses a clearance conflict fails. A correct geometry predicate does not, by itself, prove that a layout is horticulturally useful.

## Correctness gates

| Benchmark | Fixture | Initial target | Scoring |
|---|---|---:|---|
| SPATIAL-HARD-CONFLICT | Hand-authored overlapping, boundary-crossing, and keep-out fixtures | 100% detected | Any false CLEAR is a hard failure |
| SPATIAL-HARD-CLEAR | Hand-authored disjoint and exactly-touching expanded envelopes | 100% correct | Any false BLOCKED is a failure for the declared model |
| SPATIAL-UNKNOWN | Missing/unreviewed boundary or obstacle inventory | 100% non-CLEAR | Unknown cannot collapse into empty |
| SPATIAL-ROTATION | Rotated/near-parallel rectangles and corner cases | 100% against independent oracle | Report by fixture class |
| SPATIAL-DETERMINISM | Same fixture repeated and permuted | Identical normalized result | Include issue IDs and ordering contract |
| SPATIAL-METAMORPHIC | Common translation and common rotation | Invariant topology | Tolerance bounded by declared numeric epsilon |

The initial acceptance criterion is zero false-safe outcomes on the complete frozen negative corpus. This does not imply zero risk for unsurveyed sites or unsupported shapes.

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
