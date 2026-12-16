# Symtropy Render Evidence Contract v0.1

**Status:** research contract; not yet runtime-integrated or independently qualified.  
**Scope:** engine-neutral evidence for rendering executions, benchmark measurements, visual outputs, and independent validation.

## 1. The shift: from rendering output to rendering evidence

A renderer traditionally answers: “Can the engine produce these pixels at this speed?”

Symtropy should answer a stronger set of questions:

1. What exact scene, assets, camera path, render profile, and engine build were used?
2. Which physical device, driver, graphics API, and display mode executed the work?
3. What was measured on the CPU timeline and what was measured on the GPU timeline?
4. Which raw samples, frame captures, traces, and reference images are retained?
5. Can another machine independently recompute the statistics and verify the artifact digests?
6. Was the result merely measured, or independently validated against a frozen benchmark contract?

The Render Contract describes *intent and capability negotiation*. This Evidence Contract describes *execution and observations*. Neither is a performance pass by itself.

The core chain becomes:

Scene + Assets + Camera + Profile → Validated Plan → Execution → Captures + Raw Samples → Independent Validation → Receipt

A capability plan must never be upgraded to “measured” because a feature is available. A measured run must never be upgraded to “qualified” merely because its own process says it passed.

## 2. Receipt design

The v1 JSON Schema is `docs/schemas/render-evidence-receipt-v1.schema.json`. It is deliberately engine-neutral and does not depend on Bevy, wgpu, Vulkan, or a windowing API.

| Record | What it binds |
|---|---|
| Scenario | Frozen scenario-manifest, scene, asset-manifest, camera-path and optional world-state digests |
| Intent | Profile ID plus the Render Profile and Render Plan fingerprints |
| Build | Repository commit, dirty-tree state, Rust target/compiler, renderer version and shader-manifest digest |
| Device | Platform, OS, CPU/GPU identity, graphics API, driver, display mode and memory budget |
| Measurement | Warm-up/measured frame counts, timers, sample method, power/thermal state and background load |
| Metrics | CPU/GPU frame-time distributions, memory, draw/triangle counts, shader hitches and loading/streaming |
| Artifacts | Content digests for raw samples, captures, traces, shader logs and reference frames |
| Validation | Named checks, evidence references, validator version and optional detached attestation |

Every artifact gets a stable ID, portable URI, byte length, media type and digest. A receipt must not rely on a local absolute path such as `/home/runner/.../capture.png`; those paths are not portable evidence. The bundle validator resolves relative artifact paths within a bundle root, rejects path traversal and symlinks, verifies byte length and SHA-256/BLAKE3-256, and recomputes per-frame p50/p95/p99/maximum from the raw samples using nearest-rank percentiles. The current validator deliberately rejects any receipt marked `qualification_state: qualified`: it does not yet verify detached Ed25519 signatures against a trusted key registry. Structural attestation fields alone are not proof of authenticity. Until that verifier and its trust policy exist, a receipt may be marked measured and bundle-validated, but not independently qualified by this tool.

The schema is structural. The executable validator also verifies a synthetic measurement bundle at `benchmarks/rendering/fixtures/synthetic-measured-receipt/`; this is arithmetic and integrity test data, not a Symtropy render result. A validator MUST additionally enforce cross-record invariants that JSON Schema cannot express conveniently:

- Every `raw_samples_artifact_id`, `reference_artifact_id`, and validation evidence ID resolves to exactly one artifact in the same receipt.
- Artifact IDs are unique; a digest is verified against the downloaded bytes, not trusted because it appears in JSON.
- A `completed` run has a non-zero measured-frame count and a CPU frame-time sample distribution.
- Reported percentiles are recomputed from retained raw samples using the declared nearest-rank method. The sample count must match.
- If GPU frame-time metrics are absent, the reason is explicit: unsupported query, unavailable profiler, or failed instrumentation. CPU submit time is not a substitute for GPU execution time.
- A dirty source tree, unknown driver, uncontrolled background load, missing sample stream, or missing capture is a reproducibility limitation, never silently converted to a pass.
- `qualified` requires a completed measured run, all required benchmark checks passing, artifact digests verified, and an independent validator attestation.
- A failed, aborted, partial, or inconclusive run can be retained as evidence but cannot qualify.

