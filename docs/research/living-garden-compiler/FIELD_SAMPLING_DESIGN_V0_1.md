---
title: Field Sampling Design for Living Landscapes
version: 0.1
status: research-contract
date: 2026-12-18
---

# Field Sampling Design v0.1

## Paradigm shift: the compiler must plan how it will know

A landscape plan should not merely output planting geometry and predicted benefits. It should state what must be measured, why that measurement is needed, where and when it should be taken, how it will be qualified, and which future claims it can support.

The output is a **sampling plan**, not evidence that sampling has occurred. Planned points, transects, sensor locations and sample counts must never be written as observed coverage or measured ecological outcomes.

## Select a design from the inference objective

There is no universally best sampling pattern. The design is selected from the question being answered:

| Scientific objective | Candidate design | Main caveat |
|---|---|---|
| Estimate a site-wide mean or proportion | Simple random or systematic grid with a random start | Must represent the defined sampling frame |
| Compare known microhabitats, soil types or management zones | Stratified random sampling | Strata and their boundaries must be recorded before sampling |
| Detect spatial hotspots or rare features | Initial random/systematic screen followed by predeclared adaptive cluster rules | Adaptive inclusion probabilities and stopping rules must be recorded |
| Compare two or more garden treatments | Randomized blocked or matched experimental units | Plants or sensor readings within one bed are not independent replicates |
| Track change over time | Fixed repeated locations, with replacement rules for lost sites | Preserve temporal comparability and document changes |

EPA sampling-design guidance explicitly maps different objectives to simple random, systematic/grid, stratified, ranked-set and adaptive-cluster designs. LGC should encode the objective and selection rule instead of defaulting every study to a pretty regular grid:
https://www.epa.gov/quality/selecting-sampling-design

A probability-based grid needs a randomized origin. A judgemental sample may be useful for diagnosis, but it must not be reported as an unbiased site-wide estimate.

## Sampling-plan contract

Each plan should bind:

- site polygon and coordinate-frame ID;
- stratum polygons and their provenance, if stratified;
- sampling objective, target population and experimental unit;
- inclusion/exclusion masks and access constraints;
- method, version, random seed and randomization protocol;
- planned sample IDs and coordinates, or transect path and observation intervals;
- planned sample count, expected effort and replacement/stopping rules;
- required measurements, units, depth/height/footprint and timing;
- instrument, calibration, observer and chain-of-custody requirements;
- expected missingness, weather constraints and quality-control checks;
- evidence requirements for the downstream claim.

For randomized designs, preserve the seed and algorithm/version. A seed alone is insufficient unless the algorithm and sampling-frame version are also pinned. The plan must be reproducible from immutable inputs.

## Separate three different coverage concepts

1. **Planned spatial support:** locations or transects the design intended to sample.
2. **Observed spatial support:** locations and footprints at which qualified measurements were actually collected.
3. **Claim support:** the spatial/temporal population for which the measurement protocol justifies inference.

These values are not interchangeable. A 20-point plan does not establish that 20 samples were collected, that 100% of the garden was observed, or that a site-wide claim is supported.

## Field protocols by outcome

### Water and irrigation

Use a meter or qualified meter readings for supplemental irrigation at the relevant zone boundary. Preserve meter identity, calibration, units, timestamps, crop-cycle boundary and missing intervals. Keep rainfall capture, irrigation, tank withdrawals, overflow and estimated crop evapotranspiration as separate ledger terms.

FAO expresses standard crop evapotranspiration as ETc = Kc × ETo, but that is a modeled crop-water estimate under stated conditions, not a substitute for metered irrigation or a direct water-saving observation:
https://www.fao.org/aquastat/en/data-analysis/irrig-water-use/irrig-water-requirement/

### Harvest and food output

Record crop/taxon, cultivar where known, harvested plant part, harvested mass, edible fraction, harvest date, growing area and crop cycle. Separate total biomass, edible yield and marketable yield. Record rejected or damaged produce rather than silently removing it from the dataset.

### Soil carbon and soil condition

Record sample depth, bulk density, sampling date/season, dry-mass basis, laboratory method, spatial strata and equivalent-soil-mass treatment where applicable. Concentration alone is not soil-carbon stock. Short seasonal observations must not be described as verified long-term sequestration.

### Pollinator and biodiversity observations

Fix transect geometry, surveyed area, observation duration, observer, date/time, weather and taxonomic confidence. Separate bees, hoverflies, butterflies and other groups when the protocol requires it. Repeat comparable surveys across season and year. If transect length or observation effort differs, preserve effort metadata and do not compare raw counts as though effort were equal.

### Thermal and microclimate effects

Use paired reference and intervention sensors with declared height, exposure, shielding, calibration and time alignment. Store raw time series separately from summaries. The comparison design must control for shade, wind, irrigation, sensor siting and weather changes where possible.

### Rainwater and runoff

For each event, preserve rainfall depth, contributing area, antecedent moisture, flow/volume method, storage state, overflow and event window. A roof-capture estimate is not a runoff measurement. A drainage model is not a measured infiltration outcome.

## A practical Highveld pilot structure

For a Johannesburg/Highveld demonstration, the first deliverable should be a site survey and evidence plan, not a planting prescription.

1. Establish the site-local coordinate frame, boundary, slope, shade, soil/compaction zones, existing vegetation, access and utility constraints.
2. Define strata only where observed differences justify them (for example sun exposure, slope position, soil zone or irrigation zone). Do not invent strata from a map alone.
3. Define the primary outcome and smallest worthwhile effect before planting. A practical primary comparison could be measured supplemental irrigation per kilogram of edible harvest, with yield non-inferiority as a guardrail.
4. Use randomized bed/plot allocation or matched treatment-control beds where the site permits. Treat the bed/plot, not each plant or each hourly sensor reading, as the experimental unit.
5. Record baseline and follow-up measurements using the same units, boundary, crop-cycle window and methods. Log weather and external inputs.
6. Add secondary outcomes such as plant survival, harvest diversity, soil moisture, pollinator visitation and thermal exposure only with explicit protocols.
7. Publish the analysis plan, missing-data treatment, uncertainty and exclusions before reading the final outcome.

Use the nearest suitable weather observation source only after checking station location, active/historical status, measurement variables, temporal resolution and access terms. A station is contextual evidence, not a substitute for on-site measurements.

## Interoperability

The OGC SensorThings API 2.0 was approved in September 2026 and published on 4 November 2026. It is based on OGC/ISO Observations, Measurements and Samples concepts and provides a standard API/data model for observations and their context. Its support for sensor observations, legacy measurements and human field surveys makes it a strong import/export target for LGC:
https://docs.ogc.org/is/23-019/23-019.html

Use adapters to preserve original source IDs and payload hashes. Do not make the Rust decision core depend on a live SensorThings service.

## Stop conditions

A sampling plan must be rejected or remain unassessed when:
- the site boundary or coordinate frame is unknown;
- sampling locations fall outside the allowed site or inside a keep-out area;
- the sampling objective and target population are not declared;
- strata overlap or fail to cover the declared frame where full coverage is required;
- a probability sample cannot reproduce its randomization;
- sample effort, depth, timing or measurement method is absent;
- observer/instrument quality is below the declared policy;
- the selected design cannot support the inference the user wants to make.

A good plan may deliberately say that a claim cannot yet be made. That is a successful epistemic outcome, not a compiler failure.
