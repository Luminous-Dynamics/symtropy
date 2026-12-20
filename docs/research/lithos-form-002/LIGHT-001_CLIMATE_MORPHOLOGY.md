# LITHOS-LIGHT-001 — Climate Morphology and Luminous Architecture

**Version:** 0.1.0  
**Status:** research specification  
**Application:** Great Archive and later institutional family

## 1. Research proposition

Daylight and climate should shape architectural morphology from the beginning, but they should not become a single daylight-maximization objective.

A library reading room benefits from usable daylight and views. A conservation lab may require controlled illumination. Protected collections can require low-light, stable environmental conditions. A public hall can use dramatic daylight only if glare, heat, acoustics, security, fire strategy and operating cost remain acceptable.

LITHOS should generate a **spatially differentiated light and climate regime**—not a building-wide glass ratio or one ideal courtyard proportion.

## 2. Inputs required before climate generation

A site-specific analysis requires:
- geolocated site and true-north reference;
- verified site survey, surrounding obstructions and terrain;
- current and future weather files appropriate to the region;
- local solar horizon and microclimate context;
- building programme, occupancy, hours and internal gains;
- room-specific daylight, glare, temperature, humidity, acoustic and air-quality criteria;
- envelope, glazing, shading, construction and thermal properties;
- HVAC and natural/mixed-mode operating assumptions;
- outdoor air quality, noise, wind-driven rain, dust and security constraints.

Unknown inputs remain explicitly unknown. Do not fabricate an EPW file, climate classification, prevailing wind direction or solar orientation.

## 3. Spatial climate classes for the Great Archive

| Space | Primary daylight/climate intent | Critical caution |
|---|---|---|
| Public hall | Legible daylight hierarchy, visual comfort, shaded refuge and manageable heat | Dramatic apertures can cause glare, heat gain and high cooling demand |
| General reading | Useful, distributed daylight, view quality and low glare | Avoid direct sun on users, books and screens |
| Exhibition | Controllable lighting, display flexibility and low damage risk | Artwork/material-specific lux and UV limits require curatorial input |
| Learning/workshop | Flexible task lighting, ventilation, acoustics and thermal comfort | Occupancy and equipment gains vary by activity |
| Specialist reading | Controlled, low-glare lighting and collection-handling protocol | Lighting must follow collection type and conservation guidance |
| Conservation lab | High-quality task lighting, stable conditions and process-specific ventilation | Dust, fumes, vibration and humidity can dominate |
| Protected collections | Stable, collection-specific temperature/RH and low/controlled light exposure | Do not treat these rooms as passive public spaces |
| Plant and service | Safe access, maintainability, heat rejection and resilience | Plant access and replacement routes must be designed, not hidden |

## 4. Climate-coupled morphology variables

The grammar may expose parameters such as:

- building orientation and compactness;
- courtyard width/depth and aspect ratio;
- arcade depth and porosity;
- façade opening-to-wall ratios by orientation;
- reveal depth, canopy projection and screen porosity;
- roof-monitor and clerestory position;
- roof aperture ratio and diffuse-light strategy;
- external shading geometry and controllability;
- thermal-mass exposure and night-purge potential;
- natural ventilation inlet/outlet positions;
- stack height and pressure-path geometry;
- building form and outdoor wind/thermal exposure;
- rainwater catchment, overflow and water storage geometry;
- vegetation placement, maturity and seasonal behavior.

All parameter ranges must be derived from climate, site, function, codes, material performance and solver sensitivity. They are not universal values baked into the grammar.

## 5. Analysis workflow

### F0 — context and programme checks
- Validate units, coordinates, weather-file metadata and room schedules.
- Confirm each room has a climate/light performance class.
- Identify protected rooms where uncontrolled daylight or natural ventilation is prohibited.

### F1 — geometric screening
- Solar path and obstruction checks.
- Shading geometry and aperture visibility.
- Courtyard/arcade proportion analysis.
- Surface-area and envelope quantities.
- Basic airflow path continuity.

### F2 — reduced-order screening
- Approximate seasonal solar exposure, overheating risk and daylight distribution.
- Screen alternatives before expensive annual simulations.
- Maintain conservative uncertainty bounds.

### F3 — specialist simulation
- Annual daylight and glare using appropriate Radiance-based methods.
- Building energy and thermal comfort using EnergyPlus/OpenStudio or validated equivalents.
- Airflow and natural ventilation using appropriate airflow/CFD models when required.
- Outdoor microclimate and pedestrian comfort using validated methods.
- Water balance and stormwater analysis.
- Specialist archive environmental modelling for protected collections.

### F4 — prototype
- Full-scale reveal/screen/canopy/courtyard fragments.
- Measure daylight, glare proxy/visual comfort, surface temperatures, air temperatures, humidity, solar exposure, water ingress and maintenance access.
- Compare model assumptions to prototype behavior.

### F5 — commissioning and operation
- Verify sensors, environmental controls and shading operation.
- Compare as-operated performance with design predictions.
- Record overrides and operator feedback.

## 6. Metrics and standards

Use recognized methods and report their assumptions. Potentially relevant references include:
- ANSI/IES LM-83 for annual daylight metrics such as sDA and ASE, where applicable.
- Radiance for physically based daylight simulation and glare workflows.
- ASHRAE 55 or relevant local/adaptive comfort methods for occupied spaces.
- EnergyPlus / OpenStudio for building energy and thermal simulations.
- ISO 7730 / PMV-PPD where an appropriate comfort evaluation is required.
- Local standards and archive/conservation guidance for collection environments.

Never use a single sDA or ASE value as the complete daylight decision. Report glare, view, orientation, shading operation, room function and time distribution. Do not compare results from different occupancy schedules, weather files, grid spacing or model assumptions as if equivalent.

## 7. Robustness scenarios

Every finalist should be tested against:
- representative present-day weather;
- future weather scenarios appropriate to project life;
- extreme heat periods;
- smoke/dust or poor outdoor air-quality conditions where relevant;
- power interruption and controls failure;
- shading failure or manual override;
- low/high occupancy and extended opening hours;
- water restrictions and drought;
- maintenance and replacement of screens, seals and controls.

For natural ventilation, test when it should be disabled. The ability to close, filter or switch modes is a design requirement, not an operational afterthought.

## 8. Proposed benchmarks

These are process and research targets, not performance claims:

- 100% of occupied/protected rooms assigned a room-specific daylight/climate class.
- 100% of finalist simulations include weather-file provenance, occupancy, schedules, material properties, tool version and model digest.
- 0 protected collection spaces qualified solely by a public-space daylight or passive-ventilation result.
- All finalists report annual daylight, glare and thermal outcomes for applicable room types.
- At least three climate/operating scenarios tested for each finalist.
- 100% of high-consequence environmental claims have a commissioning measurement plan and responsible operator.
- Prototype/model discrepancy is reported with uncertainty; no universal accuracy threshold is asserted before a test corpus exists.

## 9. SOTA comparison strategy

Compare LITHOS morphology search with:
- a competent conventional shading/courtyard baseline;
- established parametric workflows;
- performance-driven sequential/surrogate optimization;
- a LITHOS grammar-constrained, climate-aware approach.

Keep weather, room schedules, envelope specifications, solver versions and evaluation budgets identical. Report Pareto quality, model evaluation count, high-fidelity verification, design/review hours, robustness and actual user/commissioning outcomes.

A breakthrough would be demonstrating that climate constraints improve not only simulated performance but also the diversity and intelligibility of spatial experiences—and that these predictions survive prototype and operational measurement.
