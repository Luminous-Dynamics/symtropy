# South African commercial duty-cycle evidence contract v0.1

**Status:** draft data contract; no field dataset admitted  
**Date:** 28 November 2026  
**Tracking:** #7970; mission evaluator #7941/#7950; comparison harness #2164  
**Schema:** `schemas/ev-sa-duty-cycle-observation-v0.1.schema.json`

## 1. Purpose

Define a locally grounded, privacy-preserving evidence format for South African commercial vehicle operating missions. The contract is designed to capture more than a speed trace: it binds vehicle configuration, route/operating context, payload changes, subsystem energy, charging, service outcomes, measurement quality and data permissions.

The purpose is to supply real local mission distributions to #7941/#7950 and package decisions in #7892, while preserving the external comparators (NLR Fleet DNA, DriveCAT and T3CO) as separate reference lanes.

This is not a claim that any fleet has supplied data or that the schema has been validated against field telemetry.

## 2. External comparator baselines and local-data boundary

- NLR Fleet DNA includes commercial fleet operating data; its public description reports 974 delivery-van driving days from 94 vehicles and 553 delivery-truck days from 36 vehicles. These are United States data and are not South African operating evidence. https://www.nlr.gov/transportation/fleettest-fleet-dna
- NLR DriveCAT offers certification and real-world commercial drive cycles, including parcel delivery and refuse collection. Preserve cycle provenance, units, and vocation. https://www.nlr.gov/transportation/drive-cycle-tool
- NLR T3CO models lifecycle costs and performance for commercial vehicles. It explicitly accounts for charge/fuel dwell, payload capacity impacts and downtime. Use it as an external economic/model baseline; do not claim superiority without running a fair paired comparison with matched inputs and model versions. https://www.nlr.gov/transportation/t3co
- South Africa's National Freight Databank provides national freight flow, corridor and origin/destination context, not second-by-second vehicle telemetry. https://freight.transport.gov.za/
- The South African Transport Starter Data Kit contains annual historic passenger/freight activity and energy/load-factor context for 1990–2021, not vehicle-day speed/payload traces. https://zenodo.org/records/10410364
- Stats SA's NHTS 2020 is a household travel survey, not a commercial fleet operational duty-cycle sample. https://www.datafirst.uct.ac.za/dataportal/index.php/catalog/886

This gap statement concerns public/retrieved sources, not private telematics held by fleet operators or service providers.

## 3. Record and sampling units

The primary admitted unit is a **vehicle-day mission record** with time-series samples and event records. Repeated samples within a vehicle-day are not independent vehicles.

Required identifiers:
- `record_id`: stable pseudonymous record token.
- `vehicle_token`: pseudonymous vehicle identifier; no VIN is included in a public export.
- `fleet_token`: pseudonymous fleet identifier.
- `route_manifest_digest`: digest of the exact route revision; raw route geometry remains access-controlled.
- `configuration_digest`: digest of the exact vehicle/body/battery/software/tyre configuration.
- `mission_id`: cohort/mission contract identity linking to #7941 without exposing customer identity.

Keep N1 vans, bakkies and N2 medium-duty trucks separate. Also stratify by vocation, body type, payload band, ambient/season, terrain/grade, stop density, HVAC/refrigeration/PTO use and charging context.

## 4. Observation channels

### Vehicle and configuration
Exact class, model/variant/model year, GVM, axle/tyre limits, body/conversion, battery pack, firmware/software and tyre configuration. Configuration evidence must identify whether the value is homologated, supplier-declared, measured or inferred.

### Motion and route
Timestamp, clock source, time synchronization quality, odometer, speed, acceleration, grade/elevation provenance, road-surface class, traffic/stop/idle state and route revision. Retain original sampling cadence. Do not publish precise customer routes or delivery schedules.

### Payload and work
Record payload mass and, where available, axle distribution at departure and every loading/unloading/service event. Payload tonne-km is computed by route segment:
`sum(payload_mass_segment × distance_segment)`.
Do not multiply departure payload by the entire route distance when loads change after stops.

### Energy
Keep named meter planes distinct:
- battery terminal;
- traction;
- cabin HVAC;
- cargo thermal / refrigeration;
- liftgate/PTO;
- body auxiliary;
- standby;
- charger AC/DC input;
- site/grid import/export.

Do not add subordinate subsystem channels to a total if the total meter already includes them. Every channel requires a boundary definition, meter/instrument identity, units, calibration evidence and uncertainty.

### Thermal cargo
For refrigerated missions, record air temperature by zone, representative product/core temperatures, setpoint, ambient temperature/humidity, door duration/events, cargo mass/loading fraction and PCM/eutectic thermal state where fitted. Air temperature alone does not prove product temperature compliance.

### Service and economics
Record committed missions, completed on time, late, cancelled, unserved and unresolved outcomes separately. Include faults, downtime, repair/parts delay, return SOC, charging dwell and explicit cost scope. Never infer delivery success, payload or cost from GPS alone.

