# LC-03 Bakkie / Utility — engineering design brief v0.1

**Programme:** Luminous Dynamics modular EV family  
**Status:** concept engineering brief; no released CAD, homologation, prototype or validated performance  
**Date:** 18 December 2026  
**Tracking:** #8206; platform-family architecture #7888 / draft PR #7889

## 1. Design thesis

LC-03 should be engineered as a **work instrument with a measurable mission envelope**, not as a passenger SUV with a tray and a large battery. Its success metric is productive payload delivered per rand, per kWh, per vehicle-hour and per service hour, while retaining the safety, towing and terrain capability that makes a bakkie useful.

Do not force one configuration to maximize payload, range, towing, off-road performance and luxury simultaneously. Those objectives compete through battery mass, dual-motor mass, suspension, tyres, body mass, cooling, frontal area and homologated gross combination mass.

Develop two intentionally distinct derivatives on the LCP functional architecture:

- **LC-03-W (Work):** rear-drive 4×2, single-cab first and double-cab second; payload-, uptime- and cost-first; smaller battery option chosen from audited fleet routes.
- **LC-03-X (Utility):** dual-motor 4×4 double-cab; higher ground clearance, thermal headroom and towing/off-road capability; lower payload is acceptable only when published clearly and justified by the mission.

The commonality target is battery enclosure family, charging and HV safety, low-voltage architecture, diagnostic and data contracts, thermal-control interfaces, drive-unit supplier family where justified, body/tray mounting datums, telematics and service tooling. The front axle, suspension, frame reinforcements, brakes, gearing, tyres and cooling package may differ when the load cases demand it.

## 2. Market baseline: what must be beaten

All values below are **manufacturer-published claims/specifications**, not independent road-test results. Do not compare WLTP to CLTC, WLTP to WLTC, rated payload to measured payload, or a single-cab truck to a double-cab pickup without stating the configuration.

| Vehicle / evidence class | Battery | Published range / consumption | Published payload | Towing | Relevance |
|---|---:|---:|---:|---:|---|
| Geely Riddara Apex RD6 4×4, Geely South Africa product page | 73 kWh | 424 km NEDC | Up to 1,030 kg | Up to 3,000 kg | Direct local RHD double-cab benchmark; page lists 315 kW / 595 Nm. Other local trims: Econ 4WD 73 kWh / 390 km NEDC; Econ 2WD 63 kWh / 369 km NEDC |
| MAXUS eTerron 9, South Africa OEM page | 102.2 kWh | 430 km WLTP combined; 26.7 kWh/100 km WLTC combined | 620 kg | 3,500 kg braked | Direct local 4×4 double-cab benchmark |
| Tembo KOVA, launch release 13 Nov 2026 | 88 kWh CATL LFP; 2,180 kg kerb; 3,520 kg GVM / 6,520 kg GCM | Up to 460 km WLTP; 510 km CLTC; 20–80% DC approx. 45 min | Up to 1,200 kg; manufacturer notes payload is reduced by occupants, options and tow-ball download | Up to 3,000 kg braked | Strong direct technical benchmark, but launch markets exclude South Africa; local homologation/availability unestablished |
| Tata Intra EV, OEM brochure | 28.2 kWh LFP | 211 km ARAI certified; 125–140 km stated real-world range | 1,750 kg | Market/configuration dependent; not treated as a direct pickup comparison | Adjacent payload-first compact commercial truck benchmark |

Sources:
- MAXUS South Africa, eTerron 9 product specification: https://maxus.co.za/eterron9/
- MAXUS global eTerron 9 technical specification: https://en.saicmaxus.com/car/eterron9.shtml
- Tembo, KOVA launch release, 13 November 2026: https://temboelv.com/news/tembo-launches-kova-4wd-electric-pickup-truck
- Tata Motors, Intra EV product brochure (April 2026): https://smalltrucks.tatamotors.com/assets/smalltrucks/files/2026-04/Intra%20EV%20-%20Product%20Brochure_0.pdf

### 2.1 Competitive interpretation

