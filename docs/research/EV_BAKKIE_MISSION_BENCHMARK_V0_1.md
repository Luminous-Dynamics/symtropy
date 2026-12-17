# Electric bakkie mission benchmark v0.1

**Programme:** Luminous Dynamics EV family / LC-03  
**Status:** benchmark protocol proposal; no vehicle data or independent competitor test has been collected  
**Date:** 18 December 2026  
**Tracking:** #8206; related EV duty / charging research: #2201, #2205, #6226, #6321

## 1. Purpose

This protocol defines how LC-03 should be compared with electric and combustion utility vehicles in a way that is useful to an operator and defensible to an engineer. It does not replace the existing NLR depot-source replay or fleet charging benchmarks. It adds the vehicle-level measurement layer those programmes need: loaded route energy, axle/payload feasibility, trailer demand, work-body loads, thermal limits, charging windows, repair time and productive service output.

The core comparison is not “km per charge.” It is:

**Can this exact vehicle configuration complete this exact work mission, with this payload and trailer, in this environment and time window, while retaining its required reserve and costing less per unit of useful work?**

## 2. Evidence classes and comparability

Every value must be marked as one of:
- `homologated_specification`: certified/configuration-specific legal value;
- `manufacturer_claim`: published but not independently reproduced;
- `independent_test`: externally witnessed measurement with calibration and raw data;
- `fleet_field_measurement`: in-service telemetry with an identified fleet and sampling boundary;
- `simulation_output`: model result with model/version/input digest;
- `derived_estimate`: calculation from named inputs and formula;
- `synthetic_fixture`: test-only data.

Do not treat these classes as interchangeable. Every benchmark point must include source/claim owner, publication or measurement date, vehicle trim and body, local market, test cycle, units, denominator, boundary, exclusions, configuration digest and limitations.

Current public anchor set (as of 18 December 2026):
- Geely Riddara RD6 4×4: official 16 September 2026 release confirms RHD RD6 and RD6 ECON launch in South Africa; for RD6 4×4 it states up to 1,030 kg payload, up to 3,000 kg towing and 315 kW / 595 Nm. The release does not state exact local-trim pack capacity or matched range. https://www.riddara.com/newsroom/20260916
- MAXUS eTerron 9: South African product page lists 102.2 kWh, 430 km WLTP combined, 620 kg maximum payload, 3,500 kg braked towing and 26.7 kWh/100 km WLTC combined. These are OEM figures, not an LC-03 matched test. https://maxus.co.za/eterron9/
- Tembo KOVA launch release dated 13 November 2026 claims 88 kWh CATL LFP, up to 1,200 kg payload, 3,000 kg towing, 3,520 kg GVM, 6,520 kg GCM and 2,180 kg kerb weight. It quotes up to 460 km WLTP / 510 km CLTC and approx. 45 min DC 20–80%. Preserve cycle / “up to” qualifiers; initial availability markets listed are Australia, New Zealand, Philippines and Nepal, not South Africa. https://temboelv.com/news/tembo-launches-kova-4wd-electric-pickup-truck
- Tata Intra EV brochure lists 28.2 kWh LFP, 1,750 kg payload and 125–140 km stated real-world range alongside 211 km ARAI-certified range. This is an adjacent compact commercial truck, not a direct double-cab pickup comparison. https://smalltrucks.tatamotors.com/assets/smalltrucks/files/2026-04/Intra%20EV%20-%20Product%20Brochure_0.pdf

### 2.1 Standardized cycles versus productive mission tests

Use the legally applicable type-approval procedure for the vehicle's actual class and destination market. For applicable light-duty BEV laboratory testing, the revised SAE J1634_202604 procedure (revised 13 April 2026) provides a uniform energy-consumption/range method based on urban UDDS and highway HFEDS, with additional five-cycle guidance for US06, SC03 and cold FTP conditions: https://saemobilus.sae.org/standards/j1634_202604-battery-electric-vehicle-energy-consumption-range-test-procedure

Treat that as a standardized laboratory reference, not a substitute for a loaded commercial mission. Its stated scope is light-duty BEVs and the named US cycles; it does not by itself qualify a South African bakkie's payload, axle/GCM, towing, gravel durability, cargo refrigeration, constrained depot operation or mission reserve. Retain WLTP/CLTC/ARAI cycle labels and never convert one cycle into another using an assumed multiplier. Run the applicable legal/certification process separately from the matched fleet route benchmark.

Combustion baselines must be the closest body, axle, cab and intended duty match that can be procured and weighed. Do not compare the electric double cab to a diesel single cab or compare claimed fuel economy with independently measured EV energy.

## 3. Unit of analysis: one mission record

A mission is a versioned record containing:
- vehicle identity, trim/body variant and immutable configuration digest;
- pack identity, nominal/usable energy, SOH, firmware, BMS calibration and pack temperature;
- route geometry, distance, elevation, speed profile, surface class, stops, traffic and timestamp;
- measured vehicle tare, occupants, cargo mass/volume/centre of gravity and axle loads;
- trailer identity, mass, frontal area, tyres, coupling download and brake state;
- ambient temperature, wind, precipitation and HVAC state;
- start/end SOC, battery-terminal energy, auxiliary domains and charging events;
- tyre model/size/pressure, wheel alignment and brake state;
- driver/policy version, route changes, safety events and recovery/abandonment;
- raw-data locations/digests, meter calibration, clock alignment, missing intervals and quality verdict.

