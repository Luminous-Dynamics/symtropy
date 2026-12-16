# Input Timeline v1

Status: implemented in `symtropy-game-state::input_timeline` on the
Project Vector research branch.

## Purpose

A deterministic game needs to preserve the input transitions that the player
actually generated, not merely the final button state sampled at the end of a
frame. A press and release that both occur between two simulation ticks must
not disappear.

The input timeline provides a portable, integer-only representation for
button transitions and signed fixed-point axis changes. It is deliberately
independent of Bevy, rendering, device APIs, and the physics backend.

## Time model

Capture timestamps are monotonic nanoseconds relative to a run-local origin.
The simulation rate is a reduced rational number of ticks per second:

- 120 Hz is represented as 120/1.
- 60000/1001 Hz is represented as 60000/1001.

For elapsed timestamp (t_{ns}), rate numerator (n), and denominator (d):

```
period = 1_000_000_000 * d
scaled = t_ns * n
tick = scaled / period
phase_numerator = scaled % period
```

The phase is exact relative to the nanosecond capture clock. No floating-point
calculation or rounded fixed nanosecond timestep is involved, so fractional
tick periods do not accumulate rounding drift.

The original `SimulationClock` remains backward-compatible and stores an
integer nanosecond step, so its `from_hz` constructor only accepts frequencies
whose period divides one second exactly. For competitive rates such as 120 Hz,
the additive `RationalSimulationClock` stores an integer tick plus a rational
rate and reports elapsed time as an exact reduced rational number of
nanoseconds. It is intended to share the same `RationalTickRate` with the
input timeline; do not maintain independent clock rates for input and physics.

Rates above one billion ticks per second are rejected because a nanosecond
source timestamp cannot distinguish every tick. This is an explicit capture
resolution limit, not a limitation on the physics engine's internal solver.

## Event model

Each input change carries:

- authoritative tick index;
- exact phase numerator within that tick;
- a globally unique capture sequence number;
- a typed change: button down/up or signed i16 axis sample.

Events are canonicalized by (tick, phase numerator, capture sequence). The
initial input state is explicit, including buttons already held and initial
axis values. Validation rejects duplicate button-downs, releases without a
prior down, duplicate capture sequence IDs, malformed initial state, and
non-canonical ordering.

Empty ticks need no synthetic events. State is reconstructed by carrying the
initial state forward and applying ordered transitions.

## What this establishes

A valid timeline establishes that:

1. Every recorded input change is assigned to a declared rational simulation
   timebase.
2. Event order is canonical and deterministic.
3. Sub-tick button edges are preserved.
4. The serialized timeline has a reproducible SHA-256 content digest.

## What this does not establish

The digest does not authenticate a physical input device, prove human
authorship, prove that a run was executed, or establish that the simulation
replays successfully.

A ranked run manifest still needs to bind at least:

- game build and simulation implementation;
- course and ruleset identity;
- traversal profile and input mapping profile;
- initial world/controller state;
- timeline digest and run end tick;
- checkpoint and final-state digests;
- verifier implementation/version and verifier result.

Human, tool-assisted, practice, and unrestricted categories remain separate.
A replay verifier must not infer human authorship from reproducible inputs.

## Integration boundary

The intended Project Vector flow is:

```
device events
  -> run-local monotonic timestamp
  -> RationalTickRate::locate
  -> InputTimeline
  -> controller input resolver
  -> fixed-step Symtropy simulation
  -> replay/checkpoint evidence
```

This module records the timeline; it does not decide how a controller consumes
an input that arrives at a non-zero phase within a tick. That consumption
policy must be versioned in the traversal profile. For example, a profile may
apply button edges at the assigned tick boundary while using phase only for
ordering and diagnostics, or may define a deterministic sub-tick input
integration policy. Those are different competitive rules and must not be
silently interchanged.

## Validation coverage

The unit tests cover:

- exact 120 Hz boundary mapping;
- exact 60000/1001 long-horizon mapping;
- press/release/press within one tick;
- same-timestamp tie-breaking;
- order-independent canonicalization of queue arrival order;
- duplicate sequence rejection;
- duplicate press and unmatched release rejection;
- initial held buttons and axis state;
- signed i16 axis extremes;
- invalid and over-resolution rates;
- canonical rate reduction;
- digest rejection for non-canonical timelines;
- digest sensitivity to changed input values.

## Next integration work

1. Bind the timeline digest into a run manifest with build, course, ruleset,
   traversal profile, initial state, finish tick and checkpoint chain.
2. Add a Bevy capture adapter that converts device events to run-relative
   monotonic timestamps and globally unique sequence IDs.
3. Define and test the controller's sub-tick consumption semantics.
4. Add a headless verifier that reconstructs controller state and checks
   per-checkpoint and final-state digests against the declared simulation
   determinism tier.
5. Add hardware/platform replay fixtures; do not promote cross-platform
   determinism unless those fixtures pass on the claimed matrix.
