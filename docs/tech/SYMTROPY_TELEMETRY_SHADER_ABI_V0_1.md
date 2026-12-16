# Telemetry Material ABI and Qualification Contract v0.1

**Status:** ABI specification and host-layout tests; shader asset and render-path implementation remain blocked. This document does not claim that telemetry deformation is currently renderable.

## 1. Current bindings

The authoritative Rust declarations are:

- \`crates/bridges/symtropy-render-bridge/src/material.rs\`
- \`crates/bridges/symtropy-render-bridge/src/telemetry_ssbo.rs\`

The current \`TelemetryExtension\` declares:

| Binding | Resource | Access |
|---:|---|---|
| 100 | \`TelemetrySettings\` | Uniform |
| 101 | \`NodeTelemetryGpu[]\` | Read-only storage buffer |

The expected settings layout is 16 bytes:

| Offset | Field | Type |
|---:|---|---|
| 0 | \`node_index\` | u32 |
| 4 | \`time\` | f32 |
| 8 | \`deformation_scale\` | f32 |
| 12 | \`noise_frequency\` | f32 |

The expected node layout is 64 bytes, with 16-byte structure alignment:

| Offset | Field | Type / semantic |
|---:|---|---|
| 0 | \`position\` | vec3<f32> |
| 12 | \`variational_free_energy\` | f32 |
| 16 | \`bandwidth_bps\` | f32, bits/s |
| 20 | \`latency_ms\` | f32, ms |
| 24 | \`tunnel_state\` | u32 categorical state |
| 28 | \`dht_holding_completeness\` | f32, nominally [0,1] |
| 32 | \`gossip_frequency_hz\` | f32, Hz |
| 36 | \`validation_failure_count\` | u32 |
| 40 | \`wasm_memory_fraction\` | f32, nominally [0,1] |
| 44 | \`last_hot_reload_time\` | f32, relative seconds |
| 48 | \`holographic_coherence\` | f32, domain metric |
| 52 | \`thermal_gradient\` | f32, semantic definition unresolved |
| 56 | \`circuit_load\` | f32, nominally [0,1] |
| 60 | \`_padding\` | f32 padding |

The separately declared \`LinkTelemetryGpu\` layout is 32 bytes, 16-byte aligned: source index at 0, target index at 4, thickness at 8, particle velocity at 12, and RGBA color at 16.

The link layout exists on the CPU side, but the current \`TelemetryExtension\` binds only the node array. Link geometry and the link buffer are not yet connected by this material path.

## 2. Source and asset status

The material currently references \`shaders/telemetry_deform.wgsl\` from both its vertex and fragment shader hooks. That file is absent from the current repository asset tree, and GitHub's path history contains no commits for that path. We therefore cannot recover a previous canonical implementation.

The root launcher telemetry system and the render bridge storage-buffer code now use the Bevy 0.20 \`ShaderBuffer::new(Vec<T>, ...)\`, \`clear()\`, and \`extend_from_slice()\` APIs. This only establishes that host-side data can be packaged; it does not establish a working shader or draw path.

## 3. Semantic concerns to settle before authoring a shader

- \`tunnel_state\` is categorical. It must use discrete branches, never interpolate between state numbers.
- \`bandwidth_bps\` spans orders of magnitude in the current producers; direct linear color or geometry scaling would saturate. Any transform must declare a reference range and logarithmic or piecewise mapping.
- \`variational_free_energy\` is not globally normalized by the current producers. A shader must handle out-of-range and non-finite values explicitly.
- \`holographic_coherence\` is a domain metric, not an independently calibrated physical quantity.
- The \`thermal_gradient\` field comment says Kelvin delta, while current producer code assigns values around 288–310 K. The semantic meaning must be reconciled before labeling the visualization as a gradient.
- Empty node arrays and an out-of-range \`node_index\` must take a deterministic fallback path, without out-of-bounds storage reads or NaN/Inf propagation.
- Missing/unknown telemetry must remain visibly unknown. It must not be encoded as zero confidence, zero temperature, zero latency, or a secure state.

## 4. Telemetry tint behavior and future deformation contract

The new tint shader applies a discrete material tint by `tunnel_state`: 0 disconnected/unknown, 1 secure, 2 fallback-secure, and 3 unvetted/untrusted. The categorical trust-state tint is independent of DHT completeness so missing/incomplete DHT data cannot visually suppress an untrusted state. It bounds-checks `node_index` against `arrayLength(&nodes)`; an empty/out-of-range buffer leaves the StandardMaterial color unchanged. The public `deformation_scale` setting is temporarily treated as tint strength (default 0.65, clamped to [0,1]); its name is historical and misleading, and it does not deform vertices. Non-finite or implausibly large scalar inputs are neutralized before use. The shader leaves alpha/silhouette unchanged and runs Bevy PBR processing through the forward/deferred fragment branches.

The former geometry-deformation goal remains a distinct future implementation. It must not be enabled until matching main, prepass, shadow and deferred geometry paths have been qualified.

A new shader may be authored as a new implementation, not as a reconstruction of a nonexistent historical file. It must:

1. Compile as Bevy 0.20.1 WESL against the exact 0.20.1 package imports.
2. Preserve Bevy's forward and prepass interfaces, including motion-vector outputs where enabled, or explicitly declare and gate unsupported combinations.
3. Validate \`node_index < arrayLength(&nodes)\` before reading the node array.
4. Keep deformation bounded by the declared profile and avoid invalid normalization or divisions.
5. Define units, reference ranges, clipping, categorical treatment, missing-value rendering, and color-space behavior.
6. Preserve standard PBR alpha-discard, deferred/forward behavior and post-lighting processing where those pipelines are enabled.
7. Be exercised by known-value CPU fixtures, WESL parsing and resolution, pipeline compilation, and a GPU capture scenario.
8. Include negative controls for empty buffers, out-of-range indices, NaN/Inf values, maximum values, missing data, and categorical state transitions.

## 5. Qualification ladder

| Stage | Evidence | State |
|---|---|---|
| Host ABI | Rust size/alignment/field-offset tests | CI test required |
| WESL syntax | Parser test for nd slicing, holographic, CRT and telemetry tint assets | CI test required |
| WESL resolution | Bevy-compatible import resolution | Not done |
| Pipeline | Actual Bevy 0.20.1 telemetry-tint pipeline compile for forward and deferred/prepass variants | Not done |
| GPU execution | Capture on a named renderer/device | Not done |
| Semantic correctness | Known-value, boundary, missing-value and categorical fixtures | Not done |
| Performance | Paired-run receipts with raw GPU/CPU timings | Not done |

A syntax or ABI pass cannot be reported as a shader-pipeline pass. A compiled pipeline cannot be reported as a semantically qualified visualization. A screenshot cannot be reported as a GPU performance benchmark.
