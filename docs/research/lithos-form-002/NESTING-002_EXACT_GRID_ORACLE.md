# NESTING-002 — Exact Grid Oracle and Differential Nesting Benchmark

**Status:** Rust reference implementation added; CI qualification pending  
**Scope:** axis-aligned rectangular stock, rectangular parts, 0°/90° rotation, rectangular no-cut zones  
**Date:** 2026-12-20

## 1. Why a second search path is necessary

The existing bottom-left routine is a deterministic constructive heuristic. It is useful as a fast baseline, but a heuristic cannot certify its own optimality. NESTING-002 adds an exhaustive, bounded reference solver so the heuristic and later industrial algorithms can be evaluated against a common answer on small instances.

The reference implementation lives in crates/domains/symtropy-architecture/src/nesting_exact.rs:

- bottom_left_search supplies a fast feasible incumbent and the conservative area upper bound.
- exact_grid_search enumerates every part, orientation and legal grid coordinate for the declared Cartesian grid.
- Branch-and-bound prunes a branch only when the remaining-area upper bound cannot improve the incumbent.
- Identical part geometries are symmetry-reduced without changing the maximum part-count objective.
- A caller-supplied placement limit bounds work. Budget exhaustion is explicit and never presented as proof.
- Every proposed placement is checked by the same NestingCandidate::validate contract used by the heuristic.

## 2. Exactness contract — read this before interpreting a result

This is **exact for the declared discrete grid**, not a continuous-coordinate rectangle solver and not an irregular-polygon solver.

All stock dimensions, perimeter margin, kerf, part dimensions and no-cut-zone coordinates/dimensions must align to the declared grid. Inputs that do not align are rejected; values are never silently rounded.

A completed exhaustive search proves the maximum count on that grid. Separately, if a feasible layout reaches the area-derived upper bound, the reported part count is also optimal for the corresponding continuous, axis-aligned rectangular count objective: no continuous layout can place more parts than that valid bound.

The result reports those claims separately:

- grid_optimum_proven: exhaustive grid search completed, or the continuous area bound was attained.
- continuous_optimum_proven: the incumbent reached the area upper bound.
- budget_exhausted: the placement probe limit stopped the search.
- best_count_upper_bound: the exact grid optimum if proved, otherwise the conservative area upper bound.
- explored_placements: attempted grid placements, not wall-clock time or solver nodes from a commercial optimizer.

A budget-limited result is useful as an incumbent plus a bound; it is not an optimum certificate. A completed grid proof does not imply a continuous proof unless the area bound was attained.

## 3. Frozen oracle cases

The first executable unit corpus includes:

| Case | Stock / parts | Purpose | Required interpretation |
|---|---|---|---|
| NG-001 | 10×10; 6×6, 6×6, 4×4; 1-unit grid | Nontrivial exact discrete optimum | Maximum 2; area bound 3; grid proof only |
| NG-002 | Same case, placement limit 1 | Negative control for proof semantics | Must report budget exhaustion and no optimality proof |
| NG-003 | 1200×600 slab, 4 × 550×280 parts; 5 mm grid | Match MAT-001 RNS-001 | Four pieces attain area bound; continuous count optimum |
| NG-004 | 10×10 stock with 4×10 no-cut stripe | Exclusion handling | No placement may intersect the no-cut zone |
| NG-005 | Part dimension off the declared grid | Input contract negative control | Reject; never round |
| NG-006 | Zero grid step | Input contract negative control | Reject |

The tests are in source and become executed evidence only after the exact-head workflow passes.

## 4. What is and is not being optimized

The current reference objective is **maximum count of feasible rectangular parts**. It does not optimize a full fabrication plan. It omits cut sequencing, saw/blade access, clamping, grain direction, fracture risk, surface quality, 3D irregularity, tool access, structural suitability and lifecycle value.

