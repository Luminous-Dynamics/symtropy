# Telemetry Material ABI and Qualification Contract v0.1

**Status:** host-side ABI tests and WESL source parser coverage are implemented. Actual Bevy pipeline compilation, material instantiation, GPU execution, screenshots, and semantic visual qualification are still pending. The original vertex-deformation shader was absent from repository history and has not been reconstructed.

## 1. Material bindings

The Rust declarations are authoritative:

- crates/bridges/symtropy-render-bridge/src/material.rs
- crates/bridges/symtropy-render-bridge/src/telemetry_ssbo.rs

The TelemetryExtension declares:

| Binding | Resource | Access |
|---:|---|---|
| 100 | TelemetrySettings | Uniform |
| 101 | NodeTelemetryGpu array | Read-only storage buffer |

The current registered shader, assets/shaders/telemetry_tint.wesl, is fragment-only. The material uses Bevy's default vertex path, so the shader does not currently displace mesh vertices.

## 2. Host-to-shader layouts

TelemetrySettings is 16 bytes and 16-byte aligned:

| Offset | Field | Type |
|---:|---|---|
| 0 | node_index | u32 |
| 4 | time | f32 |
| 8 | deformation_scale | f32, currently used as bounded tint strength |
| 12 | noise_frequency | f32, reserved by the current tint shader |

NodeTelemetryGpu is 64 bytes and 16-byte aligned:

| Offset | Field | Type / semantics |
|---:|---|---|
| 0 | position | vec3<f32> |
| 12 | variational_free_energy | f32 |
| 16 | bandwidth_bps | f32, bits/s |
| 20 | latency_ms | f32, ms |
| 24 | tunnel_state | u32 categorical code |
| 28 | dht_holding_completeness | f32 |
| 32 | gossip_frequency_hz | f32, Hz |
| 36 | validation_failure_count | u32 |
| 40 | wasm_memory_fraction | f32 |
| 44 | last_hot_reload_time | f32, relative seconds |
| 48 | holographic_coherence | f32 domain metric |
| 52 | thermal_gradient | f32; producer currently supplies absolute-like Kelvin values, so the field comment's "Kelvin delta" definition remains unresolved |
| 56 | circuit_load | f32 |
| 60 | padding | f32 |

LinkTelemetryGpu is 32 bytes and 16-byte aligned: source index at 0, target index at 4, thickness at 8, velocity at 12, and RGBA color at 16. The CPU-side link vector is populated by the launcher telemetry producer, but binding 101 currently carries only the node array. Link geometry is not implemented by this material path.

The host ABI tests assert struct sizes, alignments, and field offsets. They do not prove that a GPU pipeline uses the same layout; that still requires WESL resolution and an actual Bevy pipeline compile.

## 3. Stable tunnel-state semantics

The host defines TunnelState as a repr(u32) enum. The shader and producers share this numeric contract:

| Value | Rust variant | Meaning | Tint class |
|---:|---|---|---|
| 0 | Disconnected | No active authenticated tunnel | Neutral gray |
| 1 | SovereignSecure | Sovereign hybrid post-quantum tunnel established | Blue |
| 2 | FallbackSecure | Fallback-secure tunnel | Amber |
| 3 | UnvettedOrUntrusted | Unvetted, untrusted, or malicious peer | Red |

The current producers emit state 1 for the player and crew, state 3 for rogue Null Drones, and state 2 for sabotaged infrastructure. The tint for state 3 is independent of DHT completeness: zero or missing DHT data must not visually suppress the untrusted warning.

These categories describe the application's current telemetry enum. They are not a cryptographic verification of the tunnel itself; the display faithfully visualizes the host-supplied categorical value.

## 4. Current telemetry tint shader

The old material referenced shaders/telemetry_deform.wgsl from both vertex and fragment hooks. The file is absent from the repository asset tree and has no path history, so no historical implementation can be recovered.

A new shaders/telemetry_tint.wesl implementation has been authored. Its bounded scope is:

1. Read one NodeTelemetryGpu entry by node_index, but only after checking node_index against arrayLength(&nodes).
2. Apply categorical tunnel-state color to the StandardMaterial base color.
3. Use deformation_scale as a clamped overlay strength in [0,1]; its name is historical and does not currently imply geometry displacement.
4. Leave base alpha and surface silhouette unchanged.
5. Preserve Bevy's standard vertex path and route fragment output through the Bevy forward/deferred branches.
6. Leave the original StandardMaterial color unchanged if the node array is empty or node_index is out of range.
7. Sanitize non-finite or implausibly large overlay strength values before use.

The default overlay strength is 0.65. The tint path intentionally does not use DHT completeness to attenuate the categorical trust warning.

This implementation is not vertex deformation. The historical deformation path remains out of scope until matching main, prepass, shadow, deferred, and forward geometry paths can be defined and independently qualified.

## 5. Semantic issues still open

- Variational free energy is not globally normalized by the current producers. Do not map it directly to color or geometry until a reference range and transform are declared.
- Bandwidth spans orders of magnitude. Any future encoding needs a declared logarithmic/piecewise transform and saturation semantics.
- Holographic coherence is a domain metric, not independently calibrated physical truth.
- thermal_gradient is documented as a Kelvin delta, but producer code assigns values around 288–310 K and adds impulse-derived offsets. Reconcile whether the field represents absolute temperature or a temperature difference before using a scientific label.
- Missing node data falls back to unchanged material appearance. A future UI must visually distinguish missing telemetry from a secure state; this first material only uses the categorical code when a node record exists.
- The launcher now assigns TelemetryMaterial instances to 3D NullDrone entities using the entity-to-node map built during the same telemetry hydration pass and the live nodes-buffer handle. Missing node data sets the material index to an out-of-range sentinel instead of retaining a stale index. This closes host-side component/material assignment; actual material extraction, shader pipeline creation, GPU drawing and rendered output remain unqualified.

## 6. Qualification ladder

| Stage | Required evidence | Current state |
|---|---|---|
| Host ABI | Rust size/alignment/offset tests | Implemented; CI pending on current Bevy migration head |
| WESL syntax | Parser test for telemetry_tint.wesl | Implemented; CI pending on current Bevy migration head |
| WESL import resolution | Resolve Bevy 0.20.1 PBR imports and conditional branches | Not qualified |
| Bevy pipeline | Compile forward and deferred/prepass variants | Not qualified |
| Material integration | Assign TelemetryMaterial to 3D NullDrone entities with same-frame node index and live buffer handle | Host-side assignment implemented; GPU extraction not qualified |
| GPU execution | Render on a named adapter/device and retain captures | Not qualified |
| Semantic correctness | Known-value state fixtures, out-of-range/empty buffer and missing-data tests | Host state codes tested; GPU output not qualified |
| Performance | Paired-run receipts with raw CPU/GPU timing samples | Not measured |

A parser pass is not an import-resolution pass. A pipeline compile is not a semantic pass. A screenshot is not a performance benchmark. No telemetry rendering feature should be labelled production-qualified until each required rung has its own evidence.