The Riddara RD6 makes the payload-first challenge immediate in South Africa. Geely South Africa's current product page lists the Apex RD6 4WD at 73 kWh, 424 km NEDC, up to 1,030 kg payload and 3 t towing; it lists Econ 4WD at 73 kWh / 390 km NEDC and Econ 2WD at 63 kWh / 369 km NEDC. The official September 2026 global launch release states the RD6 4×4's 315 kW / 595 Nm. NEDC is not directly comparable with the eTerron 9's WLTP figure or KOVA's WLTP/CLTC claims, and no matched field efficiency result is claimed. The eTerron 9 offers a different local trade: 620 kg stated payload with 3.5 t braked towing and a 102.2 kWh pack. The KOVA is a strong external comparator at 1,200 kg claimed payload and 88 kWh LFP; its detailed release gives 3,520 kg GVM, 6,520 kg GCM, 2,180 kg kerb weight and roughly 45 min DC 20–80%, but its initial availability markets are Australia, New Zealand, Philippines and Nepal, not South Africa. Tata's Intra EV remains an adjacent payload-first commercial truck, not a direct pickup comparator.

Therefore LC-03 must not set 800–1,000 kg as its only ambition. That is insufficient as a stretch target against the published KOVA claim. The design challenge is to match the payload benchmark in a useful work configuration while outperforming on a *matched, independently measured* set of route efficiency, mission completion, repairability, availability, depot charging and lifecycle cost.

A claimed payload-to-battery ratio is only a screening metric. For illustration, the local RD6 Apex gives 1,030 kg / 73 kWh ≈14.1 kg/kWh; KOVA gives 1,200 kg / 88 kWh ≈13.6 kg/kWh; eTerron 9 gives 620 kg / 102.2 kWh ≈6.1 kg/kWh from the cited OEM figures. These ratios do not account for occupants, options, body, axle limits, GCM, payload definition, pack usable energy, thermal reserve or test conditions; they are not a performance ranking or proof of energy efficiency. Use them only to identify candidate mass/packaging trade-offs.

## 3. First-pass product targets

All values in this section are **design targets / hypotheses**, not achieved specifications. Replace them with a full mass budget, supplier data, simulation and physical test results.

| Parameter | LC-03-W Work 4×2 | LC-03-X Utility 4×4 |
|---|---:|---:|
| Vehicle architecture | Rear e-axle, single motor | Front + rear e-drive or qualified dual-axle system |
| GVM design class | Up to 3,500 kg | Up to 3,500 kg |
| Battery concept | 70–85 kWh LFP candidate; route-sized | 80–95 kWh LFP candidate; route/tow/terrain-sized |
| Rated payload target | 1,250 kg single-cab design target; 1,350 kg stretch; double-cab separately mass-budgeted | 1,000 kg target; 1,100 kg stretch only if complete vehicle and axle mass allow |
| Kerb/tare mass ceiling at 3,500 kg GVM | ≤2,250 kg for 1,250 kg rated payload; ≤2,150 kg for 1,350 kg stretch, subject to tare definition and equipment | ≤2,500 kg for 1,000 kg rated payload; ≤2,400 kg for 1,100 kg stretch |
| Braked towing design target | 2,500–3,000 kg subject to GCM and thermal qualification | Up to 3,500 kg only with certified GCM, brakes, cooling and coupled validation |
| GCM study window | 6,000–6,500 kg | 6,500–7,000 kg study; certification decides |
| Mixed loaded route range | 180–230 km planning target | 170–220 km planning target |
| AC charging | 11 kW minimum target; 22 kW option only if fleet/site case supports it | Same |
| DC charging | 10–80% target ≤35 min under stated pack/charger conditions | Same; publish charge curve and thermal limits |
| Ground clearance | 200 mm target at declared reference mass | ≥220 mm target at declared reference mass |
| Approach / departure | Set by wheelbase and overhang; publish loaded values | ≥28° / ≥23° initial targets, then validate |
| Tray/load bed | Single-cab 1,800 mm class; double-cab ≥1,650 mm target; width and wheel-arch aperture frozen after payload packaging | Same, with certified tie-down and accessory envelope |