Later objective work must not collapse safety or material suitability into a weighted score. Use hard feasibility gates first; then preserve a Pareto set across recovered volume, cut length/time, tool changes, residual-stock value, carbon, structural confidence, component quality and expected reuse value. Any weighted preference should be explicit, versioned and attributable to a decision-maker.

## 5. Industry comparison lanes

Do not compare a free-placement LITHOS layout to a guillotine-only solver as though the feasible sets were identical. Maintain separate tracks:

1. **Single-stock free rectangular nesting:** bottom-left, MaxRects, skyline/shelf, exact grid oracle, CP-SAT/MIP and commercial nesting where matched constraints can be reproduced.
2. **Guillotine cutting stock:** two-stage / multi-stage patterns, dynamic programming, column generation and branch-and-price.
3. **Multi-stock cutting stock:** demand satisfaction and plate consumption across multiple raw stocks.
4. **Reclaimed stone:** measured polygon outlines, defects/no-cut maps, thickness variation, grain and fracture constraints, tool access and scan-to-as-cut comparison.

A December 2026 Array paper reports a corner-occupying dynamic-programming pattern combined with column generation for large-scale 2D guillotine cutting stock. Its benchmark comparisons report average plate-utilization improvements of 0.15–1.24 percentage points over four reference algorithms and average runtime below 10 seconds per instance. Those are study-specific results for guillotine cutting stock, not a direct result for LITHOS or for unrestricted stone nesting. The distinction between the problem classes must remain explicit.

## 6. Benchmark protocol

Every run should freeze and retain:

- stock and part input digests; unit, grid, margin, kerf and no-cut definitions;
- solver name, source revision, compiler/build identity, settings and random seed;
- feasible placements, unplaced IDs, rotations and full validation receipt;
- exact optimum or conservative bound, optimality status and budget exhaustion;
- attempted placements / branch nodes, peak memory and wall-clock distribution;
- toolpath/cut-order feasibility and human editing time when those are implemented.

Use at least 5 deterministic seeds for stochastic solvers, 30 runs for latency distributions, and held-out instances not used for tuning. Preserve all failures and negative controls.

## 7. Proposed qualification targets

These are research targets, not achieved measurements:

| Layer | Target |
|---|---|
| Feasibility | 100% valid returned layouts; zero overlap, margin, kerf, thickness or exclusion violations |
| Oracle correctness | 100% agreement with completed exact-grid results on the frozen small corpus |
| Proof semantics | Zero cases where budget exhaustion, unsupported inputs or incomplete search are labelled optimal |
| Replay | Identical placements and receipts for deterministic solvers on identical frozen inputs |
| Heuristic quality | At least 95% of solved small/medium instances within 2% of the exact optimum, reported separately by size and geometry family |
| Large-scale performance | Report anytime incumbent, bound gap and memory/time curves; no single hidden timeout |
| Circularity | Measure qualified reusable volume and retained offcut utility, not gross area yield alone |
| Real-stock improvement | Initial target: +1.0 percentage point of qualified recovered yield over a matched expert/commercial baseline without increasing reject, breakage or rework rates |

A result cannot be called “better than SOTA” until the same stock, demand, allowed rotations, kerf, cut constraints, measurement data, hardware and timeout are applied to competing solvers. The exact oracle is the control that makes such a comparison credible.

## 8. Next steps

1. Qualify this reference implementation with exact-head Rust CI.
2. Add a larger generated grid corpus and metamorphic tests (translation, reflection, scale, permutation of input IDs).
3. Add matched guillotine and non-guillotine baselines.
4. Add polygon and defect-mask geometry only after the rectangular benchmark's semantics are stable.
5. For real stone, compare against scan-derived stock and measured as-cut components; synthetic arithmetic never substitutes for physical yield.

## References

- Pan, W. (December 2026), “An optimization algorithm for large-scale 2D guillotine cutting stock problem based on corner-occupying nesting pattern,” Array 32, 101310. https://doi.org/10.1016/j.array.2026.101310
- LITHOS MAT-001 synthetic baseline: MAT-001_RECTANGULAR_NESTING_BENCHMARK.md
