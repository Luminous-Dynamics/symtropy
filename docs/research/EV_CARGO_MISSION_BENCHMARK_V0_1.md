# EV-CARGO-MISSION benchmark contract v0.1

**Programme:** Luminous Dynamics EV family  
**Status:** benchmark protocol and synthetic software kernel; no physical vehicle results  
**Date:** 28 November 2026  
**Owner:** #7941; architecture #7888; LC-02 design #7892

## 1. Purpose and paradigm shift

The unit of comparison is not a vehicle in isolation. It is **verified, on-time, payload-carrying service delivered by a specific vehicle, battery, body conversion, route, depot and operating policy**.

The benchmark asks:

> How much safe and useful commercial work can this exact configuration deliver per unit of energy, cost, time and capital under an explicitly declared mission contract?

This shifts competition from nominal range, battery capacity and peak charger power to mission productivity and service economics. Results must remain a Pareto frontier across service, payload, energy, cost, safety, availability, repairability and lifecycle impact. No weighted score may compensate for a hard safety or legal-limit failure.

## 2. System boundary and evidence classes

Every result declares its boundary and evidence tier.

### Evidence tiers (not interchangeable)
- **Synthetic:** authored fixtures and arithmetic oracles only.
- **Modelled:** simulation or model output with pinned assumptions and model identity.
- **Supplier-declared:** datasheet, quotation, product claim or supplier test report.
- **Laboratory:** calibrated component, module or pack test.
- **Instrumented prototype:** production-representative vehicle/body, calibrated sensors and declared route.
- **Fleet operational:** repeated real missions with vehicle, driver, route and depot population identified.
- **Certified test:** result from the applicable accredited/recognized procedure and scope.

A synthetic pass does not imply model validity; a laboratory result does not establish fleet service; a supplier claim is not an independent measurement. Promotion requires a new evaluation with the exact configuration and the correct physical unit of analysis.

### Energy boundaries
1. **Battery-terminal energy:** traction and all onboard loads drawn from the traction battery.
2. **Charger output / vehicle inlet:** energy delivered from EVSE to vehicle.
3. **AC site-meter import:** grid energy including EVSE and conversion losses, and possibly site auxiliaries.
4. **Fuel input:** liquid fuel measured at tank or dispenser, with heating-value basis declared.
5. **Well-to-wheel / lifecycle:** upstream generation, refining, production and end-of-life models with versioned factors.

Never add AC site-meter energy to battery-terminal energy or compare charger-input kWh with battery-terminal kWh as if they were the same measurement. For ICE comparisons, compare service cost and lifecycle impact at matching boundaries; do not pretend tank chemical energy and battery-terminal energy are identical useful-work measures.

### Cargo body energy channels
The battery-side mission energy upper bound must account for six independent channels:
- traction;
- cabin HVAC;
- cargo thermal/refrigeration;
- liftgate/PTO/hydraulic;
- body auxiliary;
- standby.

Missing channels are not zero. Each channel has its own evidence reference and uncertainty/upper-bound basis. Metering and calibration uncertainty must be propagated into the mission upper bound.

## 3. Mission and configuration identity

Every cohort and mission binds:
- vehicle serial / identifier, platform, exact variant and software/firmware revision;
- battery pack identity, chemistry, capacity, age/health evidence and BMS version;
- body/converter serial, hardware revision and approved configuration digest;
- tyre size/type/pressure, wheel alignment and relevant maintenance state;
- route manifest digest, route direction, geometry/elevation source and road class;
- payload manifest and segment-level load states;
- occupants, trailer/towing state and all material options/equipment;
- departure SOC, battery/cabin/cargo temperature, ambient, wind, rain and HVAC settings;
- charging site, EVSE identity, power cap, tariff, queue and outage records;
- service commitment, delivery time windows, completion state, return SOC and downtime;
- instrument identity, calibration, time basis, clock alignment and data provenance.

