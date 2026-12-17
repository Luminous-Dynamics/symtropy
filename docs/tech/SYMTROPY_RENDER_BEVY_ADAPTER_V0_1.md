# Symtropy Bevy Render Adapter v0.1

**Status:** architecture proposal against Bevy 0.20.1; API compilation and runtime discovery are not yet implemented or qualified.  
**Purpose:** translate Bevy runtime observations into the engine-neutral Render Contract without overstating hardware, renderer, or scientific capabilities.

## 1. Adapter responsibility

The adapter is a translator and evidence collector, not a second renderer.

It must:

1. Observe the initialized Bevy render sub-app and actual wgpu device/adapter.
2. Build a backend observation record from values actually reported by the runtime.
3. Run explicit renderer probes for features that cannot be inferred from device metadata.
4. Attach evidence provenance and confidence to each capability.
5. Ask the engine-neutral planner to evaluate a profile.
6. Refuse to activate a blocked plan and expose every degradation reason.
7. Emit a separate render-evidence receipt only after execution and measurements exist.

The adapter must not turn profile requests, compile-time features, expected device support, or environment variables into claims that a runtime feature is available.

## 2. Bevy 0.20.1 data sources

Bevy's render settings documentation directs applications to the runtime RenderDevice features, RenderDevice limits, and RenderAdapterInfo resource for actual rendering information. WgpuSettings controls initialization; explicitly requesting unsupported features may cause renderer initialization to fail. See:

- Bevy render module: https://docs.rs/bevy/0.20.1/bevy/render/
- Bevy render settings: https://docs.rs/bevy/0.20.1/bevy/render/settings/
- Bevy RenderAdapterInfo: https://docs.rs/bevy/0.20.1/bevy/render/renderer/struct.RenderAdapterInfo.html
- wgpu 30.0.1 AdapterInfo: https://docs.rs/wgpu/30.0.1/wgpu/struct.AdapterInfo.html

| Runtime observation | Use in the contract | Limitation |
|---|---|---|
| RenderAdapterInfo / wgpu AdapterInfo | Adapter name, vendor/device IDs, device type, bus ID when available, driver name/info and graphics backend | Identity report, not a benchmark result |
| RenderDevice features | Features enabled on the actual wgpu device | Not the complete superset of what the physical adapter might support |
| RenderDevice limits | Limits exposed by the initialized wgpu device | These describe the created device's effective limits, not the adapter's complete physical maxima; retain adapter limits separately if they are queried |
| Adapter-level feature/limit queries, if exposed through the exact Bevy 0.20.1 API | Potential adapter capability data, retained separately from enabled device data | Must be confirmed against the exact 0.20.1 source and never inferred from device features |
| Target compilation / runtime platform | Web, mobile, desktop or offline target class | Graphics backend is not the same thing as deployment platform |
| Platform-specific memory instrumentation | GPU memory budget, if actually reported | wgpu AdapterInfo does not contain total VRAM or a portable memory-budget field |

The initial adapter should prefer missing information over guessed information. In particular, report gpu_memory_budget_bytes as absent until a supported platform-specific memory-budget source is implemented and identified. This should produce an explicit degraded reproducibility/budget state, not a synthetic VRAM estimate.

Keep three different limit sets separate where available: reported adapter limits, effective limits on the created device, and Symtropy profile limits. Do not relabel created-device limits as adapter maxima. Never compare a profile against one and serialize another as though they were the same.

## 3. The capability evidence ladder

The current flat capability set is useful for v1 negotiation, but its entries do not carry evidence strength. That is too weak for a renderer that wants to make scientific or performance claims.

Adopt this model in the next contract revision:

| Layer | Capability examples | Minimum evidence |
|---|---|---|
| Hardware/API | Compute, timestamp queries, texture formats, subgroup operations, mesh-shader API support | Runtime adapter/device report; preserve whether the fact came from the adapter or enabled device |
| Engine/render path | Bevy PBR path, transmission permutation, mesh-shader path, Solari path, offscreen capture | Plugin/pass registered and initialized; a probe pipeline compiles and executes |
| Symtropy semantics | Calibrated color mapping, units/scale overlay, uncertainty display, provenance annotation | Symtropy implementation present and scenario-specific semantic tests pass |

A capability assertion should eventually contain:

- capability_id
- layer: hardware_api, engine_path, or symtropy_semantic
- state: reported, probed, qualified, or unavailable
- evidence_refs: runtime observation, compiled pipeline receipt, fixture capture, or independent validation
- observed_at and the exact build/device identity where applicable

A profile should specify the minimum evidence state for each required capability. This prevents a reported API feature from satisfying a profile that requires a tested render path, and prevents a successfully rendered overlay from being treated as a scientifically calibrated overlay without semantic validation.

**Important:** BLAKE3 fingerprints establish that a record has not changed relative to its hashed bytes. They do not authenticate who produced the record, prove the device report is truthful, or prove a rendering feature works. Authenticity requires a trusted collector/attestation; functional capability requires a probe; qualification requires independent evidence.

## 4. Conservative mapping of current v1 features

Until the contract receives layered capability assertions, use this conservative mapping:

| Current RenderFeature | Evidence needed before declaring support |
|---|---|
| RasterPbr | Bevy PBR path initialized and a minimal PBR probe renders |
| ScreenSpaceTransmission | Required material permutation compiles and a fixed transmission probe renders |
| MeshShaders | Exact native path is available, pipeline compiles, and a geometry fixture passes; do not infer from a generic feature name |
| RayTracing | Solari path initialized, required device support confirmed and a fixed lighting probe completes |
| TemporalDenoising | Temporal history/denoising path initialized and a motion sequence passes temporal checks |
| CalibratedColorOutput | Color transform, output color space and display calibration evidence are present; absent display calibration means unavailable |
| UnitsAndScaleOverlay | Symtropy overlay plugin is active and a known-unit fixture passes |
| UncertaintyVisualization | Value-to-visual mapping is registered and known uncertainty fixtures pass; never encode unknown as zero uncertainty |
| GpuTimestampQueries | Timestamp feature is available on the created device and timestamps are successfully collected |
| OffscreenCapture | Offscreen target/readback path completes and artifact bytes are retained |
| ComputeShaders | Device supports the needed compute path and a probe dispatch completes |

A feature is reported when runtime metadata says it is present. It is probed only after the relevant pipeline or operation succeeds. It is qualified only after the relevant frozen scenario passes with retained evidence and independent validation.

Bevy 0.20's Solari path and WESL shader adoption make these useful optional lanes, not reasons to silently switch the default renderer: https://bevy.org/news/bevy-0-20/.

## 5. Adapter lifecycle and fail-closed states

Use an explicit lifecycle:

PendingRenderApp → Observed → Probing → Planned → Active | Degraded | Blocked

- PendingRenderApp: Bevy render resources do not yet exist. No backend report is emitted.
- Observed: adapter identity, backend, enabled device features and device limits are captured.
- Probing: optional compile/render probes execute in an isolated, non-user-mutating path.
- Planned: a validated Render Plan is generated from the observation plus probe results.
- Active: the plan is ready and the selected feature set has been applied.
- Degraded: only explicitly optional features are missing; exact fallbacks are named.
- Blocked: any required feature, platform match, or mandatory renderer probe is absent or inconclusive.

If the renderer is absent, initialized late, recreated after device loss, or changes adapter, invalidate the prior observation and produce a new device-bound report. Device identity and plan fingerprints must change when the adapter, driver, renderer build or shader manifest changes.

Do not enable Solari, mesh shaders, transmission, or an experimental pass simply because it appears in a profile. The plan chooses a candidate; the adapter must prove the concrete runtime path and then apply it.

## 6. Required negative controls

The adapter test suite must reject or degrade these cases:

1. No RenderDevice / no initialized render sub-app: remain PendingRenderApp; never emit Ready.
2. Adapter reports a feature but the created device did not enable it: do not claim it as usable by the current device.
3. A requested WgpuSettings feature causes initialization failure: fail initialization; do not write a successful backend report.
4. Shader or pipeline probe fails: capability is unavailable even if the API feature exists.
5. Adapter name exists but driver information is empty: retain partial identity and mark reproducibility degraded.
6. No memory-budget API exists: leave GPU memory budget absent; never derive total VRAM from marketing model names.
7. Software/fallback adapter is active: record its actual device type/backend and compare only against a software/fallback lane.
8. Timestamp feature exists but readback is unsupported or fails: GPU frame-time metric is unavailable, not copied from CPU timing.
9. Device loss or adapter recreation: invalidate prior backend and plan fingerprints.
10. A scientific overlay renders but its known-value calibration fixture fails: semantic feature remains unqualified.

## 7. Suggested crate boundary

After PR #8097's engine-neutral contract is qualified, add a new workspace crate:

crates/bridges/symtropy-render-contract-bevy

It should depend on the v1 contract and exact Bevy 0.20.1 runtime types. Keep the neutral contract free of Bevy/wgpu.

The Bevy adapter should expose pure translation functions where practical:

- observe_backend(...) → BackendObservation
- probe_capabilities(...) → Vec<CapabilityAssertion>
- to_contract_capabilities(...) → BackendCapabilities
- plan_profile(...) → ValidatedRenderPlan
- apply_render_plan(...) → ActivationReceipt

The runtime resource access and GPU probes remain Bevy systems. The conversion and policy logic should be unit-testable without creating a window or GPU.

Do not implement adapter code until the exact 0.20.1 compile checks have passed and the RenderDevice / RenderAdapterInfo resource lifecycle is verified against the tagged source.

## 8. Qualification gates

A mergeable adapter requires:

- exact-head Bevy 0.20.1 workspace compile and test;
- no panic if render resources are absent or arrive after startup;
- correct distinction between adapter identity, enabled device features and requested device limits;
- no guessed VRAM or display calibration;
- one passing probe per required engine/render-path capability;
- negative-control failures from Section 6;
- a ROOM-TWIN receipt that binds the scenario manifest, plan fingerprint, build, device, captures and raw timing samples;
- independent validation before a profile is labelled qualified.

This is the key architecture boundary: Bevy reports what the runtime and device expose; Symtropy probes what the renderer actually does; independent assurance decides what can be claimed.