Payload targets apply only to the stated body/trim and are limited by GVM, front and rear axle ratings, tyre load index, occupants, accessories, drawbar download and local homologation definitions. A 3,500 kg trailer rating is not a promise that maximum payload and maximum trailer mass can be used together. GCM and each axle limit are hard constraints.

### 3.1 Mass-ledger gates

For every variant, calculate:

`GVM - homologated tare = available payload`

The mass ledger must identify, at minimum: body/cab/doors/glazing; pack and enclosure; motors/inverters/reduction gears; front and rear axle assemblies; springs/dampers; wheels/tyres; brakes; steering; cooling loop and coolant; HV/LV harnesses; chargers; seats/restraints; glazing; fluids; standard equipment; mandatory safety systems; spare wheel/tools; underbody protection; and every option/accessory.

Record front and rear axle loads at tare, driver + passengers, 50% payload and GVM. Then repeat with the approved trailer tongue/drawbar load. A vehicle-level payload figure without axle and tyre margins is not a valid design result.

Mass budget is a design driver, not something to fix at the end. The revised LC-03-W rated-payload target is 1,250 kg at 3,500 kg GVM, requiring a homologated tare no greater than 2,250 kg; the 1,350 kg stretch requires tare no greater than 2,150 kg. These are hard arithmetic ceilings before the local tare definition and actual equipment list are reconciled. If the battery, body or safety configuration breaks the constraint, the configuration must change or the payload claim must fall.

### 3.2 Rated payload is not net cargo payload

Use two separate quantities throughout all design and benchmark work:

- **Rated payload** = the applicable certified GVM minus the homologated tare, using the exact local type-approval definition.
- **Net mission cargo** = the mass of saleable/working cargo actually carried after accounting for crew, passengers, tools, removable equipment, options and any trailer vertical load that is not already included in the certified tare measurement.

Do not double-count an occupant or accessory that is already included in the declared tare method. Conversely, do not assume the payload rating is all cargo when the published tare excludes crew or mission equipment.

Illustrative arithmetic only: a vehicle with a 1,250 kg rated payload, 150 kg of two occupants and 50 kg of tools/options outside tare has 1,050 kg available for cargo before any trailer download or further mission equipment. To carry 1,200 kg of actual cargo with the same 200 kg crew/kit allowance, rated payload must be at least 1,400 kg; at 3,500 kg GVM that requires tare no greater than 2,100 kg.

Thus the LC-03-W product gate is **≥1,250 kg rated payload and ≥1,000 kg net mission cargo in the declared two-person work configuration**, with 1,350 kg rated payload / 1,150 kg net cargo as the next stretch, and 1,400 kg rated payload / 1,200 kg net cargo as a research stretch. For LC-03-X, the updated target is **≥1,100 kg rated payload and ≥900 kg net mission cargo** in its declared two-person utility configuration, with 1,200 kg rated payload / ≥1,000 kg net cargo as the stretch. These thresholds are designed to exceed the local RD6's 1,030 kg manufacturer-stated maximum payload claim while approaching the external KOVA's up-to-1,200 kg claim; the definitions are not yet proven comparable, so matched tare/occupant/option/axle measurement remains mandatory. Verify all numbers against the exact tare and homologation definition before using them in a public claim.

For competitor comparisons, preserve the OEM's published payload definition, trim and market. The Tembo KOVA launch release's “up to 1,200 kg” is a manufacturer claim; this brief does not assume whether its stated figure maps one-to-one to our two-person net-cargo mission. Matched scales, occupant/option accounting and axle measurements are required.

Payload-tonne-kilometres in the benchmark use the **actual segment cargo mass**, not the rated payload label. Crew and equipment are part of the mission mass budget, not delivered-cargo output.

## 4. Chassis, load path and packaging

