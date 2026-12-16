# Symtropy Renderer Architecture v0.3

**Status:** architecture decision proposed; Bevy 0.20.1 migration remains a candidate until exact-head CI and visual qualification pass.  
**Date:** 2026-12-16  
**Scope:** public Symtropy workspace.

## Executive decision

**Do not build a complete replacement renderer. Build a Symtropy-owned rendering platform on top of Bevy.**

Bevy already provides the ECS, render graph, cameras, materials, asset integration, pipeline management and cross-platform wgpu backend. Replacing those pieces would create a second engine-sized maintenance obligation and divert effort from Symtropy's distinctive work.

Symtropy should own:
- visual semantics and a versioned material grammar;
- scene composition, biome/lighting profiles and visual-state transitions;
- quality/performance budgets attached to assets and scenes;
- WESL shader modules and application-specific post-processing;
- 4D slicing, telemetry, scientific visualization and other domain-specific GPU algorithms;
- cross-representation links between canonical assets, simulation models and render proxies;
- render qualification, regression capture, GPU telemetry and reproducible benchmark fixtures.

Bevy should own:
- the default rasterization path and platform backends;
- ordinary PBR and StandardMaterial behavior;
- render scheduling, pipeline caching and resource lifetime;
- conventional mesh/texture upload, camera and window systems;
- general asset loading and renderer compatibility.

Specialized third-party systems should be adopted when they measurably improve a capability without making the architecture engine-dependent.

## 1. Why a standalone renderer is the wrong next investment

A production renderer requires more than rasterization:
- device and queue management across Vulkan, Metal, DX12 and WebGPU;
- shader compilation and pipeline caching;
- material binding models and descriptor/resource lifetime;
- visibility, culling, depth/prepass, shadows, transparency and post-processing;
- texture and geometry streaming;
- memory residency, device loss, validation and debugging tools;
- platform-specific fallback and accessibility paths.

Building these from scratch would duplicate an established subsystem before Symtropy has a measured use case that Bevy cannot meet.

A replacement renderer becomes a legitimate research project only when a frozen benchmark demonstrates a structural limitation that cannot be addressed through a Bevy render-graph node, custom material, render phase, specialized GPU compute pass or optional renderer extension. Any such project must have a bounded scope and a validated fallback path.

## 2. Layered architecture

| Layer | Owner | Responsibility |
|---|---|---|
| Visual intent contract | Symtropy | quality tier, visual state, semantic material intent, target constraints |
| Canonical object / Asset Foundry | Symtropy | identity, provenance, rights, source and multiple representations |
| Render profile compiler | Symtropy | map declared intent to renderer features, quality settings and artifact budgets |
| Scene and world grammar | Symtropy | biome lighting, atmosphere, ecology, civic and repair states |
| Domain rendering extensions | Symtropy | 4D slicing, telemetry visualization, procedural ecology, scientific views |
| Default render backend | Bevy | PBR, rasterization, pipeline scheduling and platform integration |
| Optional advanced backends | Bevy / specialized plugins | Solari, mesh shaders and hardware-specific experiments |
| Independent qualification | Symtropy | image quality, temporal stability, frame-time/memory budgets and regression evidence |

The visual-intent layer should be a typed policy and compilation layer, not a second scene graph that mirrors all Bevy components.

## 3. Rendering profiles

Profiles state the quality envelope, not a promise that every GPU feature exists.

Initial profiles:
- portable: WebGPU/handheld capability floor, conservative material path, bounded texture memory and particle count;
- desktop-balanced: ordinary gameplay path, stable 60 FPS target at 1080p on declared reference hardware;
- desktop-high-refresh: performance-oriented 120 FPS target at 1440p on declared reference hardware;
- cinematic: higher-quality lighting, temporal sampling and offline capture; not a gameplay guarantee;
- scientific-inspection: legible data overlays, calibrated color, units, uncertainty and deterministic camera/scale controls.

For each profile record:
- renderer and backend version;
- target OS/GPU class and graphics API;
- resolution, refresh rate, anti-aliasing and upscaling mode;
- texture codec/mip policy and resident texture budget;
- geometry, instance, material and particle limits;
- shadow, fog, atmosphere and post-process choices;
- image/temporal quality tolerances;
- CPU/GPU frame-time and memory budgets;
- unsupported features and fallback behavior.

