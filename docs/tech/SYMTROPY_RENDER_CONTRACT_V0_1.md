# Symtropy Render Contract v0.1

**Status:** initial engine-neutral Rust implementation; no renderer adapter or measured result is claimed.  
**Date:** 2026-12-16

## Purpose

Render Contract describes the visual intent and quality envelope of a scene independently from the rendering engine. A Bevy adapter, another engine adapter, or an experimental renderer may consume the same profile.

The contract owns:
- profile identity and schema version;
- target platform and output resolution;
- frame-time and GPU-memory budgets;
- required versus optional rendering capabilities;
- explicit capability negotiation and degradation reasons;
- a self-contained machine-readable plan that records profile kind, degradation policy, requested target, actual backend target, backend identity and raw backend limits, plus the requested and supported feature sets, with an unambiguous NOT_RUN execution state and NOT_MEASURED performance state.

It does not own the GPU device, render graph, shader compiler, mesh upload, material system or draw calls.

## 1. Paradigm: visual intent is an input, not an engine configuration

A traditional engine project often embeds quality settings in project files, materials, cameras, post-processing settings and platform-specific conditionals. The same scene therefore acquires different behavior in each build.

Render Contract makes the target explicit:
- what visual/semantic properties must be preserved;
- what quality/performance budget is intended;
- which capabilities are mandatory;
- which features are optional experiments;
- what the adapter may omit and what it must refuse.

An optional capability disappearing must be observable. A required scientific overlay disappearing must block the profile rather than silently produce a misleading image.

## 2. Initial profile families

| Profile | Target | Resolution | FPS | p95 budget | p99 budget |
|---|---|---:|---:|---:|---:|
| Portable | Web | 1280×720 | 60 | 16.67 ms | 20.83 ms |
| Mobile balanced | Mobile | 1280×720 | 30 | 33.33 ms | 41.67 ms |
| Desktop balanced | Desktop | 1920×1080 | 60 | 16.67 ms | 20.83 ms |
| Desktop high refresh | Desktop | 2560×1440 | 120 | 8.33 ms | 10.42 ms |
| Cinematic | Offline | 3840×2160 | 24 output FPS | Not applicable | Not applicable |
| Scientific inspection | Desktop | 2560×1440 | 60 | 16.67 ms | 20.83 ms |

Realtime budgets are targets, not measured performance. Offline profiles specify output cadence but deliberately have no realtime p95/p99 deadline. Realtime budgets require a named hardware profile and the independent benchmark protocol before qualification.

### Scientific inspection is intentionally different

A scientific display must preserve calibrated color, units/scale and uncertainty visualization. It may not trade away those semantics for performance or visual style. A missing required capability returns BLOCKED.

Cinematic ray tracing and temporal denoising, and desktop mesh shaders, are optional capabilities in the initial profiles. Their absence yields DEGRADED, not a false success and not a pretend equivalent replacement.

## 3. Capability negotiation

A backend reports its actual target platform, renderer name/version, graphics API, device identity, driver version, capability set and hardware limits. A missing driver version degrades reproducibility status; it is not synthesized. A Web profile cannot silently bind to a Desktop backend merely because both report raster PBR. A profile is compared against it using deterministic rules:

- READY: all required and optional capabilities are available; backend reports its basic limits.
- DEGRADED: all required capabilities are available, but one or more optional features or backend facts are absent. Each omission is listed.
- BLOCKED: a required capability is missing, a hard target limit is exceeded, or the profile forbids optional degradation.

No feature is silently substituted. The adapter may request an explicit fallback policy in a future schema revision, but v0.1 only records availability and status.

The planner does not call the renderer, test a shader, or measure frame time. Its output always records:
- execution = NOT_RUN;
- performance qualification = NOT_MEASURED.

## 4. Memory budget semantics

Realtime profiles declare frame-time budgets; offline profiles declare output cadence without pretending to have a realtime deadline. Both declare a reserved GPU memory fraction. The planner subtracts that fraction from the backend's reported total device budget to produce a usable planning budget.

For example, an 8 GiB device with 20% reserved yields approximately 6.4 GiB as the usable asset/render planning budget. This is not the currently free memory, and it is not proof that a particular scene fits. Runtime profiling must verify resident textures, transient upload allocations, render targets, buffers, OS and driver use.

When the backend does not report a memory budget, the plan becomes DEGRADED; no guessed memory figure is inserted.

## 5. Rust API

The engine-neutral package is symtropy-render-contract. It has no Bevy or wgpu dependency.

Core types:
- RenderProfile: versioned scene intent and quality budget;
- BackendIdentity: renderer, graphics API, device and driver identity;
- BackendCapabilities: capabilities reported by an adapter/device;
- RenderPlan: explicit result, profile kind, both target platforms, backend identity, raw device limits, declared/supported feature sets, recomputed reasons and a domain-separated content fingerprint;
- RenderFeature: supported capability vocabulary;
- RenderPlanStatus: Ready, Degraded, Blocked;
- PerformanceMode: realtime or offline, with p95/p99 deadlines only for realtime profiles.

The initial implementation provides profile constructors for portable, mobile, desktop-balanced, desktop-high-refresh, cinematic and scientific-inspection targets. Canonical JSON fixtures for all six profiles live under [benchmarks/rendering/profiles](../../benchmarks/rendering/profiles/). The machine-readable contracts are published in [render-profile-v1.schema.json](../schemas/render-profile-v1.schema.json), [render-backend-capabilities-v1.schema.json](../schemas/render-backend-capabilities-v1.schema.json) and [render-plan-v1.schema.json](../schemas/render-plan-v1.schema.json).

## 6. Adapter boundaries

A future Bevy adapter should:
1. detect target platform and renderer backend;
2. report actual features and device limits;
3. request a RenderPlan;
4. refuse to activate a blocked plan;
5. expose degraded decisions in diagnostics and telemetry;
6. map enabled features to Bevy materials, render graph, shader definitions and quality controls;
7. emit runtime measurements and render receipts separately.

An alternative engine adapter should consume the same contract. The contract itself must not import Bevy types.

## 7. Qualification and benchmarks

The contract should be tested separately from rendered output:
- deterministic profile serialization;
- schema-version rejection;
- duplicate or conflicting feature declarations;
- missing required capability → blocked;
- missing optional capability → explicitly degraded;
- no memory report → degraded;
- resolution exceeding device limit → blocked;
- optional degradation forbidden → blocked;
- no fake pass when execution/performance has not run.

Renderer performance remains a separate measured suite: CPU/GPU frame-time p50/p95/p99, memory residency, loading, shader compilation, visual/temporal regression and accessibility. See benchmarks/rendering/README.md.

## 8. Current implementation boundary

Implemented in the initial Rust crate:
- serializable versioned profile, backend identity/capabilities and self-contained plan types;
- six profile families;
- required/optional feature negotiation;
- texture dimension checks;
- GPU memory reserve calculation;
- non-compensatory ready/degraded/blocked semantics;
- tests for minimal portability, canonical JSON profile fixtures, missing mesh shaders, scientific requirements, target mismatch, resolution blocking, memory reporting, realtime/offline budget semantics, profile/backend/plan fingerprinting, feature-decision tampering, fabricated reason rejection, plan-status consistency, validation and JSON round trips.

Not implemented:
- Bevy adapter and plugin;
- automatic hardware capability discovery;
- render-graph or material activation;
- visual regression image generation;
- GPU performance measurement;
- renderer execution or signed receipts.

This is a policy/contract foundation, not a renderer and not proof of visual or performance quality.
