# Kitchen Air Exposure Protocol V0.1

**Status:** protocol specification and synthetic contract test only.  
**Work item:** [#8177](https://github.com/Luminous-Dynamics/symtropy/issues/8177).  
**Parent:** [KITCHEN-SYSTEMS-001 #2313](https://github.com/Luminous-Dynamics/symtropy/issues/2313).

## 1. Thesis

Optimize the complete cooking-air system around occupant-relevant outcomes, not one equipment rating. The boundary includes cooking source, capture geometry, hood/fan/duct, make-up air, windows/doors, room topology, HVAC, occupant location/dwell, and time-dependent pollutant concentrations.

An exhaust airflow rating, air-change rate (ACH), capture efficiency, zone concentration, occupied-zone concentration-time proxy, personal breathing-zone exposure, inhaled dose and health risk are different quantities. They must not be substituted for one another.

## 2. Research motivation

Recent 2026 research provides four useful research leads:

- A specific experimental residential push-pull ventilation system reported 95.9–97.1% pollutant capture under its particular geometry and operating conditions. This is a research comparator, not an expected installed-home result.
- Geometry-aware hood optimization has explored capture-envelope metrics and representative breathing-point concentration.
- Multi-zone commercial-kitchen research reports that high ACH alone does not guarantee spatially uniform pollutant removal or the absence of hotspots/recirculation.
- Residential ventilation studies report interaction effects among hood operation, windows, doors and other ventilation.

These results motivate the benchmark; they do not establish that a Culina design achieves comparable performance.

## 3. Metric layers

| Metric | Meaning | Required evidence |
|---|---|---|
| Installed exhaust airflow | Actual air volume moved by installed system | Calibrated airflow measurement and declared installation state |
| Capture efficiency | Fraction captured at source | Applicable standardized test or independently validated extension |
| Capture envelope / EDCE | Spatial effectiveness of capture | Exact metric definition, protocol and validation |
| Zone concentration | Pollutant concentration at fixed sampling zone over time | Calibrated sampling or validated simulation |
| Occupied-zone concentration-time proxy | Zone concentration integrated along declared occupant zone/dwell trace | Time-aligned zone series and occupancy log |
| Personal breathing-zone exposure | Sample at person's breathing zone | Properly located personal/near-field instrument |
| Inhaled dose | Pollutant mass entering respiratory tract | Validated breathing-rate/activity/concentration model or appropriate direct method |
| Health risk | Risk under exposure and susceptibility assumptions | Competent toxicological/epidemiological assessment; out of scope |

## 4. Paired test design

Where feasible, use randomized/counterbalanced matched crossover trials with independent repeats. Freeze:
- cooking task, food mass/geometry, cookware, heat input and task duration;
- room and sensor geometry, sampling locations and time synchronization;
- window, door, HVAC and make-up-air state;
- occupants and interval-level zone/dwell traces;
- pollutant species and size fraction, sample cadence, averaging semantics;
- airflow, duct, filter loading, fan setting and background/outdoor concentrations.

Separate the declared **intervention state** (e.g. hood strategy) from the **controlled context**. The paired oracle blocks a comparison when controlled context or occupancy traces differ.

Do not treat sequential sensor time samples as independent experimental replicates. Repeat on independent runs/days and preserve all failed, missing, aborted or invalid runs.

## 5. Metrology gate

Compose [KITCHEN-METROLOGY-001 #5894](https://github.com/Luminous-Dynamics/symtropy/issues/5894). Before any physical trial, freeze:
- pollutant instruments, model/serial, range, resolution and calibration certificates;
- sampling inlet location/height/orientation, response time and interval-average method;
- time synchronization between pollutant series, cooking events and occupancy;
- airflow/pressure instruments and installed measurement procedure;
- temperature, humidity, room pressure and outdoor/background sampling;
- power/noise measurement if comparing operating burden;
- uncertainty budget, detection limit, drift, blanks, duplicates and data-loss policy.

An instrument certificate does not by itself prove that sensor placement or method is suitable for the pollutant and question.

## 6. Oracle semantics

Oracle contract version 1.2.0 accepts interval-mean zone concentration and one declared zone per occupant per interval. It emits both per-zone summaries and occupant-path proxies. It:
- rejects missing pollutant × zone × interval data;
- requires calibration-verified physical instruments with model, serial number, calibration reference and trial-time validity;
- requires matching protocol, controlled context, occupancy traces, pollutant/zone lists, method and instrument identity for a paired comparison;
- requires distinct baseline and candidate intervention states;
- records canonical input SHA-256 digests;
- requires a randomization reference and distinct baseline/candidate run-order values;\n- keeps evidence class and uncertainty interpretation explicit;

The current uncertainty aggregation linearly sums per-interval expanded uncertainty contributions into a conservative arithmetic envelope. This is not a combined statistical confidence interval. The stated coverage factor and uncertainty model must be justified by the metrology plan.

## 7. Benchmark outcomes and targets

Initial acceptance objectives, not achieved results or standards:
- zero missing pollutant × zone × interval samples in any qualified trial;
- all physical series have traceable calibration and a frozen measurement method;
- all paired trials preserve the declared controlled context and occupancy traces;
- source capture and occupied-zone concentration-time are reported separately;
- report mean, peak, p95, spatial hotspots, uncertainty, repeatability, energy, noise and operational burden;
- establish baseline repeatability and uncertainty before setting a superiority margin;
- make no SOTA/safety/health/compliance claim without matched physical evidence and independent review.

## 8. Adversarial controls

- window/door/HVAC state differs between paired runs;
- cooking load, cookware or heat input differs;
- occupancy path/dwell changes;
- sensor identity, location, calibration or clock changes;
- outdoor background changes;
- duct/filter/make-up air differs silently;
- high ACH masks a hotspot in another zone;
- mean improves while peak/p95 worsens;
- missing samples are interpolated or removed without disclosure;
- capture efficiency is presented as occupant exposure;
- synthetic/modelled values are promoted as measurements.

## 9. Standards and jurisdiction

- **ANSI/ASHRAE 62.2-2025:** current published residential ventilation standard reference for this research baseline. Confirm local adoption and applicable clauses.
- **ASTM E3087-18R26:** active capture-efficiency method for externally exhausting, wall-mounted domestic range hoods within its declared test chamber, width and airflow scope. It is not universal for island, downdraft or recirculating systems.
- **South African SANS 10400-S, fourth edition:** accessibility reference where applicable; acquire current licensed text and obtain competent professional review.
- Identify other South African building, ventilation, electrical and fire requirements per project and approval route. This protocol is not a compliance determination.

## 10. Stop/go

Synthetic contracts may be exercised locally. Physical cooking-emission trials remain blocked until metrology, laboratory/occupational-hygiene, participant privacy/consent and professional safety reviews are completed. No oracle result alone qualifies a product, health outcome, building design or ventilation system.
