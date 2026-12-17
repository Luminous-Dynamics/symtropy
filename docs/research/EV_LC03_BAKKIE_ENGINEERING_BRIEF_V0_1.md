# LC-03 electric bakkie / utility — engineering brief v0.1

**Status:** concept requirements and architecture search; no released CAD or physical validation  
**Date:** 28 November 2026  
**Tracking:** #7954; family architecture #7888; competitor ledger #7953

## 1. Design intent

LC-03 is a purpose-designed South African utility vehicle, not an LC-02 van with a pickup bed. It must remain useful under real bed loads, trailer duty, high ambient temperatures, gravel roads and service-equipment installations.

The first design study has two separate missions:
- **LC-03A payload-first 4×2:** maximize useful finished payload, deck access, repairability and daily work at lowest whole-life cost.
- **LC-03B tow / rough-road derivative:** evaluate 4×2 and 4×4 alternatives for trailer mass, grade, thermal duty, traction and rough-road capability.

Do not assume one configuration can simultaneously maximize payload, tow rating, battery size, ground clearance and cost.

## 2. Local comparator set

### Geely Riddara RD6
Cars.co.za (23 September 2026) reports:
- Econ RWD: 63 kWh, 180 kW / 309 Nm, 1,115 kg payload, 2,500 kg braked tow;
- Econ AWD: 73 kWh, 280 kW / 485 Nm, 1,235 kg payload, 3,000 kg braked tow;
- Apex AWD: 1,030 kg payload, 3,000 kg braked tow;
- starting price from R611,900, with Apex from R781,900.

Geely's official Riddara announcement confirms the local right-hand-drive RD6 / RD6 ECON launch in September 2026. Exact local derivative, GVM, axle ratings and CoC must be acquired before this becomes a test baseline.

### MAXUS eTerron 9
Current South African MAXUS page lists:
- 102.2 kWh;
- 430 km WLTP combined;
- 620 kg payload;
- 3,500 kg braked towing / 750 kg unbraked;
- 4WD;
- 20–80% DC in 42 minutes at 115 kW.

This is a tow-oriented and higher-energy comparator, not a one-tonne payload benchmark.

Sources and qualifications are tracked in #7953. Published specifications are not matched physical tests. Riddara's unibody architecture is not interchangeable with ladder-frame load/fatigue assumptions.

## 3. Architecture hypotheses

Retain a conventional, serviceable mechanical steering/braking and suspension baseline. Study:
1. ladder-frame architecture;
2. reinforced unibody;
3. modular frame with replaceable load-bearing substructures.

Structural battery integration is not a first-generation assumption. A boundary may be removed only when its mechanical, crash, thermal, electrical, sensing, service and recovery functions are reassigned and independently demonstrated.

### Initial package variables
- Wheelbase, track, front/rear overhang, deck length/width/height.
- Cab configuration: single-cab and double-cab as separate mass budgets.
- Axle layout: rear drive baseline; front drive only in a later 4×4 candidate.
- Pack options: 63–73 kWh reference window, with lower/higher alternatives only if mission economics justify them.
- Ride height, ground clearance, approach/departure angles and battery protection.
- Suspension type, travel, bump/rebound limits, tyre/wheel, brake and hub ratings.
- Towbar geometry, hitch point, permissible tow-ball download and trailer electrical/control interface.
- Deck/tie-down system, service body, canopy and dropside mounting interface.

These are search variables, not frozen design specifications.

## 4. Mission variants

### LC-03A — payload-first 4×2
- Concept finished rated-payload target ≥1,100 kg, subject to GVM, each axle, each tyre/wheel, braking, frame, suspension and CG.
- Payload must be after occupants, standard equipment, battery, body, accessories and service hardware.
- Concentrated and asymmetric deck loads must be qualified.
- Prioritize low loading height, bed usability, tool/service fit-out, spare parts and low energy per payload tonne-km.

