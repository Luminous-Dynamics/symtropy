# Ballonet, envelope, MDO and comfort research — 2026-12-17

## 1. Ballonet static accounting now represented in code

For the simplified case where the outer envelope is filled by helium plus ballonet air:

`V_env = V_He + V_b`

`m_displaced = rho_amb * V_env`

`m_He = rho_He * V_He`

`m_b = rho_b * V_b`

`m_net_support = m_displaced - m_He - m_b`

`m_gross = m_dry + m_He + m_b`

If `rho_b == rho_amb`, the ballonet contribution to net static support cancels, but it still adds gross mass and occupies volume. If ballonet air is denser (e.g. pressure/temperature differs), the difference reduces support.

The Rust function `static_support_state_with_ballonets` now calculates these terms and the helium-only function is a zero-ballonet special case. Three tests cover ambient-density cancellation, denser ballonet air, and invalid input. There are 23 authored tests across the core and robust modules.

Limitations: the simplified model assumes `V_env = V_He + V_b`. It does not model structural displacement, multiple gas cells, spatial pressure gradients, pressure-control dynamics, compressor flow, temperature transients, gas mixing, slosh, or ballonet position/inertia. Ballonet air should also be added to the component mass-property ledger at its actual 3D centroid; this static helper does not do that automatically.

## 2. Ballonet dynamic research translation

Ge et al. (Aerospace Science and Technology, Jan 2026, DOI 10.1016/j.ast.2025.111192) coupled a multi-ballonet sloshing model with airship motion and reported arrangement-dependent stability/mode effects. Their recommendation about compartment count is configuration-specific; it must not be copied as a universal rule.

A separate 2026 paper in Chinese Journal of Aeronautics (DOI 10.1016/j.cja.2025.103858) describes a compartmented ballonet equivalent model using spring-mass-damper representations and reports a five-to-six ballonet optimum for the YEZ-2A-like geometry studied.

NEREID translation:
- Compare 2, 3, 4, 5, 6 and 8 compartment candidates, with the arrangement as a design variable.
- Model each compartment's air mass, filling fraction, location, effective free surface/interface state, slosh modal coordinate and velocity.
- Couple ballonet forces and moments to the airship 6-DOF equations.
- Include compressor/valve flow, pressure regulation, asymmetric fill, leakage and one-compartment failure.
- Compare longitudinally symmetric vs asymmetric arrangements and distributed vs clustered ballast.
- Calibrate equivalent spring/damper parameters against a higher-fidelity CFD/VOF or experiment; don't select compartment count from literature alone.

## 3. Envelope materials: coupon qualification before scale extrapolation

Kheirani, Tabiai and St-Onge's VELUM work (Aerospace Science and Technology, July 2026, DOI 10.1016/j.ast.2026.111785) reports an LDPE / fluoro-siloxane barrier-film and a small indoor airship demonstrator. This is a material research lead, not qualification for a large outdoor passenger airship.

NEREID coupon matrix:
- Helium permeability vs temperature, pressure differential and humidity.
- Tensile and tear strength in warp/weft/bias.
- Seam and bonded-joint strength.
- Flex-fatigue / repeated fold endurance.
- UV and ozone aging.
- Salt-fog and marine contamination exposure.
- Abrasion, puncture and repair-cycle performance.
- Coating adhesion after thermal/humidity cycling.
- Fire/smoke and electrical compatibility where required by the system safety analysis.
- Leak-rate measurement after combined environmental aging.

Acceptance should be based on statistically supported lower-bound strength and upper-bound permeability after conditioning, with batch traceability and repair data. No material should be selected from headline permeability alone.

## 4. Airship geometry and flight-dynamics MDO

Tian (Aerospace Science and Technology, Jan 2026, DOI 10.1016/j.ast.2025.110965) uses a seventh-order Bezier geometry, GA-driven multi-objective optimization and CAD/CFD/structural validation for a stratospheric airship. The paper reports improvements for its own baseline and constraints; those percentages are not transferable performance promises for AETHER.

