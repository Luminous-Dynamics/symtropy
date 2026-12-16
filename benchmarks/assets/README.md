# Symtropy Asset Qualification Benchmarks v0.1

**Status:** benchmark protocol proposal; no performance result is claimed by this document.  
**Date:** 2026-12-16

## Purpose

Measure whether Symtropy assets are correct, attractive, reproducible, efficient and reusable across game, simulation and cinematic targets. Benchmark results are vectors of independent measurements. Do not collapse them into one score.

## Rules

1. Publish fixture version, licenses, source digests, tool versions, hardware, driver and raw results.
2. Separate correctness gates from performance measurements.
3. Include independent implementations or analytical oracles for physical results.
4. Preserve failed, skipped, timeout and inconclusive cases; none counts as a pass.
5. Compare identical inputs, target profiles and quality constraints.
6. Separate warm-cache and cold-cache measurements.
7. Report p50, p95 and p99 where latency distributions matter.
8. Use held-out fixtures to reduce overfitting to the public test set.

## Benchmark tracks

| Track | Measurement | Gate / target |
|---|---|---|
| Import safety | malformed input acceptance | zero malformed inputs accepted |
| Index correctness | valid u32 index range | no truncation; exact range preservation |
| Topology | closed-shell edge incidence and orientation | every edge has exactly two oppositely oriented incident faces |
| Physical oracles | relative volume/mass error | <= 1e-8 on double-precision analytic fixtures |
| Center of mass | normalized position error | <= 1e-8 on analytic fixtures |
| Inertia | Frobenius relative error and symmetry residual | <= 1e-7; symmetry residual <= 1e-12 |
| Reproducibility | repeated output digest equality | 100% for declared deterministic nodes |
| Rights | unapproved/unknown source release | zero |
| LOD quality | silhouette and surface deviation | per-class pixel and geometric error budget; no universal triangle ratio |
| Texture quality | codec, byte size, PSNR/SSIM plus expert review | quality gate per semantic texture class |
| Runtime performance | frame time p50/p95/p99 | target profile budget, reported independently |
| Memory | peak CPU/GPU resident memory | target profile budget, reported independently |
| Loading | cold/warm load time and stalls | target-specific p95 budget |
| Build performance | wall time, peak RSS, CPU utilization | compare same host, toolchain and fixture |
| Cinematic stability | temporal flicker, frame drops, color drift | zero missing frames; defined sequence thresholds |

These are proposed acceptance targets for tightly controlled reference fixtures. They are not claims about current Symtropy performance or about all real-world imported meshes. Increase tolerances only with a documented numerical analysis and a failing counterexample.

## Fixture tiers

The current analytical input fixture for the importer is
[`unit_cube.json`](../../crates/symtropy-mesh/tests/fixtures/unit_cube.json).
It represents a one-metre cube at 1000 kg/m^3, with expected volume 1 m^3,
mass 1000 kg, centre of mass (0.5, 0.5, 0.5) m and central principal moments
1000/6 kg*m^2. The Rust tests also exercise an analytical unit tetrahedron.
These are initial oracle fixtures, not a complete benchmark corpus.


### Tier A — Analytical geometry
- unit tetrahedron;
- axis-aligned box;
- regular tetrahedron;
- sphere approximations with exact polyhedron reference;
- cylinder approximation with exact reference for the mesh actually represented;
- translated and rotated copies;
- global winding reversal.

Each fixture records vertices, triangle indices, density, expected volume, center of mass and inertia tensor.

### Tier B — Topology and parser negatives
- open shell;
- boundary edge;
- non-manifold edge;
- vertex with disconnected face fans;
- inconsistent winding;
- repeated triangle index;
- zero-area triangle;
- NaN and infinity coordinates;
- out-of-range index;
- u32 index above 255;
- index count not divisible by three;
- duplicate/overlapping shells;
- empty geometry and oversized file.

Expected result is an explicit rejection or documented INCONCLUSIVE, never a fabricated physical result.

### Tier C — Runtime assets
- small prop (1–5k triangles);
- hero prop (20–100k triangles);
- modular building section (100k–1M triangles);
- foliage cluster with instancing;
- animated character with multiple clips;
- dense environment with multiple material classes and texture sets.

Exact fixture sizes are published with the dataset. These bands are test design targets, not universal production limits.

### Tier D — Full Firstlight scene
Freeze one wetland/Seedworks scene with:
- fixed camera routes and camera cuts;
- fixed lighting and exposure;
- representative gameplay interactions;
- day/night and rain variants;
- a repair/aging state transition;
- a cinematic camera path.

