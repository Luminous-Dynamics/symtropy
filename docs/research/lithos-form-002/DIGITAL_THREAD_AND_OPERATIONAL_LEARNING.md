# LITHOS — Digital Thread and Operational Learning

**Programme:** TIME-001  
**Version:** 0.1.0  
**Status:** research protocol

## 1. From static digital twin to lifecycle evidence

A digital model is not automatically a digital twin. A render, BIM file, simulation dashboard or sensor feed alone is not enough.

LITHOS should maintain a traceable chain:

`Intent → Requirements → Candidate → Analysis → Decision → Fabrication → As-built → Commissioning → Operation → Maintenance → Adaptation`

Every transition records what changed, who or what produced the record, the source artifact, tool/version, assumptions, date, and the evidence state. Corrections create new versions; historical design claims are not silently rewritten to match measured outcomes.

## 2. Current research signal

A 15 October 2026 scoping review of operational building digital twins examined 37 deployments meeting its criteria. It reported indoor-environment monitoring in 73% of studies, only 24% reaching control-driving/prescriptive maturity, and only 27% reporting quantitative outcomes. It also found ontology-based interoperability increasing with maturity. This suggests the field still has a gap between monitoring dashboards and measured, interoperable operational improvement. https://doi.org/10.1016/j.enbuild.2026.117935

A 2025 Energy and Buildings study demonstrated EnergyPlus as an operational digital-twin engine using in-situ data from a multi-zone office. For its tested periods, the calibrated model predicted hourly cooling loads within 30% and zone air temperatures within 1.5°C. These are study-specific outcomes and must not become universal LITHOS acceptance limits. https://doi.org/10.1016/j.enbuild.2024.115257

## 3. Great Archive operational model

The Great Archive requires distinct operating models:

### Public and occupied spaces
- occupancy and utilization;
- daylight, glare, temperature, humidity and air quality;
- acoustic conditions and wayfinding;
- opening hours, security and event schedules;
- energy, water and maintenance.

### Research and conservation spaces
- controlled access and supervised use;
- environmental setpoints appropriate to specific materials and activities;
- environmental stability and alert response;
- digitization equipment, vibration, dust and lighting controls;
- operator procedures and documented exceptions.

### Protected collections
- collection-specific temperature and relative-humidity requirements defined by the archive/conservation specialist;
- monitoring and alarms with redundancy appropriate to collection risk;
- fire, water ingress, smoke and pest strategies;
- independent power and operational continuity requirements;
- secure access and chain-of-custody records;
- disaster recovery and off-site continuity.

The design must not impose one global comfort or humidity target across all spaces. Nor should every space be continuously monitored merely because sensors are available. Each sensor must be justified by a requirement and an action or decision it supports.

## 4. Sensor and data architecture

For each sensor or data source, record:

- stable sensor ID and location/zone;
- measured variable and unit;
- calibration certificate and calibration date;
- sampling interval and time synchronization;
- accuracy, precision and uncertainty;
- data quality flags and missing-data policy;
- maintenance/replacement history;
- controller or system association;
- data owner, purpose, retention and access permissions.

Prefer non-personal environmental and system telemetry. Occupant studies and any potentially identifying or sensitive data require separate consent, privacy review, aggregation and retention rules. Avoid building surveillance into the architecture merely to measure occupancy.

## 5. Model calibration and drift

A model is calibrated only against a declared measured dataset and evaluation procedure.

Report:
- training/calibration and holdout periods;
- weather and occupancy alignment;
- meter coverage and data quality;
- MAE, RMSE, bias and appropriate normalized errors;
- hourly/seasonal error distributions;
- prediction intervals and coverage;
- model changes and parameter lineage;
- drift detection and re-calibration triggers.

Never calibrate and report accuracy on the same period without disclosing it. Keep an out-of-sample holdout. Separate model error from sensor error and unobserved operational changes.

## 6. Operational learning loop

1. Compare predicted and measured performance.
2. Identify whether the difference comes from design assumptions, construction variation, system commissioning, control strategy, occupancy or sensor quality.
3. Create a traceable issue record.
4. Assign a responsible operator or professional.
5. Test proposed operational changes in a model or controlled trial.
6. Measure consequences and unintended effects.
7. Record accepted changes in the as-operated model.
8. Feed generalized lessons into future LITHOS design rules, with source and confidence.

The system must not automatically change life-safety systems, archive environmental controls or occupant-facing conditions without authorized human/operator approval and the applicable safety process.

## 7. Lifecycle metrics

| Dimension | Measure |
|---|---|
| Energy | Annual and end-use energy, peak demand and predicted/measured gap |
| Water | Potable demand, reuse, leakage and drought response |
| Indoor environment | Hours within project-defined comfort/preservation criteria; duration and severity of excursions |
| Collections | Environmental stability, incident/near-miss record, monitoring coverage |
| Public service | Visits, use by space/time, service availability and accessibility feedback |
| Maintenance | Planned/unplanned hours, costs, defects, time-to-repair and spare-part availability |
| Materials | Component condition, repair/replacement, reclaimed mass and destination |
| Adaptability | Conversion time, cost, disruption, embodied impacts and retained components |
| Resilience | Service continuity and recovery under declared disruption scenarios |

Report rates, distributions and context. Do not compare buildings without aligning programme, climate, occupancy, age, operating hours and system boundary.

## 8. Proposed operational targets

- Every high-consequence design claim has a named commissioning or operational verification method.
- 100% of critical collection environmental requirements have a defined monitoring, alert and response owner.
- 100% of sensor records include units, calibration status, location/zone and quality flags.
- Every measured performance comparison uses a held-out period or clearly disclosed calibration-only status.
- A twelve-month post-occupancy review is completed after opening, with repeated user and operator engagement.
- At least one adaptation scenario is rehearsed in the model and one maintenance/replacement procedure is verified for each critical assembly family.

These are process targets; numerical energy, temperature, humidity, comfort and water limits remain project-, collection-, climate- and jurisdiction-specific.

## 9. Evidence boundary

- A sensor reading is an observation with uncertainty, not automatically ground truth.
- A calibrated model is not perfect and is valid only for its tested scope.
- A dashboard is not a validated operational digital twin.
- A post-occupancy survey is not proof of structural performance.
- A measured prototype fragment does not validate an entire building.
- A building's actual performance must not be inferred from a design-stage simulation.

The value of TIME-001 is the persistent connection between what was intended, what was built, what was measured, what changed and what should be learned.