Unknown required fields remain unknown. Do not impute values and promote the resulting output to a measured result.

## 4. Metrics

### 4.1 Service outcomes
- committed missions;
- completed on time;
- completed late;
- cancelled;
- unserved;
- unresolved;
- on-time cohort rate = completed-on-time / all committed missions.

All outcomes must sum exactly to the committed denominator. Cancelled, unserved, unresolved and failed missions cannot disappear from the denominator. This is a descriptive cohort rate; it is not a population reliability probability without a sampling design and dependence-aware uncertainty analysis.

### 4.2 Payload and route work

Record payload mass at every route segment. Because cargo is unloaded at stops, do **not** calculate payload-kilometres by multiplying initial payload by total route distance.

[
	ext{payload tonne-km} =
sum_{j=1}^{n}
left(rac{m_{	ext{cargo},j}}{1000}ight)d_j
]

where (m_{	ext{cargo},j}) is the cargo mass carried on segment (j) in kg and (d_j) is segment distance in km.

Then report:
- battery-terminal kWh / 100 vehicle-km;
- battery-terminal kWh / payload tonne-km;
- cargo tonnes delivered / shift;
- successful stops / committed stops;
- cargo volume utilization by segment;
- payload delivered after completed body conversion;
- ZAR per on-time completed delivery and ZAR per payload tonne-km.

If segment load-state evidence is absent, payload tonne-km is unavailable, not approximated from the starting load.

### 4.3 Refrigerated and temperature-controlled service
Record cargo mass, thermal state, setpoint, allowable range, door events, ambient, humidity where relevant, defrost and refrigeration controller state. Report:
- energy per compliant tonne-hour;
- compliant cargo tonne-hours / committed cargo tonne-hours;
- time and degree-minutes outside the qualified temperature envelope;
- temperature uniformity and recovery after door openings;
- refrigeration and standby kWh separately.

Temperature non-compliance is a service failure, not merely an energy-efficiency penalty. Do not claim PCM/pre-cooling benefit unless it is measured against an otherwise matched body and duty.

### 4.4 Energy and reserve
Report:
- per-channel battery-terminal Wh;
- total vehicle battery-terminal Wh;
- arrival SOC and minimum SOC;
- reserve shortfall/violation count;
- predicted versus observed consumption error;
- upper-bound energy requirement and available trip energy.

A route is feasible only when a defensible upper bound on required energy is within the declared usable energy window after reserve. Average consumption alone is insufficient. The v0.1 kernel uses fixed-point basis points and caller-supplied conservative channel upper bounds; it does not estimate prediction uncertainty or calibrate a probabilistic range model.

### 4.5 Mass, axle and body
Report:
- as-built vehicle mass and finished conversion mass;
- occupants/options/equipment and actual cargo payload separately;
- GVM margin;
- front and rear axle loads and margins;
- individual tyre/wheel limits;
- CG height and longitudinal/lateral position;
- body mount loads, frame, suspension and brake limits;
- load state and evidence tier per mass ledger entry.

GVM compliance does not imply axle, tyre, braking, handling or structural compliance. Every hard limit is separate.

### 4.6 Cost
Report a declared cost scope and currency, itemized at least into energy, demand charges, labour, maintenance, tyres, insurance, downtime, financing, depreciation, infrastructure, battery replacement and residual value where relevant.

The scorecard retains exact numerator and denominator:
[
C_{	ext{on-time delivery}} =
rac{	ext{total declared cohort cost}}
{	ext{completed on-time missions}}
]

The denominator is zero when no missions complete on time; the ratio is then unavailable. If the scope omits lifecycle categories, label it operational or partial-scope cost, not total cost of ownership. Cost comparisons must use the same currency, period, utilization and allocation boundary, or publish separate comparisons.

## 5. Baseline tournament

Every candidate receives the identical frozen mission, vehicle constraints, information availability and data quality. Include:

