# Global Commercial EV Charge-Curve Measurement Protocol v0.1

**Status:** research measurement proposal, not an adopted standard  
**Scope:** M1/M2/N1 and N2/N3 commercial vehicles; future MCS/megawatt extensions  
**Owner:** EV-CHARGE-CURVE-001 #2116; benchmark integration #2164  
**Companion:** `schemas/ev-charge-curve-measurement-run-v0.1.schema.json`

## 1. Why this protocol exists

A charge curve is not one number such as peak kW or 10–80% time. It is a configuration- and condition-dependent relationship among SOC, battery temperature, SOH, EVSE/connector limits, pack-terminal acceptance and observed energy losses.

UNECE's Fast & Smart Charging cluster is developing a Fast Charge Power Curve (FCPC) procedure for light-duty M1/M2/N1 vehicles, with later work on consumer KPIs and investigation of heavy-duty extension. As of October 2026 the working group reported eight open points requiring validation/verification; its smart/bidirectional charging roadmap was targeted for Q1 2027. This is a standards-development activity—not yet a universal HDV/MCS procedure. Symtropy must not claim compliance with an unfinished procedure. See [GRPE-94 FCPC explanatory note](https://unece.org/sites/default/files/2026-03/GRPE-94-09e.pdf), [GRPE-95-40 status report](https://globalautoregs.com/documents/43902) and [EVE-100-05 revised terms](https://globalautoregs.com/documents/43808).

The intended contribution is an open, evidence-bound raw-data and uncertainty contract that can map to adopted regional procedures when applicable and preserve the extra boundaries needed for commercial vehicles.

## 2. Four measurement boundaries

Every run distinguishes:

1. **EVSE AC inlet:** active/reactive power and energy at the EVSE input meter.
2. **DC connector output:** voltage, current, power and energy at the defined vehicle-side or EVSE-side connector metering plane. The exact physical point must be declared.
3. **Battery pack DC terminals:** voltage, current, power and energy reaching the pack terminals after cable, contactor and connection losses.
4. **Electrochemically stored energy:** SOC/capacity-derived energy change, with the estimator, calibration and uncertainty stated. It is not a directly interchangeable electrical meter reading.

The three efficiency quantities are reported separately:
- connector energy / EVSE AC input energy;
- pack-terminal input energy / connector DC energy;
- estimated stored-energy change / pack-terminal DC input energy.

The pack-terminal charging curve is the accepted DC power at the pack terminals as a function of SOC and conditions. The SOC derivative is the stored-energy increment; a pack-to-stored-energy efficiency and uncertainty model links the two. Do not relabel pack-terminal input kWh as electrochemically stored kWh.

## 3. Test identity and controlled conditions

Each run binds exact vehicle, pack, BMS firmware, vehicle configuration digest, EVSE model/firmware/serial, connector family, cable/cooling mode and applicable protocol/standard revision. A different configuration is a different test object.

Record:
- battery nameplate capacity, SOH and how SOH was determined;
- initial and target SOC and their estimation/calibration method;
- ambient temperature and pack minimum/maximum/representative temperatures;
- preconditioning mode (none, vehicle-managed, externally managed or unknown);
- charging equipment voltage/current/power ceilings and cooling mode;
- test start/stop criteria, charge state transitions, pause/fault/derating reason codes;
- time synchronization uncertainty and all meter calibration certificates and validity dates.

Test conditions should be stratified rather than collapsed into one “representative” run:
- reference-temperature warm start;
- cold-soak with no preconditioning;
- cold-soak with vehicle-managed preconditioning;
- hot ambient / thermal derating;
- repeated back-to-back sessions to expose thermal accumulation;
- materially different SOH bands where measured packs are available;
- connector, cable-cooling and EVSE variants;
- relevant AC, DC and MCS configurations.

Use the applicable adopted test procedure as the normative source for its own scope. This protocol's stratification is an engineering proposal, not a replacement for prescribed conditioning or measurement steps.

## 4. Sampling and metrology