1. Preserve a ladder-frame or equivalent repairable structural load path for work variants. Keep replaceable crossmembers, bolt-on tray mounts and serviceable front/rear crash structures where compatible with safety requirements.
2. Place the bolted battery enclosure within protected frame rails where possible. Do not use the pack as a primary frame member in v0.1. Underbody shielding must be replaceable and must not trap heat or prevent inspection.
3. Provide load-rated tray mounting points with published datum geometry, bolt grades, torque values, fatigue limits and body-builder instructions.
4. Design the cab-to-tray interface for single-cab and double-cab geometry without making one body variant carry unnecessary structure for the other.
5. Use a work-spec wheel/tyre diameter and load index. Avoid premium 20-inch wheels if they reduce tyre choice, serviceability, range or payload.
6. Design suspension for axle-load distribution and durability at GVM: rear leaf or equivalent commercial load-carrying architecture is the default study; progressive rates and anti-roll tuning must preserve stability both empty and loaded.
7. Model centre of gravity with high and asymmetric loads, including roof racks, canopies, toolboxes, water tanks and service bodies. Publish maximum roof load and allowable load-centre envelope only after validation.

## 5. Drivetrain, traction and thermal architecture

- LC-03-W: single rear motor sized from continuous gradeability, launch at GVM, highway reserve, towing and thermal duty—not peak acceleration.
- LC-03-X: dual-motor all-wheel drive only if real route evidence justifies its added mass, cost and failure modes. Provide independent axle torque control, stable degraded modes and explicit thermal derating behavior.
- Define continuous and peak motor/inverter power separately. Test sustained grade at GVM and approved trailer mass at high ambient temperature; a short peak-power figure is not a commercial rating.
- LFP is the base chemistry hypothesis for fleet cost, cycle life and thermal behavior; evaluate alternative chemistries only with supplier cell data, pack-level safety evidence, cold/fast-charge performance, repairability and full-life economics.
- Decide between 400 V and higher-voltage architecture using charger compatibility, conductor losses, component availability, isolation/service requirements and actual 10–80% charge energy. Do not select voltage from a marketing headline.
- Use independently controllable battery, motor/inverter, cabin and body cooling/heating loops where needed. Define safe derate and recovery behavior for hot soak, long grades, low SOC, towing and repeated high-load operation.
- Regenerative braking must be bounded by tyre adhesion, battery temperature/SOC and brake stability. Friction brakes must independently provide the required stopping and trailer-brake behavior.

## 6. Towing and work-body interfaces

The towing system is part of the energy and thermal model, not an accessory checkbox.

Required engineering outputs:
- GVM, GCM and axle-load matrix for no trailer, partial trailer and maximum approved trailer cases.
- Trailer class, coupling, vertical load, electrical connector, trailer-brake controller, breakaway and stability requirements.
- Trailer drag model using frontal area, speed, wind and trailer geometry; mass-only towing estimates are insufficient.
- Energy and thermal curves for 0%, 50% and maximum approved trailer mass on flat route and sustained grade.
- Predictive route range that includes trailer mass/drag and reports a conservative reserve; unknown trailer geometry must widen the uncertainty interval or make the route infeasible.
- Work-body power interface with separately metered 12/48 V and HV loads, isolation and emergency disconnect. Refrigeration, liftgate, compressor, inverter and PTO loads must not be hidden inside traction consumption.

## 7. South African duty and environmental envelope

The qualification route set must be built from actual intended fleet missions, not generic “urban” and “highway” labels. Collect route geometry, altitude, speed distribution, stops, payload, trailer, road surface, ambient, wind, charger access and driver behavior with source and timestamp provenance.

Initial test conditions to plan for:
- Gauteng / Highveld elevation and long grades;
- urban stop-start and high-speed N-road / freeway work;
- rural gravel, corrugation, potholes and road-edge transitions;
- hot soak, high ambient cooling demand and repeated high-load operation;
- wet-road traction, dust ingress and water exposure appropriate to the rated wading depth;
- depot charging during constrained overnight windows and interrupted grid supply.

Set rated wading depth, ingress protection, ground clearance, approach/departure/ramp angles, underbody impact resistance and corrosion requirements by intended use class. Do not copy a competitor's advertised wading depth without a corresponding Luminous sealing, water-ingress and post-exposure electrical test plan.

## 8. Mission energy model and reserve