1. Matched incumbent ICE vehicle and current fleet operating policy.
2. Matched production BEV and published/observed operating policy.
3. Rule-based route energy estimator.
4. Unmanaged / first-come-first-served depot charging.
5. Earliest-departure-first or deadline-aware charging.
6. Constrained optimization under the same information.
7. Rolling-horizon / model-predictive control with realistic forecast error.
8. Robust or distributionally robust scheduling only with a declared ambiguity set and probability evidence.
9. Perfect-information / clairvoyant oracle as an upper bound only, never as a deployable baseline.
10. Candidate vehicle and operating policy.

Use two separate contests:
- **vehicle contest:** identical route, load, body function, driver policy, speed policy and measurement boundary;
- **fleet-system contest:** identical service commitments, depot connection, tariff, charger availability and resource budget.

Do not compare an N1 finished van against an unfinished chassis-cab; do not compare a parcel cycle with a long-haul cycle; do not use nominal WLTP range as a measured loaded-route result.

## 6. External benchmark sources and applicability

- NLR DriveCAT provides certification and real-world commercial vehicle cycles, including parcel delivery and neighborhood refuse operations. Use it for reproducible external cycle references and simulation screening, not as South African fleet ground truth: https://www.nlr.gov/transportation/drive-cycle-tool
- NLR Fleet DNA documents real commercial operation; its published delivery-van subset includes 974 driving days from 94 US delivery vans. Use the source population and vocation labels in every report; do not treat the subset as local calibration: https://www.nlr.gov/transportation/fleettest-fleet-dna
- SAE J1634_202604 was revised 13 April 2026 and explicitly scopes to light-duty BEVs using its specified test procedures. It is useful for applicable LDV comparisons; it is not a general N1/N2 payload-duty qualification procedure: https://saemobilus.sae.org/standards/j1634_202604-battery-electric-vehicle-energy-consumption-range-test-procedure
- ISO 15118-20:2022/Amd 1:2026, published July 2026, adds AC DER service, MCS service and improved security concepts. Treat protocol conformance and physical bidirectional-power qualification as separate gates: https://www.iso.org/standard/87920.html
- Battery disassembly research identifies cover removal, cooling-system removal, module housing and cell connector separation as important disassembly design factors: https://www.tandfonline.com/doi/full/10.1080/19397038.2025.2504388
- A 2026 perspective describes structural integration trade-offs across energy density, crash safety, repair access and recovery. Do not assume structural integration is a universal improvement: https://www.nature.com/articles/s44359-026-00185-y

## 7. Experimental protocol

### Matched physical comparison
- Freeze the primary outcome and minimum practically meaningful improvement before testing.
- Use matched route-day blocks and randomized/counterbalanced vehicle order where practical.
- Match delivered cargo, payload distribution, stop sequence, delivery windows, road/weather conditions, driver policy, tyre condition and body thermal requirements.
- Calibrate all energy, mass, SOC and temperature instruments and record uncertainty.
- Preserve failed, late, cancelled and indeterminate missions.
- Use vehicle-day / route-day as the statistical unit where telemetry points are correlated; do not treat thousands of CAN frames as independent samples.
- Use paired confidence intervals or an appropriate cluster-aware method; report sample size and the independent unit.
- Hold out entire vehicle, pack, body, route or depot identities for predictive model evaluation; prohibit overlapping event windows and near-duplicate missions across splits.
- Publish every scenario result, adverse case and uncertainty interval.

### Promotion ladder
1. Typed schema and arithmetic reference.
2. Synthetic known-answer fixture and adversarial tests.
3. Modelled source cycles and independently reproduced baselines.
4. Laboratory battery, thermal, charger and body-component tests.
5. Instrumented prototype route tests.
6. Matched multi-vehicle fleet pilot.
7. Independently reviewed production-representative evidence and applicable regulatory approval.

## 8. Adversarial controls