A record missing payload, SOC, calibration, configuration or route identity may be useful diagnostically, but it cannot be admitted as a fully comparable benchmark result.

## 4. Measurement boundaries and formulas

Use separate meters/ledgers for traction pack energy, body/work-equipment energy, cabin HVAC/low-voltage auxiliaries, trailer energy and wall-side charging energy. Never sum unlike boundaries without labeling the conversion.

For distance (d) in km and battery-terminal traction energy (E_t) in kWh:

`e_vehicle = E_t / d` in kWh/vehicle-km.

For payload mass (m_p) in tonnes:

`e_payload = E_t / (m_p × d)` in kWh/payload-tonne-km.

For a defined moving gross mass (m_g) in tonnes (vehicle + payload + trailer mass included according to a declared boundary):

`e_gross = E_t / (m_g × d)` in kWh/gross-tonne-km.

For useful delivered payload over an operating period:

`throughput = Σ(delivered_payload_tonnes × completed_distance_km)` in tonne-km.

Report both vehicle-km and tonne-km metrics. A lightly loaded vehicle can look efficient per vehicle-km while being unproductive per tonne-km; a heavy payload can improve the tonne-km denominator while increasing absolute energy and wear. Neither ratio is sufficient on its own.

Report wall-to-wheel energy separately:
- battery-terminal kWh;
- charger output kWh;
- grid-meter kWh (including charger and thermal-management losses);
- depot peak kW and time-of-use window.

For charging, publish the full SOC/time/power/temperature curve, net energy delivered, average power across the declared SOC window, taper onset, derating and charger identity. Peak DC power alone is not a charging-performance metric.

## 5. Mission feasibility and reserve

For each route, predict a distribution of total energy demand, not a single point estimate. It must include route, speed, grade, mass, trailer drag, wind, temperature, tyre condition, HVAC/work loads, battery SOH/SOC/temperature and regenerative-braking limits.

A candidate mission is feasible only if the declared conservative energy quantile plus non-traction loads and uncertainty allowance fits within the energy available above the required destination reserve. A suggested initial assurance convention is a one-sided 95% energy-demand bound; the project must validate its calibration and may choose a stricter bound for safety-critical duty.

Required reporting:
- median predicted energy and 50/90/95th percentile demand;
- observed energy and prediction residual;
- empirical coverage of the one-sided bound;
- false-feasible cases (predicted feasible but observed reserve violated);
- false-infeasible cases (conservative abstention despite observed feasibility);
- route completion, unplanned charging, rescue/recovery and delay;
- reserve at destination and the minimum reserve on route.

The benchmark objective is not to minimize abstention. It is to minimize avoidable false-infeasible decisions while keeping false-feasible decisions at zero in the deterministic safety/negative-control suite and within the pre-registered operational risk tolerance in field validation.

## 6. Matched physical test design

### 6.1 Load and coupling states

For each homologated configuration:
1. tare / minimum operational load;
2. 50% rated payload, distributed and measured;
3. GVM payload, within front/rear axle and tyre limits;
4. approved trailer at 0%, 50% and maximum rated trailer mass, tested as separate combinations;
5. maximum payload + maximum trailer only if the certified GCM and axle constraints permit that exact combination.

Record occupants and accessories in every state. Use ballast with a documented mass and centre-of-gravity placement. Verify axle loads on calibrated scales before and after each run series.

### 6.2 Route families

At minimum:
- urban stop-start delivery with repeated accelerations and stops;
- mixed suburban / peri-urban route;
- sustained highway route at pre-registered speed bands;
- long climb and descent with regenerative energy measured;
- gravel and corrugated-road route;
- towing route with measured trailer frontal area and coupling load;
- hot-soak / high ambient HVAC and drivetrain cooling route;
- depot constrained-charge scenario with scheduled departures, outages and charger contention.

Route profiles must be recorded and versioned. “Urban,” “rural” or “highway” without a measured speed/grade/surface distribution is not a reproducible cycle.

### 6.3 Repeatability and statistics

- Pre-register route, mass, SOC window, tyre, software, weather limits, driver procedure, meter boundary and exclusion rules.
- Use paired or randomized run order across candidate and reference vehicles to reduce weather/traffic bias.
- Start with at least 10 valid paired repetitions per high-priority comparison cell; increase sample size based on observed variance and a pre-registered power / confidence analysis.
- Preserve every attempted run, including aborted, failed, low-SOC and invalid runs. Exclusions require a reason and remain in the ledger.
- Report mean, median, spread and confidence intervals; show raw distributions, not only aggregate averages.
- Hold out entire routes, vehicles or time periods for model evaluation. Randomly splitting samples from the same trip across train and test creates leakage.

## 7. Required scorecard