Hu et al. (Drones, 26 Mar 2026, DOI 10.3390/drones10040241) combine CFD-derived aerodynamic data with a 6-DOF model including added-mass effects and gain-scheduled LQR simulation. Their reported tracking errors are simulation results, not NEREID flight validation.

NEREID translation:
1. Parameterize outer loft and local cross-section with manufacturable Bezier/CST design variables.
2. Build a cheap geometry, volume, wetted-area, mass-property and first-order drag screen.
3. Generate CFD aerodynamic coefficient databases across airspeed, angle of attack, sideslip, control deflection and representative Reynolds conditions.
4. Couple the database to a nonlinear 6-DOF model including added mass, propulsion, buoyancy, gusts and envelope flexibility effects where validated.
5. Couple structural FEM and fatigue constraints to the geometry.
6. Compare multiple architecture branches in one dynamic MDO definition rather than preselecting only one shape.
7. Report Pareto sets, uncertainty, feasibility and manufacturing constraints; don't collapse safety into one weighted objective.

Candidate variables include envelope slenderness and cross-section, fin/wing geometry, propulsion placement, keel and mission-bay stations, gas-cell arrangement, ballonet segmentation, static-support fraction and prepared-site interface. Candidate objectives include gross mass, drag/power, structural stress/fatigue, envelope area/leakage, ground footprint/loads, maintenance burden and life-cycle helium make-up.

## 5. Dynamic MDO research translation

Bruggeman, la Rocca and Hoogreef (Aerospace Science and Technology, 2026, DOI 10.1016/j.ast.2026.111748) describe dynamic MDAO workflows where design architecture, disciplines, variables and constraints can switch inside one workflow. Their study shows that dynamic workflows can discover a Pareto front and use fewer function evaluations than separate static workflow formulations in the tested mathematical problem.

NEREID translation:
- AETHER architecture branches: rigid / semi-rigid; fully internal / semi-recessed / external mission cassette; alternate static-support targets; different lift/propulsion options.
- SWIFT branches: lift-plus-cruise / tilt-prop / compound.
- HAVEN branches: SWATH / catamaran / trimaran / semi-submersible.
- Each branch activates only its applicable models and constraints.
- Shared interface requirements remain invariant across branches.
- Maintain branch-specific requirements traceability and verification closure.

## 6. Human-centred marine comfort

Javanmard et al. (Ocean Engineering, 30 July 2025, DOI 10.1016/j.oceaneng.2025.121520) tested a 2.5 m model of a 112 m high-speed catamaran in irregular waves. The study reports up to 70% bow MSDV reduction with nonlinear pitch control in small-wave test cases. This is not a guaranteed reduction for a SWATH or NEREID.

NEREID translation:
- Compare passive hull forms first, then active controls.
- Measure response at bow, centre, stern and each occupied deck.
- Use matched wave spectra and reference headings/speeds.
- Report MSDV, frequency-weighted RMS, angular rates, peak/percentile acceleration, task interruption and actual symptoms.
- Optimize sleeping, reading, walking, dining and transfers separately.
- Preserve manoeuvring/stability and structural load constraints as hard constraints.

## 7. Maturity and claims discipline

All listed studies are related-work inputs. They do not demonstrate an integrated NEREID system. Keep evidence labels explicit: literature result, analytical screening, simulation, calibrated simulation, hardware test, model-scale experiment, full-scale test, certification evidence, operational service.

## 8. Equivalent slosh-mode software building block

The crate includes `BallonetSloshMode`, a single-degree-of-freedom linear oscillator driven by constant base acceleration and integrated with RK4 at at least 50 substeps per undamped natural period and per viscous damping time constant. Effective modal mass, damping and stiffness are calibration inputs. It exposes modal displacement, velocity, natural frequency and stored energy.

It is deliberately not a fluid solver or coupled aircraft model. Future work must identify modes and parameters per compartment/fill state, include cross-coupling, airflow/pressure control and fill-dependent geometry, then couple modal forces/moments to airship 6-DOF dynamics. Tests verify numerical properties, not physical calibration.
