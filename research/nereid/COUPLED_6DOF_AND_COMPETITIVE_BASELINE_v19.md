# NEREID coupled 6-DOF and competitive-baseline update — 2026-12-17

## Coupled ballonet / rigid-body acceleration kernel added

The Rust package now has `screening/src/coupled6dof.rs`.

For each equivalent compartment mode, define the generalized coupling vector:

`B_j = [ e_j ; r_j × e_j ]`

where `e_j` is the unit modal displacement axis and `r_j` is the compartment station relative to the selected body reference point.

For a body generalized velocity `nu = [v; omega]`, `B_j^T nu` is the compartment-station velocity projected onto the modal axis.

The instantaneous augmented equations are:

`[ M_body      m_j B_j ] [ nu_dot ] = [ wrench_body ]`
`[ m_j B_j^T   m_j     ] [ qddot  ]   [ -c_j qdot - k_j q ]`

The body matrix must already include the entire rigid/locked vehicle mass and inertia, including ballonet air at its nominal compartment stations. The effective modal mass is not added as a second rigid-body mass; it enters the off-diagonal coupling and modal diagonal terms. The external wrench is supplied by the caller and may include gravity, buoyancy, propulsion, aerodynamic/hydrodynamic loads and trim contributions.

The kernel solves the instantaneous linearized acceleration system using a diagonally equilibrated Cholesky solve. It returns six body generalized accelerations and one modal acceleration per input mode, with a bounded maximum of 12 modes.

### Scope boundary
This is not a complete time-domain 6-DOF simulation. It does not integrate position, attitude, velocity or modal states. It assumes independent/diagonal modal coordinates (normally one dominant mode per compartment); multiple interacting modes in one compartment or cross-compartment coupling requires full modal mass/damping/stiffness matrices and is not represented yet. It omits nonlinear Coriolis/gyroscopic terms, aerodynamic/hydrodynamic derivatives, variable-mass matrix derivatives, gas-flow/pressure-control dynamics, structural flexibility and nonlinear free-surface flow. It is a coupling kernel to be embedded within a future validated time-domain model, not flight-control software.

### Test inventory
Eight coupled-kernel tests cover:
1. Diagonal 6-DOF direct wrench solution.
2. Translational modal/body reaction with analytical golden values.
3. Compartment lever-arm coupling into yaw acceleration.
4. Symmetric off-diagonal added-mass cross terms.
5. Simultaneous multi-compartment solution.
6. Rejection of nonsymmetric and indefinite mass matrices.
7. Rejection of invalid modal parameters and non-unit axes.
8. Rejection of excessive mode count and non-finite wrench.

Combined authored Rust test inventory: 20 core + 5 robust-envelope + 7 single-mode slosh + 8 coupled 6-DOF = 40. This is test inventory only; no Rust test result is claimed until exact-head CI completes.

## Competitive landscape: do not rebuild what already exists

### ADaPT
The public Concordia Aircraft Systems Lab ADaPT repository is an MIT-licensed v1.0.0 OpenMDAO tool. Its stated capabilities cover geometry, buoyancy, ballonet sizing, mass/OEM/MTOM, propulsion, power/energy, mission analysis, payload-range, DOE and multi-objective optimization.

NEREID should reproduce ADaPT reference cases for clean-sheet airship sizing and mission feasibility. The preferred approach is an exchange/benchmark adapter, not duplicating the entire framework.

Repository: https://github.com/ConcordiaAircraftSystemsLab/ADaPT-An-Airship-Design-and-Performance-Tool

### STRATOS
Pedapudi et al., SoftwareX 36 (December 2026), Article 103036, DOI 10.1016/j.softx.2026.103036, describe an open-source Python LTA framework linking SALOME CSG geometry, thermal/aerostatic analysis, BEM-derived 6x6 added mass, envelope stress/burst estimates and 2D manufacturing petalling.

NEREID should compare geometry/volume, added-mass tensor, thermal/aerostatic outputs and manufacturing geometry. The exact public source repository and license were not confirmed in this pass, so code reuse is not assumed.

### New variable-mass 6-DOF ballast paper
Cheng et al., Drones 10(9), 704 (2026), DOI 10.3390/drones10090704, describe a simulation framework with variable-property 6-DOF airship dynamics, active seawater ballast, spatial mass-matrix derivative, exchange-momentum wrench and constrained flow allocation. The work explicitly requires later hydraulic/HIL/flight validation and leaves sloshing/structural/fatigue outside scope.

NEREID translation: validate variable-mass/ballast mass-property terms against this class of model, then add internal ballonet modal coupling as a distinct physical subsystem.

### Thermal MDO
Wang & Ai, Aerospace 13(9), 794 (2026), DOI 10.3390/aerospace13090794, report a temperature-rise-aware aerodynamic/thermal MDO for a stratospheric station-keeping airship and approximately 10% lower total system mass for their optimized configuration relative to their own baseline optimum. This is not transferable as a NEREID improvement claim.

NEREID translation: couple cell/envelope temperature, solar absorptivity/emissivity, gas pressure, structural constraints, propulsion and energy. Treat the current thermal sheet as ideal-gas sensitivity only.

## v1.9 workbook additions
- `Executive_v19`: revised priorities and system status.
- `Coupled_6DOF_v19`: reduced analytical x/yaw coupled-modal example, with formulas and independent Python golden-value check.
- `Thermal_Sensitivity_v19`: formula-driven cell-temperature sensitivity under fixed ambient conditions and pressure/purity assumptions.
- `Competitor_Baseline_v19`: ADaPT, STRATOS and 2026 research comparison.
- `MDO_Verification_v19`: architecture variables, Pareto objectives, hard constraints, low/high fidelity validation sequence.

## Current implementation vs remaining work
Implemented in research source:
- Moist-air / helium density screen.
- Corrected static and ballonet-aware support accounting.
- 3D point-mass CG and inertia screen.
- 128-corner environmental/mass interval screen.
- Single-mode RK4 slosh oscillator.
- Instantaneous linearized 6-DOF/multi-ballonet acceleration kernel.
- Examples and CI workflow.

Still required:
- Full time-domain 6-DOF state integration.
- Complete spatial mass-property and variable-mass derivative terms.
- Added-mass derivation/validation and hydrodynamic/aerodynamic coefficient databases.
- Multi-mode, fill-state-dependent ballonet model calibrated to compartment geometry.
- Thermal transients and envelope pressure/structural coupling.
- Geometry/loft, BEM/CFD/FEA and fabrication patterns.
- ADaPT/STRATOS reference-case adapters and discrepancy reports.
- HIL, model-scale, physical and certification evidence.
