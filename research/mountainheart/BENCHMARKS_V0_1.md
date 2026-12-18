# Mountainheart Performance Benchmarks v0.1

## Benchmarking principle

A superiority claim requires a fair, matched comparison. Declare functional equivalent and accommodation schedule; site, climate file, occupancy, and operating hours; floor-area definitions; system boundaries and excluded loads; reference period; calculation method and software version; input provenance; uncertainty; and independent review status.

First compare the four strategies on the same candidate parcel and programme. Then compare with a matched conventional luxury-estate reference. Use certified / measured case studies only where functional equivalence is defensible. Do not compare whole-estate energy with residential-only benchmarks or omit roads, retaining walls, utilities, pools, and landscape works from a carbon comparison.

## Reference frameworks

- **SANS 10400-XA and applicable SANS:** statutory energy-usage requirements within scope. The professional team must confirm current applicable editions, occupancy classification, compliance route, and municipal interpretation.
- **Green Star SA / GBCSA:** useful local framework covering management, indoor environment, energy, transport, water, materials, land use/ecology, emissions, innovation, and socio-economic outcomes.
- **RICS Whole Life Carbon Assessment, 2nd edition, Version 3 (issued Aug 2024; effective 1 July 2024):** globally applicable methodology with local data adaptation and explicit uncertainty / contingency. https://www.rics.org/profession-standards/rics-standards-and-guidance/sector-standards/construction-standards/whole-life-carbon-assessment
- **Passivhaus criteria:** useful envelope / comfort reference, not a substitute for local code or climate design. Passivhaus Trust summary: new-build space-heating demand ≤15 kWh/m²·a and airtightness n50 ≤0.6 ACH at 50 Pa. https://passivhaustrust.org.uk/what-is-passivhaus/criteria/
- **National Water Act 36 of 1998 / DWS authorisations:** legal boundary for water use, not a voluntary rating metric.
- **DFFE Environmental Screening Tool and EIA Listing Notices:** identify environmental authorisation triggers and specialist studies; screening is not an authorisation.

## Proposed targets — hypotheses, not achieved outcomes

| Domain | Initial target / guardrail | Measurement definition |
|---|---|---|
| Space heating | Aim ≤15 kWh/m²·a where climate and programme make the Passivhaus reference appropriate | Treated floor area; space heating only; weather-normalised; model then measure |
| Airtightness | Target n50 ≤0.6 ACH where adopted as a project requirement | Whole-building pressure test with declared protocol and volume |
| Summer comfort | Preliminary ceiling: ≤10% occupied hours above 25°C; tighten after climate analysis | Zone-by-zone occupied hours; adaptive comfort and humidity reported separately |
| Operational energy | Establish whole-estate baseline; stretch ≤35 kWh/m²·a for defined conditioned residential uses only | Separate residential, plant, pool, workshop, EV, irrigation, and guest loads |
| Potable water | Test ≤60 L/person/day domestic potable demand as a stretch scenario | Exclude irrigation, pools, fire water, construction, and process loads; meter end uses |
| Critical services | Model and test a 72-hour critical-load autonomy scenario | Declared critical loads, storage state, weather assumptions, failure modes |
| Whole-life carbon | Target 20–30% reduction against matched baseline after full RICS-aligned WLCA | Include buildings, foundations, retaining, roads, utilities, pools, landscape; publish contingency |
| Excavation | Minimize cut/fill; no universal numeric target before survey | Cut/fill m³, imported/exported material, retaining area, haul distance, uncertainty |
| Ecology | No avoidable loss of mapped priority habitat; measurable restoration beyond baseline | Independent baseline, habitat condition, invasive cover, connectivity, monitoring interval |
| Watercourse | No unapproved alteration; no siting inside statutory / specialist no-go buffers | Surveyed features, delineation method, legal status, specialist sign-off |
| Indoor environment | Define room criteria for thermal comfort, CO₂, PM2.5, humidity, daylight, glare, acoustics | Sensor locations, calibration, sampling, occupancy, missing-data policy |
| Maintainability | Every critical asset has identity, access, replacement route, commissioning, maintenance interval | Asset register completeness and sampled maintenance audits |
| Adaptive spaces | At least 6 candidate spaces with 3 validated modes each, only if justified | Mode capacity, setup time, accessibility, acoustics, loads, safety |
| Evidence integrity | 100% critical claims linked to versioned evidence or explicitly unknown | Evidence graph completeness; stale / invalidated evidence visible |

These are starting hypotheses. Calibrate to site climate, local code, occupancy, cost, and feasibility. Never market them as achieved performance.

## Project-specific metrics

### Terrain Intervention profile
Report a vector: cut volume, fill volume, retaining area and maximum height, foundation intervention class, disturbed habitat area, new road / service corridor length, groundwater interception / dewatering risk. Do not hide these in an arbitrary scalar.

### Experience-to-Intervention profile
Report a Pareto profile of validated user experience, function and accessibility, excavation / retaining quantities, disturbed habitat, whole-life carbon, cost, and uncertainty. Avoid dividing an invented experience score by excavation volume.

### Geological Confidence Coverage
Percentage of proposed foundation / excavation / retaining footprint covered by geotechnical evidence at a stated confidence class. Define evidence density and uncertainty. This is not a substitute for engineer acceptance.

### Daylight Penetration
For each occupied room report annual daylight metrics using an accepted method (e.g. sDA / ASE where appropriate), glare, view, and time distribution. Underground rooms must demonstrate useful daylight, not merely show skylights.

### Water Autonomy
Report seasonal and drought-period potable supply, demand, storage, lawful abstraction, reuse, losses, and quality. Autonomy is a time-series mass balance, not tank volume divided by average demand.

### Evidence Completeness
For each critical claim report source identity, version, date, method, responsible party, uncertainty, review status, and invalidation triggers.

## SOTA comparison protocol

1. Select comparable measured / certified projects by climate, use, occupancy, size, and service level.
2. Normalize system boundaries and reporting units.
3. Separate predicted, certified, commissioned, and post-occupancy measured results.
4. Use identical weather, occupancy, and programme assumptions across options.
5. Publish median and range across comparators; do not select only weak comparators.
6. Sensitivity-test tariffs, grid emissions, occupancy, water availability, materials, and maintenance.
7. Include uncertainty and contingency in carbon and cost.
8. Obtain independent review for high-impact claims.
9. State when data are not comparable instead of forcing a ranking.

## Executable benchmark requirements

Each benchmark needs a named owner; exact formula and unit; input schema and provenance; frozen fixtures; positive, boundary, malformed, and adversarial negative controls; deterministic calculation or declared stochastic method; expected output and tolerance; independent oracle / professional review plan; reproducible command and environment; and a claim ceiling.

Synthetic fixtures cannot establish real-site performance or SOTA superiority.