A profile may not silently substitute a materially different shader or visual property. Fallbacks are explicit and tested.

## 4. Bevy 0.20.1 as the intended backend

The migration candidate pins the Bevy 0.20.1 family consistently. It adopts WESL for shader modules and keeps the ordinary PBR path as the first-class production route.

Bevy 0.20's mesh-shader support is an optional specialized path, not the new default renderer. It is a low-level API, is not a general replacement for StandardMaterial, and requires platform-specific fallback. It is not a web default. The first use cases worth measuring are:
- dense procedural foliage and reed fields;
- repeated high-detail modular infrastructure;
- visualization of large point/meshlet data sets;
- specialized scientific geometry that benefits from GPU-driven drawing.

Do not implement a mesh-shader path until a GPU benchmark shows CPU submission or ordinary mesh rendering is a real bottleneck.

Solari remains an experimental/cinematic lane until it passes temporal stability, hardware coverage, memory and performance budgets for a target scene. Its features, denoising, shadows and motion behavior must be tested independently.

## 5. Symtropy's distinctive rendering work

Prioritize domain-specific capabilities with measurable value:

1. **4D / N-dimensional visualization.** Preserve the physical source state and make slicing/projection parameters explicit. A 3D cross-section is a view, not a replacement for the source geometry.
2. **Telemetry and causal overlays.** Make units, provenance, uncertainty and freshness visible. Data colors and deformations must not imply a physical field that was not measured or qualified.
3. **Living-world material grammar.** Consistent material families for wetland, fungal, repaired, civic, robotic and hazard states, with fixed reference renders.
4. **Procedural ecology.** GPU-driven vegetation and atmospheric particles with explicit ecological and rendering budgets.
5. **Visual memory.** Repair, wear and environmental history should be represented as semantic state layers, not destructive edits to the canonical source asset.
6. **Scientific render mode.** Calibrated color maps, units, uncertainty visualization, view/camera receipts and scale bars, separate from cinematic color grading.

## 6. Renderer independence without premature engine abstraction

The canonical asset and render-intent schemas should remain engine-neutral. The first runtime adapter can be Bevy-specific. Do not add generic abstractions for hypothetical future engines.

The boundary is:
- canonical source and representation metadata must not depend on Bevy component types;
- render profiles and semantic materials must be serializable/versioned;
- Bevy components, materials, shaders and render graph nodes belong in the Bevy adapter;
- image, camera, quality and performance receipts are emitted by the renderer adapter and consumed by the independent qualification layer.

## 7. Release and migration gates

Do not change the primary branch pin until:
1. all active workspace Bevy dependencies resolve to one compatible 0.20.1 family;
2. the Rust toolchain meets Bevy and Lightyear MSRV, and is explicitly pinned;
3. direct GPU/shader dependencies use compatible major versions;
4. all custom Bevy-extended WGSL shaders are migrated to WESL; plain WGSL compute kernels remain plain WGSL unless the Bevy shader importer requires otherwise;
5. cargo check for the workspace and all targets and Clippy pass;
6. unit and integration tests pass for default and all supported feature combinations;
7. native Linux, Windows and macOS smoke builds pass;
8. wasm/web build remains supported or an explicit feature/target decision is recorded;
9. baseline screenshot and temporal regression fixtures show no unexplained visual differences;
10. exact-head CI is green; queued, skipped, cancelled or unrun checks are not passes.

## 8. When to revisit building a renderer

Reconsider a dedicated renderer only when a frozen, independently reviewed benchmark establishes all of:
- a Symtropy-specific workload that current Bevy cannot support or support efficiently;
- a meaningful and repeatable gap at equivalent image quality;
- a target platform set and fallback plan;
- total maintenance/build/debug cost that is lower than extending Bevy or adopting a specialized backend;
- an architecture that can coexist with Bevy applications and the Asset Foundry.

Until then, own the visual intelligence and specialized GPU capabilities, not a second general-purpose graphics engine.