### LC-03B — tow / rough-road
- Initial braked towing study 2.5–3.0 t; 3.5 t is a research stretch only if GTM, braking, towbar, battery thermal and regulatory evidence support it.
- Evaluate payload and trailer mass simultaneously, not as separate maximums.
- Include tow-ball download and its effect on axle loads and available payload.
- Test sustained grade, repeated launch, low-speed high torque, regenerative braking with trailer, brake fade and thermal derating.
- Compare 4×2 and 4×4 added motor, inverter, half-shaft, cooling and pack mass against the useful traction gain.

## 5. Parametric mass / CG / load model

Each configuration must include a mass ledger with evidence class and source for:
- base cab/chassis, pack, motor/inverters, cooling, fluids, glazing, seats, harnesses and body;
- occupants, canopy, towbar, spare/tooling, service equipment and options;
- payload by bed segment and load position.

Compute:
- GVM and gross train mass where applicable;
- front/rear and left/right axle loads;
- individual wheel/tyre and rim limits;
- longitudinal/lateral/vertical CG;
- tow-ball download and trailer coupling forces;
- structural mount, frame, suspension and brake margins.

Do not equate total GVM compliance with safe handling or axle compliance. Static point-mass equilibrium is an initial screen only; dynamic load transfer, lateral wheel loads, fatigue, crash, braking and suspension response require dedicated models and physical validation.

## 6. Test matrix

- Empty, cab/occupants only, full payload, asymmetric payload and payload concentrated at rear/front.
- Payload plus tow-ball download and trailer mass.
- Brake and emergency manoeuvre with each declared load state.
- Hill start and sustained grade at high ambient.
- Repeated low-speed high-torque work and thermal recovery.
- Gravel/corrugation, pothole, articulation, dust, water ingress, underbody impact and corrosion.
- Battery thermal limits, charge derating, reserve and energy forecast.
- Service-body / canopy / dropside interface, removal, repair and post-service inspection.

## 7. Benchmark metrics

- Finished payload and cargo/deck geometry.
- ZAR per payload tonne-km and ZAR per completed job.
- Battery-terminal Wh per payload tonne-km, with actual segment payload.
- Simultaneous bed payload + trailer capability, tow-ball download, GTM and axle margin.
- Grade speed, thermal derating, energy and reserve.
- Braking, handling, trailer stability and tyre thermal duty.
- Gravel/corrugation durability, ingress and corrosion.
- Repair time, uptime, local parts availability and body conversion time.
- Manufacturing cost, unique part count, local supplier capability and circularity.

Compare the RD6, eTerron 9 and matched incumbent ICE bakkies under identical route, tyre, payload distribution, trailer, driver policy, climate, body and measurement boundary.

## 8. Negative controls

- Headline payload over GVM, axle or tyre limit.
- Tow rating reported without GTM and tow-ball download.
- Battery option / cab / accessory changes without reweighing.
- Unladen range used as loaded/towing range.
- 4×4 peak torque used as proof of sustained grade capability.
- Thermal derating hidden by a short acceleration run.
- Unibody and ladder-frame data pooled without structural/duty stratification.
- Simulated structural pass promoted without material/joint/fixture evidence.
- Failed runs, wheel lift, brake fade or instability removed from denominator.

## 9. Promotion gates

- Exact per-variant GVM, axle, tyre, wheel, brake, suspension and tow envelope.
- Complete as-built mass and CG records for each cab, pack, body and option set.
- 100% detection of authored hard-limit negative controls.
- Matched physical load / tow / grade / rough-road tests before any capability claim.
- A 4×4 derivative only proceeds if a measured work-per-cost frontier justifies the additional hardware.
- South African vehicle classification and approval route confirmed before public-road use.

## 10. Claim ceiling

This is an engineering design brief and comparator-matched research plan. No LC-03 CAD release, validated payload, towing, durability, off-road capability, road approval or field superiority is claimed.
