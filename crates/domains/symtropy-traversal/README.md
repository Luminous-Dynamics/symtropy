# symtropy-traversal

Project Vector's headless traversal-domain foundation.

This crate currently owns two things:

- A validated, content-addressed TraversalProfile that binds controller
  version, rational simulation rate, input policy, movement parameters, collider dimensions, world gravity, slope limits and
  an explicit step-up policy.
- TraversalInputCursor, which verifies an InputTimeline and reduces its
  ordered transitions into immutable per-tick input frames.

## Frozen first policy

ApplyAllEventsAtTickBoundary consumes every event assigned to one rational
simulation tick in canonical (tick, phase, sequence) order, then presents one
resulting frame to the controller. Button press and release edges remain
separately visible even when both occur in the same tick. The policy does not
create additional physics substeps.

This is a deliberate first contract, not a claim that tick-boundary batching
is the only or best control feel. A future policy must receive a new enum
variant and profile identity; existing runs must never silently change
semantics.

## First controller slice

The Y-up humanoid controller is acceleration-limited and fixed-tick. It supports
ground acceleration and braking, air steering, momentum preservation in neutral
air, jump buffering, coyote time, and slope-qualified support normals. The supporting body's
linear velocity is used for relative horizontal ground control; its vertical
component is included in jump takeoff. Horizontal platform carry remains the
physics contact solver's responsibility and is not yet explicitly corrected
or qualified. The controller emits a single-use command bound to the exact traversal-profile
digest. Input frames can only be created by the verified timeline cursor, and
the adapter rejects commands whose profile digest does not match the live
physics profile before applying a mass-scaled force or centre-of-mass jump
impulse.

The physics adapter binds the profile to the live world: gravity must match
exactly, and the player collider must be the declared Y-aligned capsule with
matching dimensions and orientation. V1 also requires a zero collision margin:
the current physics adapter does not implement per-shape margins. The first
controller rejects automatic step-up until grounded-only shape casts exist.
It does not claim general character shape casting, rotational locking,
angular support-point velocity, continuous moving-platform carry correction,
or cross-platform deterministic simulation.

## Run manifest

`RunManifest` binds the declared build revision and binary digest, course epoch
and digest, ruleset, traversal-profile digest, initial bitwise-world-snapshot
digest, input-timeline digest, ordered checkpoint snapshot receipts, completion
tick/status, competitive category and verifier identity. Its canonical SHA-256
digest identifies the declaration.

The exported `world_snapshot_sha256` helper hashes the existing bitwise
`WorldSnapshot<3>` using a versioned wire form, canonical body/event ordering,
and the captured float bit patterns. It does not hash collider geometry or
world settings; those are bound separately by course/profile/build identity.

`RunManifest::verify_input_bindings` recomputes and checks the exact profile,
input-timeline, and initial-snapshot hashes against caller-supplied source
objects. `verify_checkpoint_snapshots` requires an exact checkpoint ID set and
recomputes each recorded checkpoint snapshot digest. This validates declared
content binding; it is not a signature, trusted timestamp, proof of device or
human provenance, or proof that the physics replay succeeded.

The manifest deliberately does **not** assert that the binary actually ran,
that a human authored the inputs, or that replay reproduction succeeded. Those
require independent runtime capture, provenance/signature and verifier receipts.
The physics engine's existing `ReplayTape` and `WorldSnapshot` remain the
replay/snapshot primitives; this manifest adds no competing replay engine.

## Evidence ceiling

- Timeline verification validates schema, ordering, transitions and digestable
  content. It does not prove physical-device authenticity or human authorship.
- Profile digest identifies declared parameters. It does not prove that a
  binary used them.
- An input frame is intent, not movement outcome. Physics contacts, movement
  validity, replay reproduction and ranked-run qualification remain separate
  evidence.

## Next integration

The next slice should consume these frames in a fixed-step controller and apply
movement through symtropy-physics. Bevy input collection and presentation
must remain adapters; render-frame delta and camera transforms are not
authoritative.
