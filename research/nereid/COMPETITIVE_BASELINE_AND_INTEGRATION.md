# Competitive baseline and software integration strategy — 2026-12-17

## Why this update matters

NEREID should not rebuild capabilities that already exist in credible open engineering frameworks. It should reproduce their reference cases, use their outputs as independent checks where practical, then concentrate original effort on the integrated habitat/carrier system, multi-ballonet dynamics, marine human factors, prepared-site operations and evidence governance.

## ADaPT — open airship design and performance baseline

Repository: https://github.com/ConcordiaAircraftSystemsLab/ADaPT-An-Airship-Design-and-Performance-Tool

The repository README describes an open-source physics-based airship MDO tool built on OpenMDAO. Its stated scope includes hull geometry, aerodynamic reference area, tails, ballonet sizing, buoyancy, lifting gas, structural/subsystem mass, OEM/MTOM, propulsion, power/energy, mission analysis, payload-range, DOE, feasibility classification and multi-objective optimization. The repository's pyproject identifies version 1.0.0 and MIT license.

**NEREID decision:** treat ADaPT as a reference implementation for first-order airship sizing and mass-energy-propulsion-geometry closure. Do not claim to outperform it until NEREID reproduces comparable reference cases under the same mission and atmosphere. Build a versioned comparison adapter/export rather than porting ADaPT wholesale into Rust.

Suggested benchmark interface:
- Same mission inputs, atmosphere and reserves.
- Same geometry / gas state if prescribed.
- Compare envelope volume, displaced volume, net lift, ballonet volume, OEW/MTOM, propulsion power, energy and payload-range curves.
- Record equations, assumptions, source version, solver tolerance and discrepancy for every output.
- Keep clean-sheet sizing cases separate from prescribed reference-airship validation.

## STRATOS — geometry, aerostatics, added mass and manufacturing benchmark

Pedapudi et al., SoftwareX 36 (December 2026), Article 103036, DOI: 10.1016/j.softx.2026.103036.

Published abstract describes an open-source Python framework that links:
- Constructive-solid-geometry (CSG) hull and appendage generation using SALOME.
- Thermal and aerostatic analyses across altitude.
- BEM-derived 6x6 added-mass matrices for 6-DOF simulation.
- Envelope maximum-stress / burst-altitude estimates.
- Arc-length petalling from 3D geometry into 2D manufacturing patterns.

**NEREID decision:** create a method-to-method benchmark / interchange plan. Candidate outputs to compare are watertight volume, surface area, gas volume, 6x6 added-mass tensor, pressure/thermal envelope loads and fabrication pattern area. The source-code repository and exact software license still need confirmation before any code reuse. Do not assume STRATOS validates every output experimentally.

## Ballonet slosh and variable-mass 6-DOF literature

1. Ge, Wang & Wang, Aerospace Science and Technology (January 2026), DOI 10.1016/j.ast.2025.111192. The study couples a multi-ballonet spring-mass-dashpot model into linearized airship motion and reports that reducing compartment count can adversely affect a pendulum mode; its at-least-four-ballonet recommendation is for the studied conventional-airship geometry, not a universal law.
2. Ge et al., Chinese Journal of Aeronautics 39(4), 2026, DOI 10.1016/j.cja.2025.103858. A frequency-normalized equivalent model studies compartment layout, ballonet number and fill; the 5–6 compartment result is specific to the YEZ-2A-like case.
3. Cheng et al., Drones 10(9), 704 (2026), DOI 10.3390/drones10090704. Their variable-mass 6-DOF cargo-airship simulation retains spatial-mass-matrix derivative and exchange-momentum wrench and coordinates active seawater ballast. It is simulation work and explicitly leaves sloshing, structural response and fatigue outside the model.

**NEREID decision:** our new coupled6dof module is an initial linearized generalized-acceleration kernel, not a complete flight-dynamics simulator. Next, implement time integration, variable mass / CG / inertia updates, aerodynamic and buoyancy loads, added-mass frequency dependence where relevant, and multiple compartment modes; then correlate to higher-fidelity models and test data.

## Thermal coupling

Wang & Ai, Aerospace 13(9), 794 (published 31 August 2026), DOI 10.3390/aerospace13090794, report an aerodynamic-thermal MDO for a stratospheric station-keeping airship. Their co-designed geometry/solar-array configuration showed approximately 10% total system mass reduction relative to their baseline optimum; this is not transferable to NEREID or a lower-altitude mobile airship.

**NEREID decision:** model solar absorption, envelope emissivity/absorptivity, internal gas temperature, day/night transients, pressure-control response and propulsion/energy thermal losses. Treat thermal state as a mission/environmental variable, not an arbitrary margin.

## A defensible superiority claim

NEREID may be considered better than a baseline only if it:
- Reproduces baseline reference cases within declared error tolerances.
- Improves a relevant system metric at matched mission conditions.
- Maintains all hard safety and regulatory constraints.
- Reports Pareto trade-offs and uncertainty rather than hiding them in a weighted score.
- Has independent validation evidence appropriate to the claim.

The intended differentiator is not a universal better airship solver. It is a coordinated, auditable, multi-platform residential mobility system whose unique interfaces and human-centred operations are modeled and verified.


## Coupled 6-DOF kernel implementation status

A first instantaneous linearized acceleration kernel has now been added under `screening/src/coupled6dof.rs`. For each compartment mode, B = [axis; station × axis]; the augmented mass matrix solves body translational/rotational accelerations and modal accelerations simultaneously. It uses a diagonally equilibrated Cholesky solver. It is not yet a time-domain nonlinear flight model and does not include variable-mass derivatives, Coriolis/gyroscopic terms or aero/hydro coefficient models.
