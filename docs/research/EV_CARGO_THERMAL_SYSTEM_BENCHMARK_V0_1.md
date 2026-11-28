# EV cargo thermal system and refrigerated-body benchmark v0.1

**Status:** R&D specification and evidence protocol; no refrigeration hardware or PCM performance validated  
**Date:** 28 November 2026  
**Tracking:** #7955; LC-02 #7892; cargo mission benchmark #7941; converter interface #7946

## 1. Purpose

The refrigerated body is a thermal process and a major onboard energy consumer. It cannot be specified as an ordinary van plus a nominal compressor rating.

The system must maintain cargo/product temperature requirements through ambient heat, solar loading, vehicle speed, payload thermal mass, multi-stop doors, dwell, defrost, parking soak and battery power constraints.

## 2. Research findings

- Ramirez-Quintero et al., *Energy Conversion and Management* (1 June 2026), model integrated electric refrigerated transport and fuzzy-PID compressor control. The paper explicitly treats thermal stability, battery mass, energy demand and compressor cycling as coupled design objectives. DOI: https://doi.org/10.1016/j.enconman.2026.121450
- Cirillo et al., *International Journal of Refrigeration* (October 2026), evaluate PCM-based refrigerated transport across climates and door-opening duty. Their results identify climate-dependent PCM exhaustion; in the hottest modeled cases, PCM can fully melt before the end of the delivery cycle. DOI: https://doi.org/10.1016/j.ijrefrig.2026.107058
- Ding et al., *International Communications in Heat and Mass Transfer* (December 2025), study PCM control during door openings at 66% loading. DOI: https://doi.org/10.1016/j.icheatmasstransfer.2025.109824
- A 2026 Journal of Energy Storage numerical study investigates PCM geometry and pre-cooling behaviour. DOI: https://doi.org/10.1016/j.est.2026.121584
- Nature Reviews Clean Technology (2025) reviews transport refrigeration and identifies PCM and insulation opportunities with constraints around material stability, supercooling, weight, placement and safety. DOI: https://doi.org/10.1038/s44359-025-00094-6

These findings establish a serious R&D opportunity, not validated savings for LC-02 or South African use.

## 3. Paradigm shift

Optimize **compliant cargo tonne-hours per battery-terminal kWh and lifecycle rand**, not compressor kW or nominal vehicle range.

A refrigerated mission fails if cargo exits its declared temperature envelope, even when the vehicle returns with excess SOC. A thermal store is only useful if it retains enough cooling through the final stop and can be recharged before the next mission without imposing an uneconomic payload or depot penalty.

## 4. Architecture tournament

Test the following against the same body, insulation, cargo simulator, route, door events, ambient and product temperature envelope:

1. Conventional electric refrigeration with declared electrical boundary.
2. Variable-speed inverter/DC compressor with speed/load management.
3. Depot pre-cooling, improved insulation and no additional PCM.
4. PCM/eutectic thermal storage with depot recharge.
5. PCM + variable-speed active refrigeration.
6. Hybrid buffer sized for door-opening and transient peaks, with active compressor handling the rest of the mission.
7. Optional solar/auxiliary energy only as a separately accounted, weighed and costed candidate.

Natural-refrigerant alternatives are a separate safety/maintenance study. Flammability, toxicity, pressure, leakage, technician qualification, service tooling, supply and applicable regulatory obligations must be resolved before any refrigerant selection.

## 5. Coupled system model

Inputs must include:
- cargo class and actual product temperature/handling envelope;
- cargo mass, initial thermal state, packaging and airflow resistance;
- compartment geometry, insulation and thermal bridges;
- solar irradiance, ambient temperature, humidity where relevant, wind and vehicle speed;
- stop/dwell sequence and each door-opening time, duration and aperture;
- cargo loading/unloading, thermal mass and airflow blockage;
- compressor performance map, variable-speed control, evaporating/condensing conditions and COP;
- fans, defrost, pumps, standby and body electronics;
- PCM material, phase transition, latent heat, conductivity, mass, geometry, containment, ageing and melt/freeze state;
- battery SOC, temperature, allowable power and competing traction/HVAC demand;
- depot electrical supply, pre-cooling window, tariff, charger and next mission commitment.

