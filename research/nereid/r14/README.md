# NEREID R1.4 — AETHER realised-performance and morphology experiment

R1.4 extends the R1.3 contract-first programme with an executable accounting boundary for integrated solar, wind-assist, propulsion, hotel-load and storage performance. It also defines the evidence needed to compare Spiral Spine candidates without confusing gross device output with vessel-level benefit.

## Decision boundary

R1.4 does not select a hull, sail technology, power source, panel supplier or installed capacity. It defines falsifiable experiments and rejects unsupported performance claims. No generated benchmark value is a measured NEREID result.

## Core paradigm: realised mission performance

The comparison unit is a paired voyage: same service contract, route/weather window, speed/schedule requirement, displacement, payload, hotel service, reserve policy and environmental boundary. Compare a baseline vessel against a candidate with the energy device enabled and disabled / counterfactually removed using a declared model. Report measured and modelled quantities separately.

### Keep these ledgers separate

1. PV DC energy at module output.
2. PV energy delivered to the vessel bus after MPPT, conversion, wiring and curtailment.
3. Wind-device aerodynamic force and moment, with uncertainty.
4. Wind-device electrical demand and auxiliary demand.
5. Propeller / shaft power and fuel or primary-energy input.
6. Battery charge and discharge, including round-trip losses and state-of-charge closure.
7. Hotel loads by service category.
8. Avoided propulsion energy relative to the matched counterfactual.
9. Thermal recovery and useful exergy, separately from electricity.
10. Unserved energy, reserve violations and mission interruption.

Battery discharge is not primary generation. Avoided propulsion demand is not electricity generated. Rotor thrust is not net voyage saving. A turbine's output must include the added drag / propulsion penalty from extracting energy from the ship's apparent wind.

## AETHER experiment matrix

- PV surfaces: horizontal canopy, stepped canopy, pergola, multi-angle facade; evaluate shading, temperature, salt/fouling, service access, structural mass and annual route yield.
- Wind propulsion: Flettner rotor, suction wing and rigid wing; use vendor curves only as labelled inputs, not universal truth.
- Spiral turbine: independent exploratory branch; compare net bus energy after vessel drag, conversion, structure, noise and maintenance. Do not conflate with a rotor sail.
- Placement: 3 vs 4 devices, with aerodynamic interference, visibility, windage, stability, structural foundations, escape routes and tender operations.
- Energy dispatch: deterministic baseline, rule-based forecast dispatch, robust / MPC candidate; safety reserves and hard constraints cannot be traded away.

## Realised-performance protocol

Pre-register:
- matched voyage windows and exclusion criteria;
- apparent wind, true wind, heading, speed through water, speed over ground, current and wave measurements;
- device state, rotor RPM / wing configuration, electrical demand and measured structural loads;
- shaft power / fuel flow and propulsion configuration;
- battery SOC, charge/discharge power and bus metering;
- PV plane-of-array irradiance, module temperature and MPPT / inverter outputs;
- sensor calibration, clock synchronisation, missing-data policy and uncertainty budget;
- counterfactual method and covariate adjustment;
- independent holdout voyages and sealed data splits.

Use repeated on/off or matched-window comparisons where operationally safe. Do not infer causal savings from device utilisation alone. Report wind potential, speed, route, weather and loading distributions. Distinguish measured thrust, inferred thrust, modelled counterfactual and realised fuel/energy savings.

## Benchmark competitors

Compare under equal information and compute budgets against:
1. Naval-architect-led design-of-experiments baseline.
2. NSGA-II and MOEA/D multi-objective evolutionary baselines.
3. Multi-fidelity Bayesian optimisation.
4. Robust voyage / weather-routing baseline.
5. Vendor performance model, clearly labelled and independently checked.
6. Matched no-device vessel counterfactual.

Metrics: feasible-solution yield, Pareto hypervolume, epsilon indicator, regret to a high-budget reference frontier, wall-clock and solver calls, interval coverage / calibration, OOD degradation, net kWh or fuel saved per voyage, device availability, unserved load, mass/CG impact, lifecycle cost and maintenance burden. No single aggregate score may hide a safety failure.

## Falsification / adversarial controls

- Battery discharge incorrectly counted as renewable generation.
- Avoided shaft energy counted as generated electricity.
- Rotor thrust reported without electrical demand or leeway/rudder penalty.
- Wind turbine output reported without apparent-wind / propulsion penalty.
- PV nameplate capacity substituted for delivered bus energy.
- Shading, temperature, fouling or curtailment silently omitted.
- Device-on and device-off voyages differ in speed, displacement, hotel service or weather.
- Correlated sensors share calibration or clock failure but are claimed independent.
- Missing data is silently imputed as zero or favourable performance.
- Weather and route holdouts leak into model tuning.
- Structural mass, foundations, access and maintenance are excluded from the comparison.

## Acceptance gates

A result may be called:
- SYNTHETIC: authored fixture only.
- MODELLED: output from identified model and declared inputs.
- CALIBRATED: model checked against identified observations with residuals and uncertainty.
- MEASURED: instrumented observation with calibration and provenance.
- INDEPENDENTLY_REVIEWED: separate reviewer / method and declared scope.
- CLASS_ACCEPTED: only when written acceptance exists from the relevant class / authority.

No benchmark result authorises construction, operation, certification or a safety-critical control action.

## Regulatory and technical interface

Engage the intended flag and classification society before freezing wind-device foundations, stability criteria, manoeuvring limits, electrical integration, fire protection or passenger-ship assumptions. Apply the current, vessel-specific rules and statutory instruments; R1.4 is not a regulatory determination.

## References to track

- 2026 review of wind-propelled ships and global deployment, DOI 10.1016/j.ijnaoe.2026.100785.
- 16 Dec 2026 industry discussion of realised wind-propulsion performance measurement, strain gauges, on/off testing and operational confounders.
- 2026 rotor-sail endplate geometry study, DOI 10.1016/j.oceaneng.2026.127268.
- ITTC seakeeping CFD verification and validation guidance.
- IMO GreenVoyage2050 wind-assist technology information.
- IACS Unified Requirements and the applicable member-society rules.

## Explicit non-claims

No NEREID vessel performance, annual PV yield, fuel saving, stability margin, class approval, physical test, sea trial or vendor capability is established by this package.