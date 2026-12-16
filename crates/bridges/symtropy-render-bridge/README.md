# symtropy-render-bridge

Project `symtropy-physics` N-dimensional physics worlds into Bevy 3D rendering.

## What it does

- **2D projection** — flatten `PhysicsWorld<2>` to Bevy sprites.
- **3D projection** — `PhysicsWorld<3>` to Bevy 3D meshes.
- **4D cross-section slicing** — `PhysicsWorld<4>` projected to 3D via a configurable hyperplane, Miegakure-style. First-class support for ND collider visualisation.

## Licensing

**Apache-2.0 OR MIT.** Zero AGPL dependencies — safe to use in proprietary projects. See the [repository LICENSING.md](https://github.com/luminous-dynamics/symtropy/blob/main/LICENSING.md) for the full dual-track breakdown.

## Quick start

```rust
use bevy::prelude::*;
use symtropy_physics::PhysicsWorld;
use symtropy_render_bridge::{Projector3D, sync_physics_3d};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(Projector3D::default())
        .add_systems(FixedUpdate, sync_physics_3d::<3>)
        .run();
}
```

For 4D cross-sections:

```rust
use symtropy_render_bridge::Projector4D;

let projector = Projector4D::with_slice_hyperplane(
    /* normal */ Vec4::new(0.0, 0.0, 0.0, 1.0),
    /* offset */ 0.0,
);
```

## Status

Early — the core projection API and custom 4D material extension exist. The Bevy 0.20 WESL shader port is present in the migration candidate, but shader compilation and GPU visual qualification have not yet passed. The historical telemetry deformation shader is absent from the repository history. A new `telemetry_tint.wesl` fragment implementation now provides bounded categorical trust-state tinting while preserving Bevy's standard vertex path; vertex deformation remains explicitly unimplemented. Syntax parsing is covered by CI, but GPU pipeline and visual qualification are still pending.

## Dependencies

- `symtropy-math` — N-dimensional geometry primitives.
- `symtropy-physics` — `PhysicsWorld<D>` source data.
- `bevy` 0.20.1 — migration candidate renderer.
- `nalgebra` 0.34 — vector math.

## References

- [The Symtropy Book](https://github.com/luminous-dynamics/symtropy/tree/main/book) — overview and tutorials.
- [ten Bosch, M. (2020). *N-Dimensional Rigid Body Dynamics*, SIGGRAPH](https://marctenbosch.com/) — theoretical foundation for 4D rotation.


### Live 3D drone material wiring

The launcher records the entity-to-node index map during telemetry hydration, uploads the node buffer, and assigns the telemetry tint material to 3D Null Drones. The tint material is updated from that same frame's node index and buffer handle; missing telemetry invalidates the index rather than reusing stale state. 2D drone sprites remain on their existing path. Material pipeline and GPU output still require a renderer-capable validation run.
