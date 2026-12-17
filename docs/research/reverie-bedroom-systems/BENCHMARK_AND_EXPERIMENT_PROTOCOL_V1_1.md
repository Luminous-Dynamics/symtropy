# REVERIE v1.1 — Benchmark and experiment protocol

**Status:** Proposed research protocol. Not a certification scheme or established industry standard.

## 1. Benchmark principles

- Compare complete systems under matched service: acceptable comfort for each occupant, adequate IAQ, moisture safety and equivalent occupancy/weather.
- Include room HVAC, ventilation, bed PCS, controls and humidity equipment in total energy.
- Separate vendor claims, model predictions, calibrated measurements and human outcomes.
- Publish per-occupant and worst-occupant results.
- Keep safety, IAQ and moisture as non-compensatory gates.
- Preserve raw measurement coverage, uncertainty and missing-data reasons.

## 2. Comparator configurations

A. Room HVAC + baseline bedding.  
B. Room HVAC + passive upgraded bedding/textiles.  
C. Room HVAC + fan-based personal comfort system.  
D. Room HVAC + hydronic/conductive bed PCS.  
E. Hybrid system only after A–D have been characterized.

Where practical, test the same physical room, bed, occupancy surrogate, outdoor condition, ventilation duty, humidity and comfort criterion. Record device placement and heat destination.

## 3. Whole-system energy boundary

Meter room heating/cooling; ventilation supply/extract fans; bed conditioning device and pump/fan; lighting and local controls; dehumidification/humidification where used; standby and auxiliary electrical power.

Measure or estimate with a declared uncertainty budget: useful heat removed from the bed microclimate; electrical input to the bed unit; condenser/rejection heat and its destination; room HVAC response; latent moisture transfer and condensate.

Do not double-count sleeper heat. A bed cooler that rejects heat inside the conditioned room returns some or all extracted heat; remote rejection does not automatically save energy. Compare measured total kWh at equivalent occupant service.

Primary normalized metric: total kWh per acceptable occupant-night. Publish raw kWh/night and confidence intervals alongside it. An occupant-night is acceptable only if mandatory safety/IAQ/moisture gates pass, measurement coverage is adequate and that occupant meets the predeclared comfort criterion.

## 4. REVERIE-Bench challenge suites

### EXP-PASS — evidence integrity
Positive/negative fixtures for schema quality, timestamps, unique IDs, stream identities, calibration, missing channels, estimates and expected-window coverage. An absent expected stream reports 0%.

### PAIR-FAIR — plural comfort
Run two occupant surrogates and later two-person pilots with deliberately opposing acceptable ranges. Publish each person's acceptability, time outside band and worst-person result. No majority average. Human non-inferiority margins must be set before outcome inspection.

### LOOP-FIDELITY — physical realization
Inject setpoint steps, outdoor disturbances, actuator saturation, sensor drift, communication loss and manual overrides. Report separately command acknowledgement, actuator execution, environmental observation coverage, time inside environmental tolerance, response delay, settling, overshoot, undershoot and failure causes.

The denominator for realization is the full scheduled controllable interval. Missing data cannot count as success. Provisional post-commissioning target: at least 90% of scheduled controllable time inside declared tolerance, reported by zone and variable; this is a REVERIE stretch goal, not an industry standard.

### MATCHED-SERVICE — energy and comfort
Test A–D configurations with matched service conditions. Report each occupant, absolute electrical consumption, uncertainty, thermal destination and adverse interactions. Do not count an energy reduction if the system worsens IAQ, moisture, acoustic or occupant-acceptability gates.

### MOISTURE-SAFE — condensation and latent load
Test high-humidity states, cold surfaces, interrupted ventilation, condensate obstruction and sensor failure. Measure local pressure, dew point, coldest surface and uncertainty margin. Check visible condensation and hidden moisture accumulation.

### TRANSFER-GENERALIZATION — unseen users and homes
Use chronological splits for time-series control; leave entire participants and homes/sites out of model development. Report calibration, uncertainty, abstention, intervention utility and worst-occupant outcomes. Randomly splitting nights from the same person across train/test is leakage.

## 5. Pre-human engineering qualification

1. Desk calculations and synthetic test fixtures.
2. Calibrate reference instruments and document uncertainty.
3. Build heated body surrogates at each sleeping position.
4. Add independent breathing/moisture source simulators.
5. Commission supply/extract, filter pressure drop, airflow distribution and acoustic transfer.
6. Perform thermal destination and condensate safety tests.
7. Perform disturbance and fault injection.
8. Only after mandatory engineering gates pass, propose a human feasibility protocol with ethics review and pre-registration.

## 6. Human study design

Use randomized/counterbalanced crossover or micro-randomized interventions where appropriate, adaptation/washout periods, assessor blinding where feasible, pre-registered primary outcomes and a prospective power calculation based on pilot variance and a predeclared smallest effect of interest.

Distinguish subjective comfort and sleep diaries, actigraphy and polysomnography. Consumer wearable sleep-stage estimates are exploratory, not ground truth. A small pilot is for feasibility and variance estimation, not definitive sleep efficacy. No claim that REVERIE treats insomnia, sleep apnea or another medical condition.

## 7. Reporting contract

Every report includes run/configuration IDs and digests; room geometry and coordinate frame; occupancy/surrogate loads; weather/outdoor pollutant context; instrument identity, calibration and uncertainty; expected streams and valid coverage; raw measurement or privacy-safe aggregates; failed tests/exclusions/missing data; raw and normalized energy; per-occupant and worst-occupant outcomes; comparator/split definitions; and claim class (standard, published study, vendor claim, model, measured result or human outcome).

## 8. Gate order

G0 design safety and requirements.  
G1 instrumentation/calibration.  
G2 room/air/acoustic/light commissioning.  
G3 thermal/bed and moisture-safe bench.  
G4 matched-service engineering benchmark.  
G5 human feasibility and transfer.  
G6 independent review and product claims.

A failure or unknown at a mandatory gate is not a pass.
