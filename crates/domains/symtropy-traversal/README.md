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
