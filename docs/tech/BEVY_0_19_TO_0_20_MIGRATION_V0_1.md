# Bevy 0.19 to 0.20.1 Migration Plan v0.1

**Status:** migration candidate; this file does not claim a successful build.  
**Date:** 2026-12-16  
**Candidate branch:** feat/bevy-020-renderer-evaluation

## 1. Decision

The target is Bevy 0.20.1, not an unbounded stable dependency. The existing public workspace is pinned to Bevy 0.19 and Rust 1.96.0. Bevy 0.20.1 declares Rust 1.97.1 as its minimum. Lightyear 0.31 targets Bevy 0.20 and also requires Rust 1.97.1 or newer.

Use a currently maintained exact Rust toolchain pin for the migration, rather than pinning the repository to the old minimum version. The initial candidate uses Rust 1.100.1, subject to CI verification. CI and rust-toolchain.toml must agree.

## 2. Direct dependency alignment

All active workspace dependencies must resolve against the same Bevy minor release. Do not allow a 0.19 Bevy ECS/render type graph to coexist with 0.20 components in active packages.

| Dependency | Current baseline | 0.20 candidate |
|---|---:|---:|
| bevy and Bevy subcrates | 0.19 | 0.20.1 |
| naga direct dependency | 27 | 30.0.1 |
| wgpu-types used by Foundry | 23 | 30.0.1 |
| bevy_egui | 0.40 | 0.43.2 |
| bevy-inspector-egui | 0.37 | 0.38.0 |
| bevy-tokio-tasks | 0.19 | 0.20.0 |
| lightyear | 0.28 | 0.31 |
| bevy_app, bevy_ecs, bevy_log, bevy_reflect | 0.19 | 0.20.1 |
| bevy_pbr, bevy_mesh, bevy_camera, bevy_render | 0.19 | 0.20.1 |

The workspace's standalone and excluded demo manifests must be reviewed before they are brought back into the active member set. A non-member demo should not silently reintroduce Bevy 0.19 into the shipping workspace.

## 3. Rust toolchain and dependency graph

- Bevy 0.20.1 requires Rust 1.97.1 or newer.
- Lightyear 0.31 is the Bevy 0.20-compatible line.
- The candidate toolchain is pinned explicitly to Rust 1.100.1 so local development and CI use the same compiler and lint set.
- Keep rustfmt, Clippy and CI on the same pinned toolchain.
- Regenerate Cargo.lock from the pinned toolchain on CI or a local machine; do not hand-edit transitive package versions.
- Audit wgpu, naga and wgpu-types to avoid duplicate major renderer/shader type graphs.

wgpu is not Bevy itself. Independently pinned wgpu-based compute crates must be evaluated for type interoperability and GPU-backend duplication, rather than upgraded mechanically.

## 4. Bevy 0.19 to 0.20 source migration checklist

### Core ECS / application code
- Observer and lifecycle APIs changed; review every custom observer.
- Recheck system ordering, schedule labels and plugin initialization.
- Bevy 0.20 adds schedule randomization suitable for property tests; use it in selected schedule-order tests, not as a shipping runtime default.
- Do not weaken explicit system ordering to improve parallelism without preserving causal and data-access invariants.

### Scene and UI
- Migrate any Bevy Scene / BSN syntax that uses removed or changed template_value forms.
- Update pointer event names, including Pointer<Press> to PointerPress, where used.
- Confirm widgets, picking and pointer capture behavior across desktop and wasm.

### Shaders
- Bevy's former custom WGSL extension dialect is removed in 0.20 in favor of WESL.
- Convert custom Bevy shader files using #import, #ifdef, macro bindings or preprocessor directives to .wesl.
- Replace import and conditional syntax with WESL modules and @if directives.
- Replace Bevy macro binding constants with WESL constants:: forms.
- Update ShaderRef asset paths to the .wesl assets.
- Plain WGSL compute kernels with no Bevy preprocessor syntax can remain .wgsl; validate them against the new Naga/WESL importer.
- Add shader compilation smoke tests for every production shader and feature branch.

### Rendering and material behavior
- Screen-space transmission is now opt-in. Explicitly set and test it for materials that depend on the previous behavior.
- Run forward/prepass/deferred material variants under fixed lighting.
- Recheck custom ExtendedMaterial shaders, prepass output and material binding groups.
- Recheck camera render graph, post-processing, tonemapping, transparency, alpha discard and render-phase ordering.
- Recheck Solari as an optional lane; do not make it a baseline dependency for portable profiles.

### Mesh shaders
- Mesh-shader support is a specialized, low-level rendering path. Keep it behind an optional capability feature and preserve standard mesh/PBR fallbacks.
- Do not assume full StandardMaterial parity or web support.
- First use case requires a fixed visual test scene and matched GPU performance comparison.

## 5. Symtropy-specific risk register

| Area | Known source-level exposure | Qualification |
|---|---|---|
| symtropy-render-bridge | ExtendedMaterial, ShaderRef, shader storage buffers, 4D slice | compile all shader permutations and inspect renders |
| Root .wgsl files | holographic, nd_slicing, crt_consciousness use Bevy shader preprocessing/imports | migrate to WESL and compile each conditional branch |
| GPU physics | custom WGSL compute kernels and direct Bevy GPU types | check Naga/WGPU compatibility and runtime dispatch |
| symtropy-foundry | direct wgpu-types dependency | align type version and verify APIs |
| Terrain | direct bevy_mesh usage | test mesh creation, uploads and asset handles |
| symtropy-lightyear | Bevy ECS component graph plus Lightyear transport | test rollback/prediction/replication adapter after dependency bump |
| Egui tooling | Bevy integration versions coupled to engine | update and smoke-test inspector and dev console |
| Room Twin capture | existing fixed camera-rail fixture is not currently a Cargo package | make it a runnable workspace benchmark target |

A shader currently referenced by the renderer bridge as shaders/telemetry_deform.wgsl was not present among the inspected public shader files. Treat this as an existing missing-asset issue to resolve from its intended source, not an invitation to invent a replacement shader without its binding contract.

## 6. Exact compatibility matrix

Required checks:
- cargo fmt --all -- --check
- workspace invariant and license-header scripts
- cargo clippy --workspace --all-targets --all-features -- -D warnings
- cargo test --workspace --all-targets
- cargo check --workspace --all-targets
- target-specific check for wasm32-unknown-unknown where the project supports it
- Linux, Windows and macOS compile/smoke lanes
- shader compilation and material-variant tests
- ROOM-TWIN-01 image and temporal regression capture
- explicit screen-space-transmission on/off tests
- renderer and texture profiles under representative asset fixtures

No skipped, queued, cancelled, failed, or unrun check is a pass. A passing compile is not visual qualification.

## 7. Rollback

Keep the 0.19 baseline commit identifiable. If a blocker cannot be resolved without weakening correctness or dropping a required target, stop the migration at the candidate branch and retain 0.19 as the production pin until the blocker is addressed. Do not add both Bevy minor versions to one production type graph as a workaround.