For portable signatures, canonicalize the JSON payload with RFC 8785 JCS before signing. The detached attestation signs the canonical receipt payload with the attestation field omitted. BLAKE3-256 is the preferred content digest for Symtropy artifacts; SHA-256 is accepted for interchange. JCS defines deterministic JSON serialization for cryptographic hashing and signing: https://www.rfc-editor.org/rfc/rfc8785.html.

## 3. Measurement rules

### CPU and GPU time are different measurements

Record CPU frame time and GPU execution time separately. CPU-side submission time does not reveal when the GPU finishes. GPU timestamp queries should be read asynchronously and interpreted on the same queue/timeline. Vulkan's profiling guidance explains timestamp query use and the need to avoid treating CPU submission duration as GPU execution duration: https://docs.vulkan.org/guide/latest/profiling.html and https://github.khronos.org/Vulkan-Site/samples/latest/samples/api/timestamp_queries/README.html.

If a backend cannot expose GPU timestamps, the receipt records GPU timing as unavailable. Do not infer GPU duration from wall-clock frame time.

### Repeated, paired and randomized runs

For a performance comparison:

- Freeze scene, world state, asset bytes, camera path, output resolution, profile and capture points.
- Use the same physical machine, OS build, graphics API, driver, power mode and thermal state for baseline and candidate.
- Run a defined warm-up, then retain per-frame samples and raw artifacts.
- Use at least five measured repetitions per lane for an initial engineering comparison; use more repetitions when variance or effect size demands it.
- Randomize or alternate lane order (ABBA/BAAB or a seeded schedule) to reduce thermal and background-load ordering bias.
- Compare paired runs using the shared pairing key; publish individual runs and aggregate distributions, not only the best run.
- Keep shared hosted CI for correctness, compilation and schema validation. Do not use shared hosted CI as the final GPU performance authority.

### Statistics and gates

Report p50, p95, p99 and maximum for frame time. Use nearest-rank percentiles in v1 and retain raw samples so future tools can independently recalculate them. Also report sample count, warm-up length, measured frame count, dropped captures, and whether VSync or frame caps were active.

Do not average FPS values and then infer frame-time percentiles. Frame pacing and tail latency matter: a scene with a high average FPS can still stutter.

## 4. Benchmark programme

Start with a small suite whose scenarios isolate different bottlenecks. Keep each scenario's scene and capture definition frozen and versioned.

| Scenario | Primary question | Required outputs |
|---|---|---|
| ROOM-TWIN-01 | Can the camera/renderer preserve identical observations before a hidden topology difference is revealed, then expose the difference at the reveal point? | Shared-prefix frame equality/tolerance, reveal-frame difference map, camera-pose digests, CPU/GPU timings |
| MATERIAL-GRID-01 | How do material variety, shader permutations and draw submission scale? | Draw calls, pipeline/shader compile hitches, CPU/GPU timings, shader logs |
| STREAM-CITY-01 | How stable is frame pacing under geometry/texture streaming and changing visibility? | p95/p99 frame time, residency, streaming stalls, cold/warm load timing |
| TEMPORAL-REPLAY-01 | Are repeated camera paths and render inputs visually stable over time? | Frame sequence digests, temporal differences, flicker/ghosting metrics |
| SCIENCE-SLICE-01 | Does 4D slicing preserve declared geometry, units, scale and uncertainty semantics? | Slice boundary fixtures, calibration error, uncertainty overlay captures, reference measurements |