## Performance comparison protocol

Compare Symtropy's output with:
- the unoptimized source;
- gltfpack / meshoptimizer using documented settings;
- Bevy's current asset-processing path on the pinned engine version;
- the same source imported into the separately tracked engine-upgrade branch.

Measure:
- source and output bytes;
- vertex/index/triangle counts;
- material and draw-call counts;
- texture allocation by format and mip level;
- CPU build time and peak RSS;
- cold/warm asset load time;
- GPU resident memory;
- frame time distribution;
- screen-space silhouette and surface error;
- animation deformation error.

Do not compare a lower-quality optimized asset to a higher-quality reference without reporting the quality difference. Do not use different cameras or lighting when measuring image quality.

## Reproducibility protocol

For each deterministic build:
1. run in a clean worktree with fixed toolchain;
2. remove build outputs and cache;
3. build twice in separate output directories;
4. compare source digest, recipe fingerprint, and output digests;
5. inspect any mismatch and classify it as byte-level, metadata-only, semantic, or unexplained;
6. repeat on a second machine/architecture only after same-host determinism passes.

GPU renders use perceptual/temporal qualification, not a blanket bitwise-equality requirement.

## Release report schema

Each run should publish:
- benchmark schema and fixture version;
- commit SHA and toolchain digests;
- CPU/GPU, memory, OS, graphics API, driver;
- test count and pass/fail/blocked/skipped/inconclusive counts;
- p50/p95/p99 and peak memory;
- all errors and warnings;
- output artifact digests;
- baseline and challenger versions;
- known limitations and excluded cases.

## Anti-gaming rules

- No removal of hard cases without a versioned fixture change.
- No threshold changes after seeing a failing run without a recorded rationale and new independent fixture.
- No averaging away a rights, topology, physical, or determinism failure.
- No performance claim without equivalent quality and same workload.
- No CI green claim when a required job was skipped, cancelled, or never scheduled.


## Additional SOTA comparison tracks

### Captured / Gaussian-splat representations
For a frozen capture dataset, report:
- alignment and registration residuals against surveyed control points;
- coverage and holes by view sector;
- image-space reconstruction error from held-out camera paths;
- temporal stability for moving captures, where applicable;
- source-to-derived conversion time, bytes and measured fidelity loss;
- memory and render-time profiles for the target renderer.

Do not compare a Gaussian-splat scene with a triangle mesh solely by triangle count. Use a matched camera path, image-quality target, coverage and memory budget.

### Material semantics
For representative metal, dielectric, layered, translucent and emissive materials:
- compare declared physical parameters and color-space interpretation;
- compare MaterialX reference renders with the Blender/Bevy target under fixed lighting and exposure;
- report per-channel image error and expert review;
- reject silently dropped nodes or approximations outside the declared tolerance.

### Engine-level challengers
Use Blender/Geometry Nodes for authored procedural baselines, meshoptimizer/gltfpack for runtime geometry optimization, Bevy 0.19 and 0.20.1 for the Rust runtime lane, and Unreal Nanite for a high-detail engine-renderer reference. Comparisons are valid only with equivalent source assets, cameras, output resolution, lighting, hardware class and quality constraints. Treat the output as a profile comparison, not a single universal engine leaderboard.


## Proposed frame-time and memory profiles

These are engineering budgets for controlled benchmark scenes, not measured Symtropy results. CPU and GPU frame time should be reported separately as well as end-to-end frame pacing. Assets must pass at their declared quality tier.

| Profile | Resolution / target | p95 frame budget | p99 frame budget |
|---|---|---:|---:|
| Desktop balanced | 1080p / 60 FPS | <= 16.67 ms | <= 20.83 ms |
| Desktop high refresh | 1440p / 120 FPS | <= 8.33 ms | <= 10.42 ms |
| Mobile balanced | declared device / 30 FPS | <= 33.33 ms | <= 41.67 ms |
| Mobile smooth | declared device / 60 FPS | <= 16.67 ms | <= 20.83 ms |
| Cinematic offline | fixed output / declared samples | per-frame render-time distribution | no missing or divergent frames |

For memory, report peak CPU RAM, GPU VRAM, transient upload buffers, texture residency and streaming high-water marks. The target is a **declared fraction of the actual device budget**, not an absolute universal number; reserve at least 20% for the engine, OS, driver, and transient allocations in the standard runtime profiles. Report memory pressure and eviction/reload churn during camera traversal.

