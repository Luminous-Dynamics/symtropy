# Motion Impedance and Support-Load Research Note

## Why this matters

The inertia-only model describes the torque needed to accelerate moving mass. A user experiences the combined effects of inertia, bearing friction, seal drag, latch force, damping, spring assistance and environmental pressure. Structural support sees a different problem: gravity, eccentricity, bearing spacing, frame stiffness and anchorage.

We therefore separate two questions:

1. **Motion demand:** what torque must the user or actuator apply to produce a declared motion?
2. **Support demand:** what reactions must the pivot, floor, head support, frame and anchors carry?

Neither can be inferred from a manufacturer's hinge mass class alone.

## First-order moving-door equation

With positive rotation defined by the test coordinate:

`tau_user = J*alpha + c*omega + tau_resist*sign(omega) - tau_pressure - tau_assist`

where:
- `J` is polar mass moment about the actual pivot axis;
- `alpha` is angular acceleration;
- `c` is a lumped viscous damping coefficient;
- `omega` is angular velocity;
- `tau_resist` combines declared Coulomb, seal and latch resistance magnitudes;
- `tau_pressure` and `tau_assist` are signed external torques applied to the door.

At breakaway from rest, motion direction must be specified; use the separate breakaway equation. A single Coulomb term does not reproduce stiction, dwell, hysteresis or angle-dependent friction. These terms are placeholders to be identified through physical traces.

## First-order eccentric-gravity support couple

For a vertical pivot axis with horizontal centre-of-gravity eccentricity `e` and vertical separation `H` between idealized upper/lower lateral reactions:

`M_gravity = m*g*e`

`R_couple = M_gravity/H`

This is a simplified force-couple estimate only. It does not compute vertical bearing reactions, bearing contact stress, local fastener loads, substrate capacity, stiffness, impact, dynamic amplification or design factors. Do not use it to size anchors, pivots or structure.

## Reference example (synthetic)

Assume an 80 kg uniform door leaf, 1.0 m wide, 2.3 m high and 70 mm thick. The vertical pivot axis lies 100 mm from the leaf edge and at mid-thickness. Assume the centre of gravity is at the geometric centre and top/bottom lateral reaction spacing is 2.1 m.

- First-order leaf inertia: 19.4993 kg·m².
- At 50 Pa uniform pressure over 1.0 × 2.3 m, idealized yaw torque: 46 N·m.
- Equivalent tangential force at 0.9 m handle radius: 51.11 N.
- Idealized eccentric-gravity bearing reaction couple: 149.43 N.

All figures are mathematical outputs of explicit assumptions; no specimen, wind environment, support or bearing was tested.

## Physical identification experiment

1. Measure actual leaf and payload mass; locate centre of gravity using a declared method.
2. Measure pivot coordinates, handle radius and bearing separation.
3. Measure force at a calibrated handle load cell or torque directly at the pivot.
4. Record angle, time, temperature, humidity and pressure difference synchronously.
5. Test breakaway after declared dwell periods, slow motion at multiple speeds, acceleration/deceleration, reversal and repeated cycles.
6. Repeat with seals and latch separately engaged/disengaged where safe and allowed.
7. Fit parameters only on a training subset; reserve independent traces for validation.
8. Report residuals, parameter confidence intervals, repeatability and model applicability.
9. Separately instrument frame/support deflection and bearing reactions; do not infer structural adequacy from motion fit.

## Proposed new benchmark dimensions

- Breakaway torque versus dwell time and temperature.
- Running torque versus angle and speed.
- Hysteresis-loop area per cycle.
- Torque ripple and motion smoothness.
- Closing energy and peak stop torque.
- Pressure-sensitivity coefficient.
- Drift in torque profile after cycles and environmental conditioning.
- Alignment/reveal change and support deflection.
- Post-service restoration of baseline response.

These are proposed measurements, not accepted standards or achieved product results. Select formal test methods with an accredited laboratory and qualified mechanical/structural engineer.
