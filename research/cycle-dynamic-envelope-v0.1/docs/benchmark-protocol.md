# Cargo-Cycle Dynamic Envelope Benchmark Protocol v0.1

## 1. Objective

Compare cargo-cycle configurations by their ability to complete identical declared tasks safely and predictably under matched mass, route, weather, tyre, brake, rider and measurement conditions.

Do not rank a bicycle by maximum gross vehicle mass, motor torque, nominal battery Wh or a single stopping-distance run. The functional unit is a successfully completed, declared payload-carrying task, with safety limits enforced separately.

## 2. Test articles and configurations

Each physical test article must have an immutable configuration record containing:
- manufacturer, model, variant and production/revision identity;
- frame/fork, wheel, tyre, brake, rotor, pad and control configuration;
- motor, controller, firmware, battery model/serial, BMS firmware and installed battery mass;
- accessories, racks, box/child-seat/restraint and mounting hardware;
- measured ready-to-ride mass and component mass uncertainty;
- wheelbase, contact-patch datums, CG estimate and coordinate convention;
- rated MGVW, rider limit, rack/box/seat/axle/tyre limits and their source;
- standards editions and exact conformity evidence, if available.

A variant change that affects mass, CG, brake, tire, fork, frame, battery or firmware creates a separate test configuration.

## 3. Matched payload manifest

Use one immutable payload manifest across all candidates:
- unique item IDs;
- measured item masses and uncertainties;
- load/unload sequence;
- permitted placement zones;
- restraint method;
- passenger mass treated as a distinct occupant load, not ordinary cargo.

Each vehicle gets its own loading map because frame geometry and carrier layout differ. The manifest mass and stop sequence must remain identical across candidates. Do not use one average centroid where the load moves during multi-stop service.

Measure the loaded configuration, not merely sum catalogue item masses. Record actual front/rear or individual wheel reactions on calibrated scales before dynamic tests.

## 4. Analytical model boundaries

The v0.1 oracle uses a rigid planar longitudinal approximation. It assumes:
- two effective contact patches;
- quasi-static pitch equilibrium;
- constant net deceleration;
- declared front brake-force fraction;
- declared axle friction coefficients;
- a road plane with positive-downhill grade convention;
- no steering, lean, roll, yaw, suspension kinematics, brake fade, ABS dynamics, tire load sensitivity, wheel hop or transient tire behaviour.

Use it to screen cases and generate test hypotheses, not to authorize a physical test or rider load.

## 5. Instrumentation for physical validation

A qualified physical campaign should consider:
- calibrated platform scales or individual wheel-force measurement;
- measured wheelbase, loaded tire radius, axle geometry and loaded CG method;
- synchronized GNSS/INS or validated speed/distance instrumentation;
- independent front/rear brake pressure or cable-force measurements where practical;
- rotor/caliper/pad temperature measurement;
- tire pressure and temperature;
- surface wetness and independently characterized friction conditions;
- ambient temperature, wind, precipitation and road grade;
- battery-terminal voltage/current/power/energy, with separate charger-input energy;
- rider input, brake onset, ABS/controller intervention (if present), wheel lock and test abort observations;
- calibration certificates, measurement uncertainty, timestamp alignment and raw-data hashes.

Do not infer tire friction coefficient from a catalogue value. Use measured track conditions or clearly labelled sensitivity scenarios.

## 6. Test sequence and safety

1. Complete design review, configuration identity and hazard analysis before testing.
2. Establish rated limits and independent test-laboratory requirements.
3. Start with unloaded static measurements and low-energy checks.
4. Increase payload and speed only under an approved, staged test plan.
5. Run on a controlled closed course, not live public roads.
6. Include dry and wet conditions only when a test safety case and controlled surface procedure exist.
7. Test repeated braking and downhill thermal duty separately from single-stop distance.
8. Stop on abnormal noise, deformation, pressure loss, wheel/tire damage, battery fault, brake fade, instability or instrumentation failure.
9. Record every abort, failed attempt, invalid run and repair. Do not delete an attempt from the campaign denominator.
10. Inspect the test article after each defined block; document damage, wear and adjustment.

This protocol is not itself a safe-work instruction or authorization to conduct a test. A competent test engineer/laboratory must approve the exact procedure and protective controls.

## 7. Primary outputs

### Hard gates (never weighted away)
- MGVW and every applicable component rating;
- front/rear or per-wheel load limits;
- wheel-contact retention and no observed wheel lift;
- no uncontrolled wheel lock, yaw, steering loss or path departure;
- brake-system integrity and thermal limits;
- frame/fork/wheel/rack/fastener integrity;
- battery/electrical safety;
- occupant retention and foot/leg protection for passenger configurations;
- applicable standards and legal requirements.

### Performance
- front/rear normal load and load-transfer delta;
- front/rear brake-force demand and measured response;
- stopping distance with reaction and braking phases separated;
- repeated-stop distance drift and brake thermal rise;
- loaded turning/low-speed manoeuvre performance;
- task time, completed stops, payload delivered and aborted tasks;
- battery-terminal Wh, charger-input Wh and Wh per successful task;
- service isolation, diagnosis, repair and return-to-service time.

### Economics and maintainability
- cost per successful task with unsuccessful attempts retained;
- technician-hours per 100 tasks;
- downtime distribution and spare-parts lead time;
- component replacement cost and replacement frequency;
- battery throughput and measured degradation where enough exposure exists;
- lifecycle boundary and sensitivity assumptions.

## 8. Statistics and superiority claims

Use a pilot campaign to estimate variability, instrument uncertainty and within-rider / between-rider effects. Then preregister:
- primary outcomes;
- minimum meaningful difference;
- sample size and power method;
- randomized/counterbalanced test order;
- independent units (vehicle, rider-day, route-day);
- missing-data and abort handling;
- uncertainty intervals and multiplicity handling.

Do not select a convenient sample size before estimating variance. Multiple repeated runs on one bicycle are not independent product samples.

A candidate is superior only when the pre-registered improvement is supported by matched physical evidence and no hard safety gate regresses. Publish all scenario-level deltas and negative results. Do not average a safety failure away using faster travel or lower energy.

## 9. Evidence tiers

1. Vendor-published specification or claim.
2. Standards summary / normative text.
3. Synthetic analytical vector.
4. Analyst-recomputed public specification.
5. Controlled laboratory measurement.
6. Independent third-party test.
7. Instrumented field trial.
8. Multi-site operational evidence.

Never promote vendor claims, synthetic fixtures or a model-only output to physical evidence.

## 10. Reproducibility

Freeze:
- test article configuration digest;
- payload-manifest digest;
- route and surface profile;
- weather/ambient record;
- software and firmware versions;
- instrument IDs/calibration;
- raw file hashes;
- analysis code revision;
- randomization seed;
- all exclusions and failure/abort reasons.

A report is not reproducible if raw measurement artifacts, units, calibration, boundaries or configuration identities are absent.


## 11. Multi-stop load-state replay

A fixed cargo manifest must be resolved into candidate-specific point-mass placements at every route segment. After each pickup/drop-off, recompute total mass and CG from the exact remaining load map and evaluate the braking screen for that state. Carry the route-segment identifier into the named stress scenario. Do not average front/rear load transfer across a route or silently retain the departure CG after a stop. The software screen is only a hypothesis generator; actual loaded braking and handling remain physical test gates.
