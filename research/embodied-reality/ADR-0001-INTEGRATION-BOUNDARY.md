# ADR-0001: Engine-independent spatial observation boundary

**Status:** Proposed in issue #8160; implementation proposal on feature branch.

## Decision

Represent spatial observations in a strict engine-independent envelope. Keep persistent world identity and evidence semantics outside Bevy ECS. Bevy, OpenXR, WebXR, robotics and simulation systems are presentation/acquisition adapters that translate to and from this envelope.

## Context

Symtropy already has geometric transformations in symtropy-math, deterministic physics/replay and a permissive Bevy 0.19 adapter. A new renderer, physics engine or Bevy upgrade is not necessary to define the observation semantics.

## Consequences

- Observation records must declare provenance, frame, epoch, coordinate convention, metric scale, transform direction, time domain and covariance convention.
- Unknown or non-metric data remains evidence-only.
- A validated observation candidate is not source authentication, physical truth or action authority.
- Persistent object IDs must not be Bevy Entity IDs.
- Render prediction and late-latching cannot mutate authoritative simulation state.
- Basis conversion and covariance transport must be explicit and independently tested.

## Rejected alternatives

- Making Bevy Transform the canonical world representation: couples persistence and identity to a renderer/ECS.
- Adding OpenXR immediately: runtime/device and extension support are not yet selected.
- Treating any parseable pose as physical measurement: loses provenance and uncertainty semantics.
- Adding a new physics engine: duplicates existing Symtropy infrastructure.