Reject or mark infeasible/indeterminate where:
- payload total passes but an axle or tyre limit fails;
- finished body mass is missing;
- payload is multiplied by total route distance despite unload events;
- auxiliary energy is omitted or double counted;
- AC site-meter energy is relabelled battery-terminal Wh;
- reserve is crossed before final delivery;
- cargo temperature exceeds its required envelope;
- a route, vehicle, body or firmware identity differs from the evaluated configuration;
- a meter resets, clock shifts or calibration expires;
- committed but failed/cancelled/unserved missions disappear from the denominator;
- model confidence increases under an out-of-distribution route, body, vehicle or climate;
- the test set informed threshold or policy selection;
- synthetic or supplier-declared inputs are described as physical fleet evidence;
- an optimizer returns a hard-limit violation with a favorable weighted score.

## 9. Target ladder — proposed, not achieved

### Software and evaluation targets
- 100% exact agreement with independent arithmetic oracles on bounded fixtures.
- 100% detection of all authored hard-constraint negative controls.
- Zero false-feasible outputs on the frozen adversarial suite.
- 100/100 input-order permutations produce identical canonical results.
- All energy channels, configuration identities, evidence tiers and denominators present.
- No floating-point arithmetic for mass, energy, service counts or cost ratios in the v0.1 evaluator.

### Physical and commercial hypotheses
- Investigate at least 10% lower battery-terminal energy per payload tonne-km against a matched BEV reference.
- Investigate at least 10% lower cost per on-time delivery against a matched incumbent fleet.
- Establish the baseline distribution and measurement uncertainty before treating either threshold as a pass/fail claim.
- No superiority claim unless the pre-registered matched-condition effect and uncertainty support it, all safety constraints remain satisfied, and failed missions remain in the denominator.

These are hypotheses and stretch targets; actual achievable performance is unknown until prototype and fleet evidence exist.

## 10. v0.1 executable scope and limitations

The v0.1 JSON input is one exact vehicle/body/battery/software/tyre configuration and one route/load archetype, with aggregate service outcomes and aggregate cost for a homogeneous cohort following that same mission contract. The mass/energy envelope is for the declared reference route; service counts and costs are cohort summaries. It is not an individual event store and does not link each of the N cohort missions to a unique telemetry trace, payload manifest and energy ledger. Do not pool heterogeneous vehicles, bodies, routes, load patterns or tariff/cost scopes. For real fleet comparisons, create per-configuration/per-mission-cohort records and compose the evidence-bound forecasts and paired policy outcomes with #7240 and #7410. A future schema version should carry per-mission records or a verifiable event-ledger reference before supporting heterogeneous rollups.


The Rust crate `symtropy-ev-cargo-mission-bench` currently provides:
- strict JSON input with unknown-field rejection;
- canonical input ordering and SHA-256 digest;
- integer SOC energy-window calculation;
- six required energy channels with upper-bound Wh and evidence references;
- static signed point-mass GVM and front/rear axle calculations within declared overhang limits;
- exact cohort outcome accounting and descriptive on-time rate;
- exact cost cents / completed-on-time mission ratio;
- report digest and all actuation/road-use/homologation/field-validation authority flags false.

The synthetic LC-02 example is a known-answer arithmetic fixture only. v0.1 deliberately rejects point loads outside the wheelbase; it is not yet suitable for overhang-heavy bodies. It does not do structural FEA, dynamic axle load, suspension/brake analysis, thermal prediction, battery safety, homologation, range prediction, grid power flow or dispatch control. Those require separate modules and independent test oracles.

## 11. Ownership

- #7888: vehicle family architecture.
- #7892: LC-02 package, CAD and mass/axle study.
- #7941: cargo mission benchmark and service-economics protocol.
- #7946: qualified body-converter interface.
- #7947: South African conformity and industrialization pathway.
- #2164: general industry comparison protocol.
- #2139: depot capacity optimization.
- #7874/#7875: battery warnings and active diagnostic VOI.