The first near-term implementation should extend ROOM-TWIN-01. Its machine-readable scenario definition is `benchmarks/rendering/scenarios/room-twin-01-v0.1.json`, tied to the source at `crates/apps/symtropy-render-benchmark/src/bin/room-twin.rs`. The actual capture plugin defaults to 1.5 s, 4.0 s and 7.0 s, then exits at 8.5 s. The first two points share the same corridor camera transform; the final point faces the far doorway after the camera rail crosses into the inner chamber. This remains a capture-correctness fixture, not a GPU performance result. Next add capture frame indices, per-frame pose digests and a raw timing sidecar. Do not change scene topology or camera path while comparing renderers.

## 5. Targets: proposed, not measured

These are initial engineering targets, not claims about current Symtropy performance.

| Profile | Resolution / cadence | p95 target | p99 target |
|---|---:|---:|---:|
| Portable | 720p / 60 Hz | ≤16.67 ms | ≤20.83 ms |
| Desktop balanced | 1080p / 60 Hz | ≤16.67 ms | ≤20.83 ms |
| Desktop high refresh | 1440p / 120 Hz | ≤8.33 ms | ≤10.42 ms |
| Mobile balanced | 720p / 30 Hz | ≤33.33 ms | ≤41.67 ms |

Additional qualification targets:

- No unexplained shader compilation hitch after the declared warm-up period.
- No missing or duplicated capture frames in a completed deterministic run.
- Artifact digests and sample counts verify exactly; no missing evidence is accepted as a pass.
- Compare visual quality at matched quality, not only at matched settings or raw FPS. A faster renderer that changes silhouette, topology, labels, units, uncertainty, or temporal stability has not passed a scientific visualization benchmark.
- Track GPU and CPU memory peaks, not only average allocation; retain at least the profile's declared memory reserve.
- Keep performance measurements separate from image-quality acceptance. SSIM/PSNR are diagnostics, not universal perceptual truth; use aligned images, edge/silhouette checks, temporal review, and task-specific semantic checks too.

## 6. Industry comparison: compare capability, not marketing labels

| Reference | What to compare | What not to claim |
|---|---|---|
| Bevy standard PBR | The default production baseline for the same Bevy build and scene | That optional renderer features are automatically faster |
| Bevy mesh-shader path | Geometry-heavy scenes on supported hardware, compared with raster baseline | That mesh shaders are a universal replacement for raster pipelines |
| Bevy Solari | Realtime path-traced lighting quality, feature coverage, memory and frame time | That path tracing is a drop-in replacement for standard PBR in every scene |
| Unreal Nanite | High-detail geometry, visibility/cluster work, streaming and perceived detail at matched image quality | That Symtropy has “beaten Nanite” without an equivalent content and hardware protocol |
| meshoptimizer / gltfpack | Asset preprocessing: vertex cache, overdraw, vertex fetch, simplification and compression | That asset optimization alone provides a renderer-level advantage |

Bevy 0.20 introduced a more capable Solari path-traced renderer and adopted WESL for its shader system; that makes it worth testing as an optional lane, not making it the default before workload qualification: https://bevy.org/news/bevy-0-20/.

Nanite is a virtualized geometry system designed around pixel-scale detail and high object counts. It is an important reference for geometry/visibility strategy, but a fair comparison requires matched content, image quality, hardware, camera path and streaming policy: https://dev.epicgames.com/documentation/unreal-engine/nanite-in-unreal-engine.

meshoptimizer's documented pipeline includes indexing, optional simplification, vertex-cache optimization, overdraw optimization, vertex-fetch optimization and quantization/compression. This is a strong asset-pipeline baseline, and the impact of individual steps should be measured on target GPUs: https://github.com/zeux/meshoptimizer.

## 7. Paradigm shifts worth pursuing

### A. Perceptual work scheduling, not raw triangle minimization