A steady constant-kW compressor model is not sufficient for door-event and transient sizing. The first simulation must use dynamic heat loads and identify model uncertainty before optimization.

## 6. Metrics

### Cargo quality
- compliant cargo tonne-hours / committed cargo tonne-hours;
- spatial minimum/maximum and sensor uncertainty;
- degree-minutes and duration outside the allowed temperature envelope;
- pull-down time;
- recovery after each door opening;
- final-stop compliance margin;
- temperature compliance by location and product load.

### Energy
- refrigeration battery-terminal Wh by mission;
- traction, cabin HVAC, cargo thermal, liftgate/PTO, body auxiliary and standby channels;
- Wh per compliant cargo tonne-hour;
- Wh per on-time delivery and total kWh per route;
- charger input and site-meter energy in separate boundaries;
- compressor starts/hour, runtime, peak/average power and thermal derating.

### Mass and payload
- refrigeration, insulation, PCM, battery and auxiliary-system mass;
- finished payload and axle-load impact;
- cargo volume/pallet-geometry reduction;
- centre-of-gravity and body mounting changes;
- PCM recharge mass/volume and depot system capacity.

### Economics and maintenance
- equipment capex and body-conversion cost;
- energy, demand charges, maintenance and PCM/refrigerant replacement;
- service access, leak inspection, cleaning, recovery and end-of-life;
- ZAR per compliant delivery and per compliant cargo tonne-hour;
- cost of rejected/spoiled cargo only where independently recorded.

## 7. Experimental protocol

- Use the same vehicle/body insulation, cargo simulant, mass, setpoint, door-event schedule, route and ambient window for A/B comparisons.
- Calibrate multiple distributed product-simulant and air sensors; preserve location IDs, clocks and calibration.
- Independently meter every electrical subsystem.
- Test representative hot ambient and solar-soak conditions; do not use a cool laboratory result to claim hot-climate performance.
- Run full multi-stop cycles with loading, unloading, door holds, dwell, traffic, parking and final return.
- Measure PCM state-of-charge/melt fraction or a validated proxy throughout the route.
- Repeat multiple days and independent bodies/units before field claims.
- Keep the thermal test method and any applicable food/pharma temperature compliance method distinct from vehicle range certification.

## 8. Frozen negative controls

- One air sensor is used as proof of cargo-wide compliance.
- PCM is counted as fully charged at departure without a verified melt/freeze state.
- PCM exhaustion before the final delivery is hidden by average temperature.
- Defrost, fans, pumps, standby or door events are omitted from energy accounting.
- Site-meter or charger-input Wh is relabelled battery-terminal Wh.
- Thermal-store mass is omitted from finished payload and axle calculations.
- Temperature is maintained by violating the battery/reserve requirement.
- Simulated savings are promoted to physical prototype evidence.
- Refrigerant service/fire/pressure risk is omitted.
- Bad cargo temperature observations or failed deliveries are removed from the cohort denominator.

## 9. Proposed target ladder (not achieved)

- Zero cargo temperature-envelope failures in the frozen deterministic negative-control suite.
- Long-term field target of ≥99% compliant cargo tonne-hours, only with an appropriate sampled population, confidence bounds and all failed/unresolved missions retained.
- Stretch research hypothesis: ≥10% lower combined traction + cargo-thermal battery-terminal Wh per compliant cargo tonne-hour than a matched electric refrigeration baseline.
- Thermal-system mass penalty target ≤5% of the baseline finished rated payload unless independently evidenced service economics justify a larger penalty.
- 100% separation of traction, cabin, cargo thermal, PTO, body auxiliary and standby energy channels.
- Demonstrate thermal-store recharge sufficiency for the next committed mission, not just current route performance.

Targets require preregistered baselines and measurement uncertainty. They are not predictions or current Luminous performance.

## 10. Integration

- LC-02 CAD/mass/axle package: #7892.
- Mission energy/service scorecard: #7941.
- Converter interface and body identity: #7946.
- Market/competitor baseline: #7953.
- LC-03 bakkie engineering is independent: #7954.

## 11. Claim ceiling

This is an R&D and benchmark specification. No PCM energy saving, cold-chain compliance, refrigeration range extension, payload preservation, refrigerant safety, regulatory conformity or fleet benefit is claimed until matched physical tests and relevant safety/conformity reviews are complete.
