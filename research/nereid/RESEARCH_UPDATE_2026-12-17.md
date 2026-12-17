# NEREID research update — 2026-12-17

## Current architecture
- HAVEN: independently seaworthy ocean-going residence.
- AETHER: prepared-site hybrid airship / airborne residence and modular mission carrier.
- SWIFT-U: uncrewed carrier-compatible VTOL demonstrator.
- SWIFT-4: later crewed local aircraft after an independent aircraft programme.
- SKYPORT: prepared-site, mooring, service and transfer infrastructure.

AETHER is not assumed to be a blue-water vessel. Crew-carrying airborne VTOL release/recovery is not a first-generation capability.

## Important static-support correction
Let dry vehicle mass exclude lifting gas:
- `net_support = (rho_ambient - rho_cell) * V_helium`
- `residual_dry_heaviness = dry_mass - net_support`
- `gas_mass = rho_cell * V_helium`
- `gross_mass = dry_mass + gas_mass`

Using gross mass minus net support as residual heaviness double-counts lifting-gas mass. This correction is in the Rust screening crate and workbook sheet `Static_Support_v15`.

## New robust-envelope screen
The `screening/src/robust.rs` module enumerates 128 corners across dry mass, ambient pressure, ambient temperature, humidity, cell overpressure, cell temperature and helium mole fraction. It sizes one fixed helium volume to the largest required corner, then evaluates support/free-lift/ground-reaction tendencies across all corners. The `robust_sweep` example demonstrates it.

This is deterministic interval/corner screening, not probabilistic reliability analysis. Real weather variables are correlated; this model does not include correlated meteorological datasets, dynamic thermal transients, structural deformation, gas slosh or nonlinear control effects.

## Recent research leads and NEREID translation
1. Tian, *Aerospace Science and Technology*, Jan 2026, DOI 10.1016/j.ast.2025.110965: genetic-algorithm airship shape MDO with seventh-order Bezier parameterization and CAD/CFD/structural workflow. Adopt a parametric loft and Pareto front across volume, drag and stress. Stratospheric geometry is not directly transferable.
2. Hu et al., *Drones*, 26 Mar 2026, DOI 10.3390/drones10040241: CFD-derived aerodynamic database coupled to 6-DOF dynamics and gain-scheduled LQR simulation. Adopt the model/validation architecture; physical wind-tunnel and HIL evidence remain necessary.
3. Ge et al., *Aerospace Science and Technology*, Jan 2026, DOI 10.1016/j.ast.2025.111192: ballonet sloshing affects airship modes and stability. Add ballonet fill/slosh states to a later dynamics model; do not transfer a universal ballonet-count rule.
4. VELUM, *Aerospace Science and Technology*, Jul 2026, DOI 10.1016/j.ast.2026.111785: experimental LDPE/fluoro-siloxane barrier film and small-airship demonstration. Use for coupon qualification only; no large-airship envelope qualification is implied.
5. Javanmard et al., *Ocean Engineering*, 30 Jul 2025, DOI 10.1016/j.oceaneng.2025.121520: scaled catamaran ride control reported up to 70% bow MSDV reduction in specified small-wave cases. Adopt multi-location accelerometry and task-dependent comfort; do not claim transfer to SWATH without basin tests.
6. Wei et al., *Advances in Space Research*, 15 Aug 2026, DOI 10.1016/j.asr.2026.05.085: passive radiative-cooling film study reported 6°C internal gas cooling under a specified solar test. Investigate envelope thermal management with maritime weathering and condensation tests.

## Benchmark rules
Never compare isolated maximums without a common mission condition. Report gross mass, OEW, useful payload, gas inventory, range/endurance/reserves, energy, site footprint, ground/mooring loads, acoustic performance, motion exposure, maintenance and certification status at a defined configuration.

Safety criteria are non-compensatory. A superior efficiency figure cannot offset a failed restraint, stability or protection requirement.

## Evidence and status
- The package is preliminary screening code, not flight software, CFD, FEA, stability analysis or certification substantiation.
- Unit tests and examples are configured in GitHub Actions.
- Local cargo/rustc are unavailable in this authoring environment; CI results must be checked at the exact PR head.
- No physical CAD, CFD, FEA, HIL, wave-basin, flight or material qualification test is claimed.


## Ballonet-aware static accounting added
The core library now includes `static_support_state_with_ballonets`, explicitly accounting for ballonet air volume, mass and external displacement. When ballonet-air density equals ambient density, its mass cancels its share of displaced-air mass in this simplified static model. Three additional tests cover cancellation, denser-air support penalty and invalid inputs. Total authored tests across core and robust modules: 23. Dynamic slosh is not yet implemented; see `BALLONET_MDO_AND_MATERIALS_RESEARCH.md`.

## Equivalent ballonet slosh mode added

A new `screening/src/slosh.rs` module implements a single-mode linear mass-spring-damper oscillator driven by constant base acceleration, using RK4 with a step limit based on both the undamped natural period and viscous damping time constant. It is a calibrated-parameter software building block, not CFD/VOF, not a multi-compartment model, and not coupled to airship 6-DOF dynamics. Seven authored unit tests cover zero state, damped energy decay, excitation direction, deterministic repeatability, one-period numerical return, high-damping integration and fail-closed inputs. Total authored tests across core, robust and slosh modules: 32.