Measure visual contribution per millisecond and per joule. Allocate detail to silhouette, motion, task-critical geometry, readable labels and uncertainty boundaries. Spend less on invisible, occluded, subpixel or low-consequence detail. This is a scheduling policy above the backend, not a bespoke general renderer.

### B. Semantic geometry and scientific rendering

A scene object should be able to carry more than a mesh and material: physical units, scale, provenance, uncertainty, confidence, and task relevance. The renderer can then expose calibrated overlays, uncertainty envelopes, measurement axes and provenance layers without baking those meanings into individual shaders.

### C. Multi-representation assets

Do not force every object into one representation. Use conventional meshes, instancing, impostors, point/splat representations, procedural fields or volume data where each is appropriate. Keep one semantic identity and evidence chain across representations, with explicit conversion error and a fallback representation. Benchmark each representation against visual error, memory, streaming, and GPU cost.

### D. Deterministic evidence, not deterministic marketing

Freeze inputs, hash assets and shaders, record build/device identity, retain raw samples and captures, and make independent recomputation possible. A reproducible mediocre result is more useful than an impressive unrepeatable screenshot.

### E. A renderer qualification ladder

Use explicit states: `NotRun \rightarrow Captured \rightarrow Measured \rightarrow IndependentlyValidated \rightarrow Qualified`. Each transition requires evidence. Missing device metadata, incomplete raw samples, unavailable GPU timing or an inconclusive image comparison must remain visible.

## 8. Implementation sequence

1. **Now:** commit this schema and benchmark contract independently of Bevy. Validate the schema and synthetic not-run fixture in CI.
2. **Next:** add a ROOM-TWIN scenario manifest and capture sidecar; no Bevy adapter required to define them.
3. **After the Bevy 0.20.1 compile gate:** add `symtropy-render-contract-bevy` to discover real adapter/renderer/device data, negotiate a plan, and emit receipts.
4. **After a renderer-capable lane exists:** add GPU timestamps, frame capture, trace collection, artifact hashing and a validation CLI.
5. **Only then:** run matched Bevy PBR / mesh-shader / Solari / asset-optimized comparisons on named hardware.

The full general-purpose renderer remains out of scope. Symtropy's defensible advantage should be the combination of semantic rendering, adaptive representation, task-aware quality, physical/scientific correctness and reproducible evidence.




The Bevy adapter boundary and stronger capability-evidence taxonomy are specified in docs/tech/SYMTROPY_RENDER_BEVY_ADAPTER_V0_1.md.

The bundle-validation reference implementation is `tools/rendering/validate_render_evidence_contract.py`. CI installs `jsonschema==4.23.0` and `blake3==1.0.12` to verify both accepted digest algorithms; these are validator dependencies only, not renderer dependencies. The synthetic bundle includes an empty-file BLAKE3 known-vector artifact and a SHA-256 frame-sample artifact, exercising both digest-verification code paths.

## 9. Paired-run statistical comparison

Per-frame samples estimate each run's latency distribution; frames within the same run are not independent hardware/thermal repetitions. Do not treat thousands of frames as thousands of independent trials.

The executable paired-run analyzer is `tools/rendering/analyze_paired_comparison.py`. Its input is validated against `docs/schemas/render-comparison-v1.schema.json`, then checked semantically for unique receipt IDs/pair keys, matched scenario/profile/device fingerprints, both scheduled lane orders and independently validated evidence. It references receipt IDs rather than embedding or fabricating receipt pass claims.

For each pair (j), compute the candidate-to-baseline ratio of that run's p95 and p99:

`r_j = candidate_j / baseline_j`

Aggregate ratios in log space:

`R = exp(mean(log(r_j)))`

Then bootstrap the *paired runs* with replacement to produce a deterministic confidence interval. Store the bootstrap seed and number of resamples. The analyzer uses 10,000 resamples in its synthetic CI fixture and a fixed seed; real benchmark plans should preregister both values.

