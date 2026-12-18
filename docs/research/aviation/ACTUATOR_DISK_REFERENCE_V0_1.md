# Ideal hover actuator-disk reference v0.1

**Related:** AeroWeft #8242 (site flowfield qualification), #8247 (multi-rotor load interaction), NASA actuator-line/VPM literature.  
**Implementation:** tools/aeroweift-flowfield-reference/actuator_disk_reference.py  
**Status:** analytic synthetic reference; not a measured aircraft case.

## Purpose

Provide a small, independent momentum-theory oracle for gross thrust, mass-flow, induced-velocity and ideal-power conservation. It is a dimensional sanity/reference check for reduced-order models and load normalisation, not an outwash predictor.

## Equations

For ideal isolated hover in still air, with thrust T, density rho, disk area A = pi R^2, induced velocity at the disk v_i, far-wake velocity V_w, and mass flow m_dot:

- T = 2 rho A v_i^2
- v_i = sqrt(T / (2 rho A))
- V_w = 2 v_i
- A_w = A / 2
- m_dot = rho A v_i
- T = m_dot V_w
- P_i = T v_i = 0.5 m_dot V_w^2

The final two equalities are independent momentum and kinetic-energy consistency checks for the ideal one-dimensional reference.

## Frozen synthetic case

Input: T = 500 N, rho = 1.225 kg/m^3, R = 1.0 m.

The oracle returns disk area 3.14159 m^2, disk loading 159.155 N/m^2, disk induced velocity 8.05985 m/s, ideal far-wake velocity 16.11970 m/s, mass flow 31.01794 kg/s, and ideal induced power 4029.93 W. Momentum and far-wake power balance close to floating-point precision.

These values are a synthetic analytic test point and do not describe a real vehicle.

## Why it matters

The NASA actuator-line outwash study compares lower- and higher-fidelity methods against OGE, IGE and tandem-rotor experimental cases. It reports substantially reduced computational cost for the actuator-line method relative to blade-resolved CFD while retaining useful time-averaged outwash agreement in its declared cases. That does not make actuator-disk theory a substitute for actuator-line or blade-resolved analysis: this oracle checks only integral one-dimensional momentum/power consistency.

AeroWeft should use the analytic reference as an early gate, then compare actual measured rotor loads and flowfields using the appropriate reference corpora. In particular, NASA MTB2 is a rotor load/performance dataset (#8247), while outwash velocity datasets remain separate.

## Explicit exclusions

The reference excludes the ground plane, ground effect, obstacle/building interaction, site recirculation, nonuniform inflow, rotor/rotor coupling, rotor phase, swirl, blade profile drag, compressibility, turbulence, transient start-up and blade-resolved wake structure. A solver matching this reference has not demonstrated physical validation or vertiport suitability.