## 5. Evidence classes and promotion

Each field or channel is tagged as one of:
- `measured`: raw value from an identified instrument/system, with method and quality metadata;
- `supplier_declared`: manufacturer/dealer/BMS claim not independently measured;
- `inferred`: derived from other admitted values with formula and assumptions;
- `modelled`: model output with model/version and support envelope;
- `synthetic`: authored fixture or simulated input.

A field-level evidence class is mandatory because a single trip record may contain measured motion, supplier-declared battery capacity, inferred grade, and synthetic test annotations. Never promote a whole record above its weakest required evidence for a particular claim.

## 6. Clock, metrology and data-quality rules

- Preserve original timestamps and cadence before resampling.
- Record timezone, UTC normalization, clock source and maximum measured offset/uncertainty.
- Record sensor serial, calibration certificate, validity interval, range, units, uncertainty and placement.
- Check clock drift and cross-device alignment before combining BMS, GNSS, body controller, thermal and auxiliary meter data.
- Retain missing, saturated, invalid and out-of-range samples with explicit quality flags; do not interpolate across mission-critical events and call the result measured.
- Reconcile odometer/GNSS distance and energy at compatible meter boundaries.
- Validate physical units and plausible bounds; all conversions retain their formula and source.
- Preserve raw bytes and SHA-256 before transformation; record transform code revision, parameters, output digest and evaluator version.
- Hashes prove byte identity only; they do not prove sensor calibration or source truth.

## 7. Privacy, licensing and access

Route traces and schedules may identify drivers, customers, workplaces and operational patterns even when names are removed. Before collection:
- obtain fleet-owner authorization and appropriate worker/driver notice or consent as required;
- perform privacy/legal review under POPIA and contractual obligations;
- define purpose, controller/operator roles, permitted users, retention, withdrawal, security and incident process;
- store raw high-resolution location and linkage keys in restricted access;
- publish only aggregates or generalized spatial profiles after disclosure review;
- record license and permitted reuse; no public release is implied by collecting data.

## 8. Data splits and evaluation

Do not randomly split individual time samples. Split by vehicle identity and vehicle-day, route/day and time period. Hold out whole vehicles or fleets where possible. Keep calibration, development and locked evaluation sets separate. Record leakage tests and excluded records.

Report distributions by vocation and supported strata. P50/P90/P95 are descriptive only when sample sizes and effective independent units support them. A small convenience sample must not be used to claim fleet-population reliability or rare-event probabilities.

## 9. External tournament

Compare on identical admitted mission records:
1. a transparent road-load/grade/stop-start/auxiliary energy baseline;
2. an appropriate versioned NLR/FASTSim/T3CO reference where the vehicle class and inputs are within scope;
3. the candidate Luminous model;
4. instrumented vehicle observations as independent truth data.

Keep NLR's US profiles separate from South African measured profiles. Report model error by vocation, payload, grade, ambient and stop-density strata. Use paired comparisons, held-out route-days, uncertainty intervals and all failed/indeterminate records.

The prospective differentiator is not merely a locally named drive cycle. It is the combined chain of local duty data, changing payload, measured subsystem boundaries, configuration identity, calibrated reserve prediction and service outcomes.

## 10. Pilot and acceptance

An exploratory pilot may target at least 30 vehicle-days per selected vocation, but this is a coverage target, not a powered statistical sample or representative fleet estimate. Final sample sizes and independence assumptions require a preregistered variance/power or precision analysis.

Acceptance requires:
- raw-source digest, provenance, data license/permission and transform lineage for every admitted profile;
- explicit supported/missing/not-applicable disposition for required fields;
- no unlabelled synthetic/inferred field promoted to measured;
- separate N1/N2 and vocation cohorts;
- clock, distance, payload and energy reconciliation with uncertainty;
- leakage-free vehicle/day/route splits;
- privacy approval before access or publication;
- independent replay from raw artifacts to normalized profile and report.

## 11. Integration

- #7970 owns local dataset admission, privacy, sampling and duty-cycle reconstruction.
- #7941/#7950 consume admitted mission inputs and calculate mission reports.
- #2164 owns common comparison methodology and evidence classes.
- #7892 owns LC-02 package design and instrumentation requirements.
- #7953 owns competitor source ledger.
- #7955 owns refrigerated thermal design and its measured channels.
- #7240 owns forecast calibration and deployment-shift methodology.
- #2139 owns depot grid-capacity and charging scheduling.

Do not build a second fleet optimizer, TCO engine, spatial platform or general measurement framework.

## 12. Claim ceiling

Draft schema and protocol only. No South African fleet data, representative sample, measured route profile, validated energy model or Luminous vehicle superiority is claimed. Physical collection needs written access, suitable instrumentation, safety planning, privacy review and all applicable approvals.