Interpretation:
- The upper 95% confidence bound below 1.0 supports a speed improvement for that metric.
- An upper bound below 0.95 supports a materially faster result under the default 5% practical margin.
- An interval overlapping 1.0 is inconclusive; do not turn a directional point estimate into a win.
- A p95 win with a p99 regression is a mixed result, not a general performance victory.
- Visual quality failure or a candidate exceeding the declared usable GPU-memory budget rejects the comparison regardless of speed.

At least five paired repetitions are required to run the initial analyzer. Five is a minimum for exploratory engineering, not an automatic scientific sample-size guarantee. Increase pair count when interval width, variance, thermal drift or effect size requires it. A report must preserve pair-level ratios and the raw receipts so independent analysis remains possible.

The checked-in synthetic comparison fixture exercises this arithmetic only. It is not a Bevy, GPU, or Symtropy benchmark result.

## 10. Temporal reconstruction, neural upscaling and generated frames

The SOTA baseline is no longer just native raster versus path tracing. Production engines increasingly move work across time: they render at a lower internal resolution, reconstruct a higher-resolution output from motion/history, or synthesize additional displayed frames. These are separate mechanisms and must be measured separately.

Relevant current references:
- Unreal Engine 5.9 Temporal Super Resolution (TSR) documents reconstruction from lower internal resolution, temporal history, dynamic resolution support, and trade-offs involving ghosting and flicker: https://dev.epicgames.com/documentation/unreal-engine/temporal-super-resolution-in-unreal-engine.
- Unreal Engine 5.9 Nanite is described as virtualized geometry that concentrates work on perceptible, pixel-scale detail; it is a geometry/visibility baseline, not a direct substitute for temporal upscaling: https://dev.epicgames.com/documentation/unreal-engine/nanite-in-unreal-engine.
- NVIDIA DLSS 4.5 includes transformer-based Super Resolution and Dynamic Multi Frame Generation: https://developer.nvidia.com/rtx/dlss and https://developer.nvidia.com/blog/nvidia-dlss-4-5-delivers-super-resolution-upgrades-and-new-dynamic-multi-frame-generation/.
- AMD's FidelityFX SDK documents FSR Upscaling 4.1.2 as ML-based temporal/spatial reconstruction: https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/blob/main/Kits/FidelityFX/docs/techniques/super-resolution-ml.md.
- Intel XeSS 3 SDK documents XeSS Super Resolution, Frame Generation and Xe Low Latency: https://github.com/intel/xess.
- Bevy 0.20's move to WESL and optional Solari/mesh-shader capability lanes makes the baseline more capable, but does not imply those features are automatically equivalent to vendor-specific reconstruction or geometry systems: https://bevy.org/news/bevy-0-20/.

### Separate the clocks

The receipt now requires `render_mode` and `frame_clock`. A completed frame-generation run must include exactly one `frame_provenance` artifact. Its sidecar labels each displayed frame as native, upscaled-native or generated, binds native frames to one simulation tick and generated frames to at least two source ticks, and forbids a generated frame from claiming its own new simulation tick. The validator checks that sidecar counts match the receipt's simulation/render/display counters.

A single "FPS" field is insufficient. A frame-generation system can increase the number of displayed images without increasing the number of new simulation states or native renderer executions.

Record at least four distinct rates/latencies:

1. **Simulation cadence:** how often authoritative world state and input are advanced.
2. **Native render cadence:** how often the engine renders a new frame from a new or selected simulation state.
3. **Displayed cadence:** how often a frame appears on the display, including interpolated/generated frames.
4. **Input-to-photon latency:** elapsed time from an input event to its corresponding visible response.

Never count an interpolated frame as a new simulation tick, a newly rendered frame, or a new physical observation. Compare latency and responsiveness separately from displayed smoothness.

### Required comparison lanes

