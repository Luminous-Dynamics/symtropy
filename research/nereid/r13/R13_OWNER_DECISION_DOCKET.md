# NEREID R1.3 — Owner decision docket

Status: OPEN. These are design-basis inputs, not values to be invented by optimization software.

## Priority 0 — required before geometry bounds are frozen

1. **Primary service branch**
   - Mode A yacht / residential (subject to applicable yacht-code scope and flag).
   - Mode B passenger ship (100 guest target; crew additional).
   - Expedition / science.
   - A platform-family strategy may preserve all three, but one branch must be the first engineering baseline. Mode A and Mode B retain separate contracts and regulatory evidence.

2. **Operating geography and first route ensemble**
   - Primary ocean basin(s), start/end regions and port network.
   - Seasonal operating windows and intended weather limits.
   - Required refuge/diversion spacing and support-port assumptions.
   - Route-season environmental data source and update policy.

3. **People and mission payload**
   - Passengers, crew, other persons and maximum total persons.
   - Crew complement, watchkeeping and safe-manning basis.
   - Tender, AUV/ROV, crane, laboratory and other mission payloads with masses, envelopes and handling needs.

4. **Service envelope**
   - Design speed, cruise speed and schedule tolerance.
   - Required range, endurance and resupply interval.
   - Occupancy profiles and residential service levels.
   - Comfort requirements by occupied space and operating condition.
   - Essential/discretionary load policy and reserve rules.

5. **Port and physical envelope**
   - Maximum LOA, beam, draft, air draft and displacement constraints derived from target ports.
   - Berth/channel depth, tidal access, turning, tug/pilotage and shore-power assumptions.
   - Repair, dry-dock, lifting and spares support requirements.

## Priority 1 — required before architecture selection

6. **Regulatory and assurance path:** flag, class society, intended use, domestic/international voyages, passenger status, gross-tonnage implications, build jurisdiction and applicable codes.
7. **Design life and availability:** intended service life, annual operating profile, planned maintenance windows and required mission availability.
8. **Energy-carrier policy:** remain technology-neutral initially; identify unacceptable hazards, infrastructure constraints and lifecycle-emissions boundaries rather than preselecting a fuel.
9. **Environmental policy:** underwater-noise objectives, emissions boundary, waste/wastewater expectations, biofouling management and wildlife-sensitive operating areas.
10. **Residential architecture priorities:** private vs guest accommodation, wellness, garden/atrium, pool, workshop, medical capability and research/residential separation.

## What should not be frozen prematurely

- Exact hull offsets, sectional area curve or bulb geometry.
- Final beam, draft, displacement or block coefficient before service and port envelopes are defined.
- Propeller, stabilizer or wind-device selection before coupled analyses.
- Battery chemistry/capacity or fuel choice before mission energy, safety and supply studies.
- A target autonomy duration without occupancy, climate, load shedding, weather and reserve assumptions.

These are engineering outcomes informed by frozen service requirements, not aesthetic preferences to hard-code prematurely.

## G0 freeze checklist

A branch-specific contract may be marked frozen only when:

- Every required field is resolved or carries an explicit approved applicability rationale.
- Route ensemble, metocean source, seasonality and provenance are versioned.
- Passenger, crew and total-person accounting is internally consistent.
- Mission payload and loading cases are identified.
- Range, speed, schedule, endurance and reserve definitions are testable.
- Port access and repair-network requirements are sourced.
- Regulatory assumptions have been reviewed by an appropriately qualified naval architect / flag / class adviser.
- A canonical requirements digest is generated from the reviewed contract.

Until G0 passes, geometry numeric bounds remain null and H0–H3 remain morphology hypotheses only.