The schema requires a time-indexed sample series and separate meter records for AC input, connector DC output and pack-terminal DC input. The test implementation should:
- use a common monotonic clock and record the maximum clock synchronization error;
- capture elapsed time, SOC, ambient and pack temperatures, AC P/Q, connector V/I and pack-terminal V/I at each sample;
- retain charge state and all observed pause, current-limit, voltage-limit, thermal-limit and communication states;
- preserve raw samples before resampling, smoothing, binning or curve fitting;
- integrate each electrical energy boundary from the calibrated sample stream and report integration method;
- provide meter uncertainty and calibration traceability for each electrical boundary;
- report SOC-derived stored-energy change separately, including estimator and uncertainty;
- preserve original data, transformations, code versions, hashes, rights and limitations.

A 1 Hz minimum sample rate is a proposed baseline for steady charge-curve envelopes; faster sampling is needed for ramping, transient, interruption and communications-recovery analysis. The sampling frequency must be declared and justified against the dynamics being claimed. Do not interpolate across missing intervals to create a falsely continuous curve.

For exploratory engineering, obtain repeated runs per test condition. Before inferring fleet reliability or population variation, preregister a sample-size/power analysis and include between-vehicle, between-pack, between-EVSE and within-run variance. Three runs are only an exploratory repeatability screen, not a reliability sample.

## 5. Charge-curve derivation

The raw run is the primary evidence. Any derived curve must declare:
- SOC bin boundaries and basis;
- pack-terminal power definition and meter source;
- treatment of short ramps, pauses, thermal derating, power oscillation and communication interruptions;
- summary statistic (e.g. observed envelope, median or specified percentile);
- confidence/uncertainty interval and number of valid samples per bin;
- filters, smoothing, resampling and excluded data, with reason codes;
- exact vehicle/pack/EVSE/cable/software configuration digest and test condition.

Do not pool different pack temperatures, SOH values, preconditioning modes or EVSE limits into one curve unless a validated conditioning model and uncertainty analysis justify it. Manufacturer data remain manufacturer-published evidence until independently measured.

## 6. Global comparability

The core schema uses SI units, integer timestamps and explicit measurement boundaries. Region-specific approval, connector family, utility rules and tariff are attached through `market_profile_id`; they do not alter the physical measurement contract.

For global comparisons:
- align test conditions, vehicle/pack configuration and measurement boundaries;
- preserve market/standard applicability and effective dates;
- compare like-for-like confidence intervals, not only peak power;
- report power acceptance vs SOC, temperature and SOH;
- report 10–80%, 20–80% and mission-specific charge windows only when the run covers them;
- report energy efficiencies at all three conversion stages;
- report thermal excursions, derating, interruptions, taper shape and recovery;
- retain invalid, indeterminate and incomplete runs.

A test following an adopted procedure should identify its exact edition and deviations. A Symtropy run that merely resembles a standard is not “certified” or “compliant”.

## 7. Proposed benchmark targets

These are research targets, not achieved results:
- 100% of runs bind vehicle, pack, BMS, EVSE, connector and meter configuration.
- Zero missing or double-counted energy channels at all four boundaries.
- Energy integration residuals within the declared combined meter uncertainty.
- Zero accepted runs with missing calibration records for a claimed measured boundary.
- 100/100 deterministic raw-file and processing replays produce identical canonical derived reports.
- Report median/P95 curve prediction error on held-out pack/vehicle/EVSE combinations; initial target after a sufficiently powered calibration study: median <5%, P95 <10% over the supported SOC/temperature envelope.
- No model or vendor curve is promoted to measured field performance without traceable independent data.
- Global transfer claims require held-out vehicles/fleets/routes and at least three independently admitted regional datasets.

## 8. Data rights and safety

Every raw run states owner, licence/contract, privacy basis, access scope, retention and redistribution conditions. Do not ingest personal driver identifiers or precise route telemetry when unnecessary. Keep identifiable fleet data in controlled storage and publish only authorized aggregates.

The protocol does not define electrical safety procedures, authorize public-road testing, override a manufacturer's operating envelope, grant utility export permission, or replace applicable certification/homologation or standards requirements.

## 9. Claim ceiling

This is a research proposal and machine-readable evidence contract. It is not an adopted international standard, test-laboratory accreditation, type-approval procedure, battery safety certification or proof of any vehicle's charge performance. The included synthetic fixture validates schema shape only.