| Lane | Description | Must report |
|---|---|---|
| Native baseline | Native-resolution Bevy PBR, no temporal reconstruction or frame generation | Native render cadence, CPU/GPU frame-time distributions, memory, visual quality |
| Temporal upscaling | Lower internal resolution reconstructed to the same output resolution | Internal/output resolution ratio, reconstruction cost, motion stability, disocclusion artifacts, latency |
| Neural upscaling | Vendor-supported ML reconstruction (DLSS / FSR / XeSS) on compatible devices | Exact SDK/model/driver/device, internal resolution, inference cost, output quality, temporal artifacts |
| Frame generation | Interpolated or synthesized display frames between native rendered frames | Native render cadence, generated-frame ratio, displayed cadence, input latency, artifact rates |
| Geometry virtualisation | Nanite or a comparable geometry/visibility path | Content build settings, asset memory, streaming, visibility cost, unsupported-feature fallbacks, matched image quality |

Vendor lanes must be run only on hardware and software combinations that actually support them. Do not compare an NVIDIA-only feature on one GPU against an AMD/Intel lane and present the result as a vendor-neutral ranking. Report the exact device, SDK, driver and mode for each lane.

### Temporal quality gates

Every upscaling/frame-generation comparison must include motion sequences, not only still screenshots. The capture suite should include thin geometry, high-frequency textures, foliage-like motion, fast occlusion/disocclusion, particles, specular highlights, transparency, animated UI and text overlays.

Measure or review:
- ghosting/trailing behind moving geometry;
- disocclusion reconstruction error;
- flicker and shimmer on thin/sub-pixel structures;
- edge and silhouette retention;
- temporal stability under camera motion;
- UI/text readability and overlay stability;
- generated-frame warping and object-interaction errors;
- latency-to-photon and simulation/input response.

Unreal's TSR documentation explicitly discusses the balance between ghosting and flicker, while its thin-geometry guidance describes instability around partially covered sub-pixel features. These are first-class benchmark cases, not cosmetic edge conditions: https://dev.epicgames.com/documentation/unreal-engine/thin-geometry-detection-with-temporal-super-resolution.

A candidate that increases displayed cadence but fails temporal quality or worsens input latency must not be reported as an unqualified performance win. Report both the visual smoothness gain and any additional latency or reconstruction cost.

### Scientific and robotics separation

For scientific inspection, simulation, robotics and engineering visualization, generated frames are presentation-only. Preserve a separately addressable native frame and authoritative simulation-state ID for every actual observation. Measurement overlays, units, confidence intervals and safety-critical indicators must bind to the authoritative state, not to an interpolated image.

A generated image may make motion easier to view; it must not create a synthetic physical observation, hide an uncertainty interval, alter a measured edge position, or cause a downstream algorithm to treat an interpolated frame as new evidence. The receipt should label every frame as native_render, upscaled_native_render, or generated_presentation_frame.

### Fairness rules

Compare reconstruction lanes at the same output resolution and matched task-relevant quality, while also recording their different internal resolutions and costs. Do not force the same internal resolution when the purpose of the feature is to reduce rendering resolution; instead, measure the full quality/performance Pareto curve.

For a frame-generation lane, report native render time and generated displayed cadence separately. The generated frame does not erase the cost or latency of producing the native frame that anchors it.

A native-resolution baseline remains mandatory. Vendor-generated or temporally reconstructed output may be a better user experience, but it must not replace the baseline or obscure the separate costs of simulation, rendering, reconstruction and presentation.


The frame provenance schema and executable fixture are `docs/schemas/render-frame-provenance-v1.schema.json` and `benchmarks/rendering/fixtures/render-frame-provenance-v1.example.json`. A completed frame-generation receipt without a matching provenance sidecar is rejected.


**Qualification status limitation:** Ed25519 key verification, trusted-key rotation/revocation, and validator identity policy are not yet implemented. The current bundle validator rejects `qualification_state: qualified`, even when an attestation-shaped object is present. This is intentional fail-closed behavior, not an omission to be silently bypassed.
