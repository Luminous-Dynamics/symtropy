# Symtropy Renderer Qualification Benchmarks v0.1

**Status:** benchmark protocol; no measured Symtropy result is claimed.  
**Date:** 2026-12-16

## Goal

Compare engine versions and rendering paths under equivalent visual quality, workloads, target hardware and scene conditions. FPS alone is not a quality or performance result.

## Candidate lanes

1. Bevy 0.19 baseline.
2. Bevy 0.20.1 standard PBR/raster path.
3. Bevy 0.20.1 optional mesh-shader path, only for supported native desktop profiles.
4. Bevy 0.20.1 Solari path, initially cinematic/experimental.
5. Geometry optimization baseline vs meshoptimizer/gltfpack output.
6. Texture profile comparisons: BCn, ASTC and KTX2/Basis Universal where the runtime supports them.

Each run records commit SHA, Cargo.lock digest, Rust toolchain, Bevy and plugin versions, graphics API, GPU driver, target OS, device, power state, display resolution, scene fixture, camera path, renderer settings and quality target.

## Frozen scenes

### ROOM-TWIN-01 — indoor topology / camera rail
Existing source: crates/apps/symtropy-render-benchmark/src/bin/room-twin.rs. It contains two world variants, a fixed camera route and shared-prefix observation captures. It is the first benchmark fixture to package and run consistently.

### FIRSTLIGHT-WATERWORKS — industrial / ecological scene
Use the existing Old Waterworks source scene as a later fixture. Freeze geometry, materials, weather, camera rail, repair state and light arrangement before comparing renderers.

### SEEDWORKS-WETLAND — foliage / transparency / atmosphere
Use a fixed procedural wetland layout with reeds, fungi, water, mist and repeated modular infrastructure. Freeze the generator version and seeds.

### CIVIC-INTERIOR — dense lights / materials
A fixed indoor commons scene that stresses local lights, emissive surfaces, transparency, shadows and post-processing.

### SCIENTIFIC-TELEMETRY — GPU overlays / N-D visualization
Freeze a known dataset, value-to-color mapping, uncertainty encoding and camera. Verify that the renderer does not visually imply measurement certainty not present in the data.

A scene enters the public score set only after its source assets, licenses, seeds, dependencies, camera path and expected output are immutable and hashed.

## Metrics

### Frame and scheduling
- CPU frame time and main/render thread time.
- GPU timestamped frame time and pass costs where supported.
- p50, p95 and p99 frame time, plus 1% low and frame-time variance.
- shader compilation and pipeline warm-up hitches.
- missed frame / pacing events and loading stalls.

### Memory and asset delivery
- peak and steady-state GPU memory / VRAM;
- peak CPU memory and transient upload buffers;
- resident texture memory by format and mip level;
- mesh, index and material storage;
- cold and warm load time;
- streaming eviction/reload churn and I/O volume.

### Scene complexity
- visible and culled objects;
- draw calls / render commands and pipeline switches;
- vertex, index and primitive counts;
- material and texture binds;
- overdraw / transparent coverage;
- shadow-caster count and shadow-map allocation.

### Visual quality
- fixed-camera image comparison in a declared color space;
- silhouette and screen-space geometric deviation;
- PSNR/SSIM as diagnostics, not as sole perceptual truth;
- expert review and optional learned perceptual metric, version-pinned;
- temporal flicker, ghosting, disocclusion, shadow lag and motion instability;
- material response under multiple fixed lighting setups;
- text/UI legibility and color-vision/accessibility review.

Image metrics must be reported per scene and region. Never aggregate away a visible failure behind a scene-wide mean.

## Fairness rules

- Same scene content, camera path, resolution, output frame rate, material intent and quality target.
- Same device or explicitly matched device tier, GPU driver and graphics API.
- Warm-up frames are measured separately and excluded from steady-state timing.
- Cold-cache and warm-cache runs are separate.
- At least five repeated runs per hardware/scene profile; report distribution and raw captures.
- Use randomized lane order where thermal drift or cache state may bias one renderer.
- Compare outputs at equivalent visual quality. A lower-quality frame is not a performance win.
- Keep Solari, mesh shaders and upscaling as separately labelled capability lanes.
- Shared GitHub runners are for compile/correctness tests, not strict performance gates. Use a stable, named GPU host for performance qualification.

## Proposed targets

These are target budgets, not observed results. They apply only to a named reference device and scene profile.

| Profile | Target workload | p95 frame budget | p99 frame budget |
|---|---|---:|---:|
| Desktop balanced | 1920x1080, 60 FPS | <= 16.67 ms | <= 20.83 ms |
| Desktop high refresh | 2560x1440, 120 FPS | <= 8.33 ms | <= 10.42 ms |
| Portable / low-power | named handheld or iGPU, 30 FPS | <= 33.33 ms | <= 41.67 ms |
| Portable smooth | named handheld or iGPU, 60 FPS | <= 16.67 ms | <= 20.83 ms |
| Cinematic offline | fixed frame/renderer settings | scene-specific render time | no missing frames or temporal divergence beyond declared tolerance |

Reserve at least 20% of measured device memory for OS, driver, engine and transient allocations. Publish the actual memory budget for each device; do not use one universal VRAM threshold.

## Decision gates

An optional renderer path can be promoted only when it:
1. passes the same functional/material test suite as the baseline;
2. meets its visual and temporal fidelity limits;
3. improves at least one declared workload metric by a meaningful, repeatable amount;
4. does not regress required target platforms or has an explicit fallback;
5. records reproducible toolchain and raw benchmark artifacts.

No aggregate score can compensate for a broken material, flicker, missing feature, invalid color transform or missed platform.

## Report schema

Every report publishes:
- fixture version and source digest;
- exact commit and lockfile digest;
- Rust, Bevy, plugin and shader compiler versions;
- hardware, OS, API and driver;
- quality settings and camera path;
- p50/p95/p99 CPU/GPU timings and frame pacing;
- peak/steady memory and cold/warm loading;
- image/temporal comparison outputs;
- failures, skipped tests, known exclusions and raw artifacts.

**Current state:** ROOM-TWIN-01 is now packaged as the workspace application symtropy-render-benchmark. Run the A/B captures using the instructions in its README at ../../crates/apps/symtropy-render-benchmark/README.md. It is a frozen capture fixture, not yet a measured GPU performance result. Qualification still requires matched GPU hardware and the report protocol above.