### Vehicle work output
- homologated payload, payload fraction of GVM, tray usable volume and tie-down rating;
- measured front/rear axle margin and CG envelope;
- completed payload-tonne-km per vehicle-day and per productive vehicle-hour;
- mission completion rate at required reserve;
- energy per vehicle-km and payload-tonne-km;
- towing throughput and energy under the declared GCM.

### Energy and infrastructure
- battery-terminal kWh and wall-meter kWh, separately;
- kWh/100 km by load, route, ambient and trailer;
- full charge curve, average charge power, taper and preconditioning energy;
- charger occupancy, queue p50/p95, depot peak kW and missed departures;
- unplanned charge events and reserve shortfalls.

### Reliability, service and lifecycle
- dispatch availability and productive availability;
- unscheduled downtime per 1,000 vehicle-hours;
- diagnostic time, fault-isolation time, repair time and parts waiting time;
- battery pack removal/replacement and module repair time;
- repeat fault rate, warranty event rate and degradation distribution;
- lifecycle cost per payload-tonne-km and per productive vehicle-hour.

### Economics
Include purchase/finance/depreciation, pack and charger capital, grid connection, fixed demand charges, tariff/time-of-use, diesel/fuel, tyres, routine service, repairs, insurance, taxes, incentives only if eligibility is proven, downtime, residual value and end-of-life handling. Present both nominal cash-flow and discounted TCO. Use actual South African tariff schedules and fleet duty where the local claim is being made.

## 8. Initial acceptance targets (programme targets, not results)

These are proposed test objectives. They must be frozen after a baseline shakedown and may be revised only with a recorded rationale—not retrofitted to make a result look successful.

| Dimension | Initial target / gate |
|---|---|
| Provenance | 100% of admitted runs carry vehicle, pack, route, calibration, software and data digests |
| Hard physical constraints | 100% of scored runs within GVM, GCM, axle, tyre and certified trailer limits |
| Energy prediction | Median absolute percentage error ≤8%; 95th percentile ≤15% on held-out routes, after sufficient validation data exists |
| Reserve assurance | One-sided 95% demand bound achieves its declared empirical coverage; zero false-feasible outcomes in deterministic hard-negative tests |
| Benchmark reproducibility | Same frozen inputs + model digest produce identical canonical report/digest |
| Mission utility | Report completed payload-tonne-km and productive vehicle-hours; do not reward empty mileage or failed missions |
| Repairability | Every service operation has a timed, repeatable procedure and recorded tools/parts/safety steps |
| TCO | Fully bounded cost/tonne-km and cost/productive-hour with sensitivity to electricity tariff, fuel, utilization, residual and downtime |

Do not report a target as achieved until the required sample count, confidence interval, held-out evaluation and independent review exist.

## 9. Industry comparison and SOTA discipline

Use three distinct comparison layers:

1. **Published-specification frontier:** current OEM claims, homologation figures and named laboratory cycle. Useful for selecting design targets, not proof of superiority.
2. **Matched-instrumented frontier:** competitors tested on the same routes, payloads, trailers, weather bands, tyres, SOC windows and meters. This is the only fair physical comparison.
3. **Operator-economics frontier:** cost and service output under a named fleet's real tariffs, routes, utilization, charger constraints and maintenance practices.

For Luminous to exceed the industry frontier, it must show improvements on a Pareto set: equal or better payload and mission completion, lower measured energy per tonne-km, faster energy restoration during real depot windows, higher availability, shorter repair time, lower lifecycle cost and at least equivalent safety/operating constraints.

Do not collapse these into a weighted marketing score. Safety, homologation, mass, braking, reserve and GCM are non-compensatory hard gates. Among feasible vehicles, show the Pareto frontier and the operator-specific preferred point.

## 10. Integration with Symtropy / Luminous evidence systems

- **Symtropy:** deterministic route/duty simulation, vehicle-energy accounting, charging/fleet replay, uncertainty sweeps and reproducible benchmark reports.
- **Symthaea:** route/energy prediction and active diagnostic suggestions only after calibration against held-out measurements; no self-authorization for dispatch or safety actions.
- **Mycelix:** identity, custody, signed maintenance events, source provenance and policy authority.
- **Sol Atlas:** versioned routes, terrain, road and site context with source and uncertainty.
- **Platform:** hard mutation/dispatch/charging constraints and reconciled execution receipts.

Evidence chain: configuration → route and load declaration → calibrated observation → independent calculation → mission verdict → fleet action proposal → separate authorization → execution receipt → reconciliation.

Simulation is not measurement; manufacturer claims are not independent tests; a green CI run is not a physical test.

## 11. Claim ceiling and next work

This protocol does not establish any vehicle result or competitor ranking. The immediate next tasks are:
1. add a common mission-record schema and deterministic admission validator to the existing EV evidence tools;
2. create source-bound comparator manifests for eTerron 9, KOVA and Intra EV;
3. link audited NLR depot profiles to mission timing and charger schedules without treating modeled profiles as measured data;
4. define the LC-03-W and LC-03-X mass budgets and axle envelopes;
5. build an instrumented mule only after simulated constraints and supplier mass data close;
6. preregister matched physical tests and publish both successful and failed mission records.
