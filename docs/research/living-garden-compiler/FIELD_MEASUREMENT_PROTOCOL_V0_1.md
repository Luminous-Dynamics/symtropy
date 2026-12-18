---
title: Living Garden Field Measurement Protocol
version: 0.1
status: proposed
date: 2026-12-18
---

# Living Garden Field Measurement Protocol v0.1

## 1. Purpose

This protocol converts broad ecological and resource claims into repeatable, bounded observations. It does not prescribe a universal sampling intensity for every property. Sampling effort must be proportionate to the site, claim and resource budget, then remain consistent across baseline and follow-up visits.

## 2. Pollinator and flower-resource observations

### Minimum transect receipt

Record:
- fixed transect geometry (start/end coordinates and coordinate-frame ID);
- total transect length;
- observation width or visible observation envelope;
- start/end time and observation duration;
- date, observer ID and identification skill tier;
- temperature, wind, cloud/sun, rainfall and whether conditions meet the declared survey protocol;
- flowering taxa and approximate floral abundance/availability;
- insect group and identification confidence;
- count, behavior (e.g., visit/foraging), and whether the observation is species-level or group-level;
- deviations, visibility obstruction, mowing/irrigation or other disturbances.

### Repeated sampling

Use the same route, observation envelope, time window and approximate seasonal timing for baseline and follow-up. Repeat at multiple points through the flowering season; a single visit cannot characterize seasonal pollinator use. For household sites too small to support standard transect lengths, record the shorter path and do not compare its raw count with longer transects without normalizing effort and clearly stating the limitation.

Where one observer cannot reliably identify multiple insect groups simultaneously, survey bees, hoverflies and butterflies separately or record at a broader taxonomic level. A photo record may support later identification but should retain observer and identification confidence.

### Outcomes

Do not report only raw visitor count. Report at least:
- visits per 10 minutes per 10 m of surveyed transect (or the exact site-specific unit);
- taxa richness at the stated identification level;
- flower-resource availability alongside visitor activity;
- observation effort and conditions;
- uncertainty and missed/unidentified observations.

Pan traps or other sampling methods may supplement transect walks, but method-specific counts must remain separate. Do not combine trap counts and transect counts into one undifferentiated series.

## 3. Soil condition and soil organic carbon

### Sampling design

Stratify by meaningful management/soil zones (e.g., lawn, bed, orchard, compacted path margin), not merely by equal spacing. Record:
- coordinates and site-frame ID;
- sampling depth intervals;
- core/sample method and dimensions;
- sample count and compositing rules;
- coarse-fragment fraction where relevant;
- soil moisture/condition at sampling;
- lab method, lab identity, analytical batch and quality-control samples;
- sample handling and chain of custody.

Repeat sampling using the same locations or a documented statistically comparable design, same depth intervals and as similar a seasonal window as practical. Soil properties vary seasonally; changes in depth, bulk density and sample timing can create apparent trends.

### Concentration versus stock

A change in soil organic carbon concentration is not automatically a change in carbon stock. Stock estimates require soil depth and bulk-density information, and should account for coarse fragments where material. When management changes bulk density, equivalent-soil-mass approaches should be considered rather than relying only on fixed-depth comparisons. Record the method and assumptions.

Where SOC stock change is claimed, use a recognized protocol and suitable lab analysis. Household field kits or visual soil observations may be useful for management but cannot by themselves support precise carbon-credit or climate-mitigation claims.

### Safety distinction

Soil organic carbon, texture, pH, nutrients and contamination are different measurements. A healthy-looking soil or high organic matter does not establish that soil is safe for edible cultivation. Contaminant screening and edible-zone qualification remain separate gates.

## 4. Water, runoff and infiltration

Record rainfall event start/end, depth, source (site gauge or named station), antecedent soil condition, irrigation applied per zone, storage inflow/outflow/overflow, and any observed discharge location.

For a measured runoff or retention claim, define the control volume:
- contributing surface and area;
- rainfall depth/intensity and event duration;
- inflow/outflow measurement method;
- storage and infiltration assumptions;
- antecedent moisture and ground cover;
- uncertainty and missing flow.

An infiltration-ring or single-point soil test is a local measurement, not proof of whole-property stormwater retention. Report tested points and area coverage.

## 5. Thermal and shade observations

Use paired sensors at declared heights and exposures, with comparable shielding, calibration and logging intervals. Record:
- coordinates and height above ground;
- direct sun/shade classification and surface type;
- sensor model, calibration and logger interval;
- baseline/reference placement;
- date, weather and irrigation/mowing events.

Report differences over matched time windows, such as degree-hours above a declared threshold, not an isolated maximum temperature. Avoid claiming an urban-heat benefit from one shaded sensor without a reference.

## 6. Water-use and edible harvest

For each crop cohort and irrigation zone, record:
- botanical identity, cultivar/source and planting date;
- net growing area and harvest area convention;
- edible part and harvestable fraction;
- harvested and rejected mass separately;
- harvest dates and crop failures;
- supplemental irrigation meter readings;
- labour and major maintenance inputs.

Report crop output in kg edible harvest per net growing m² per season and water in L per net growing m² per season and L per kg edible harvest. Rainfall, stored rainwater and potable/non-potable irrigation sources remain separate.

FAO-56 ETc estimates (Kc × ETo) are useful planning values under stated crop and field conditions. Keep them as MODEL_ESTIMATE. They are not measured irrigation use or actual crop water consumption.

## 7. Evidence receipt minimums

Every field observation should retain:
- evidence ID, source URI and digest;
- coordinate-frame ID and location/footprint;
- date/time and sampling interval;
- units and instrument/lab method;
- calibration/quality-control status;
- sample count and coverage;
- uncertainty or reason it is unavailable;
- observer/lab identity or pseudonymous role ID;
- privacy and access classification.

A composite claim must link to all required receipts. If a mandatory input is missing, the claim is UNASSESSED. A known failure makes it NOT_SUPPORTED.

## 8. Standards and guidance references

- SPRING Pollinator Monitoring Minimum Viable Scheme (transect, pan-trap, habitat and flower assessments): https://pollinator-monitoring.net/node/37
- EU pollinator monitoring protocol provisions (standardizing location, transect length, observation space, duration and groups): https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELLAR%3A764ca7d1-9551-11f0-97c8-01aa75ed71a1
- FAO Global Soil Organic Carbon MRV protocol, including sampling design, depth, bulk density and repeat timing: https://www.fao.org/fileadmin/user_upload/GSP/MRV/GSP_MRV_Protocol_A4_EN_002.pdf
- 2025 soil carbon measurement technical note on mass-per-area / equivalent soil mass: https://doi.org/10.1002/saj2.70012
- FAO-56 crop evapotranspiration: https://www.fao.org/4/X0490E/x0490e0a.htm

These references provide methods to adapt, not automatic prescriptions for a South African household property. Local ecology experts, labs and authorities should review sampling design before formal claims.