For a mission, account separately for:
- traction energy at the battery terminals;
- cabin HVAC and low-voltage loads;
- body-converter and work-equipment energy;
- trailer auxiliaries;
- charging losses and depot/site energy.

Use a route-dependent model with vehicle mass, speed, grade, acceleration, rolling resistance, aerodynamic drag, tyre condition, wind, temperature, battery temperature/SOC, auxiliary power and regenerative-braking limits. Report a distribution or interval, not a single deterministic range.

The route planner may only label a mission feasible when the conservative energy bound remains above the required reserve after accounting for uncertainty and known charging constraints. Missing route, trailer or payload data must widen uncertainty or force abstention; it must not be silently filled with an optimistic default.

## 9. Physical and software qualification matrix

| Test family | Load states | Road / environment | Required outputs |
|---|---|---|---|
| Mass and axle | tare, driver/passengers, 50% payload, GVM | certified scales | tare, GVM, front/rear axle margin, CG estimate |
| Payload and fatigue | distributed, point, asymmetric, repeated load | proving ground / durability track | tray deflection, fastener movement, frame strain, permanent set |
| Urban energy | tare, 50%, GVM | matched stop-start route | kWh/100 km, Wh/km, reserve, temperature |
| Highway energy | tare, 50%, GVM | matched speed profile and wind record | kWh/100 km, thermal state, charge reserve |
| Grade / thermal | GVM; approved trailer cases | defined sustained and transient grades; high ambient | continuous power, temperatures, derate, brake recovery |
| Gravel / rough road | 50%, GVM | repeatable gravel/corrugation track | energy, wheel slip, pack/frame acceleration, damage/inspection |
| Towing | approved combinations only | flat + grade; matched trailer geometry | kWh/100 km, range interval, GCM/axle compliance, brake stability |
| Charging | cold/nominal/hot pack | calibrated AC/DC EVSE | full SOC-vs-time curve, kW, kWh, taper, thermal derate |
| Repairability | representative service faults | workshop procedure | fault isolation, pack removal, repair time, parts and tooling |
| Ingress/corrosion | declared rated configuration | dust/water/salt exposure selected to target markets | insulation, leakage, corrosion, connector/seal inspection |

## 10. Better-than-SOTA strategy

Do not claim a single scalar “beats SOTA.” Run a non-compensatory scorecard: safety/homologation and payload/axle/GCM constraints are hard gates; then compare Pareto frontiers across:

1. useful payload and load volume per vehicle and battery capital;
2. measured energy per vehicle-km and per payload-tonne-km;
3. successful mission distance at GVM and declared reserve;
4. payload + trailer throughput per vehicle-hour;
5. DC charge-curve energy restored during the fleet's actual depot window;
6. uptime, mean time to diagnose/repair and service-part availability;
7. battery and vehicle lifecycle cost per tonne-km / productive hour;
8. repairability, replaceable subassemblies and end-of-life recovery;
9. range-prediction calibration and safe abstention under missing/shifted data;
10. evidence completeness: every claim tied to configuration, calibration, route, raw data and an independent verifier.

The strongest differentiator is likely **mission assurance plus payload economics**: predict whether a specific loaded vehicle can complete a specific route, do so with a declared confidence bound, meter every energy domain, and provide a reproducible evidence receipt. This is more useful to a fleet than an unqualified range headline.

## 11. Claim ceiling and next gates

This brief defines a candidate product and qualification programme only. It does not establish CAD, crashworthiness, homologation, a finished-vehicle mass, certified payload, range, towing capacity, wading depth, battery life, manufacturing cost, South African local content, supplier availability or field performance.

Next engineering gates, in order:
1. freeze target body variants and local vehicle class / regulatory definitions;
2. build a bottom-up mass and axle budget for both 4×2 and 4×4;
3. select two candidate pack sizes and suppliers from real route energy + mass trade-offs;
4. parametric chassis/pack/tray package with load paths and service-removal access;
5. reproduce mission benchmark with existing audited depot/duty-cycle datasets;
6. simulate grade, towing, gravel, heat and charging with uncertainty;
7. only then build a mule and instrument the physical route tests.
