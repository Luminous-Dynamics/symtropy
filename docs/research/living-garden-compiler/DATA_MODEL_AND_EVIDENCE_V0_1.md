# Living Garden Compiler — Data Model and Evidence Contract v0.1

## 1. Core entities

### Site
A property or managed site with a stable identifier, coordinate precision policy, boundary geometry, land-use context, climate source, site history, and access controls.

### Zone
A spatial subdivision with its own measured area, orientation, slope, substrate/media, sunlight envelope, wind exposure, hydrology, microclimate, and qualification status.

### Botanical taxon and accession
Separate the taxonomic concept from the physical seed/plant lot.

Required taxon fields:
- accepted scientific name and authority;
- taxonomic source and lookup date;
- synonyms and identification confidence;
- native/non-native status at the relevant jurisdiction;
- invasive/legal review reference and effective date.

Required accession fields:
- supplier or source;
- provenance/location as lawfully shareable;
- cultivar or accession where known;
- lot/batch ID, acquisition date, propagation method;
- germination/viability observations;
- permission and attribution restrictions.

### Crop cohort
A crop species/cultivar/lot planted in a defined zone at a defined date and density. A new sowing or replacement is a new cohort; do not overwrite the original failed cohort.

### Observation
A measurement linked to site, zone, plot/cohort, timestamp, method, device/lab, units, observer, quality flag, and uncertainty. Missing, not measured, below detection, and observed zero are distinct states.

### Intervention
A physical action with source, quantity, timing, authority, target, reason, expected effect, and observed outcome: watering, pruning, planting, removal, soil amendment, pest intervention, or harvest.

## 2. Epistemic classes

Every claim must use one of these classes:

- MEASURED_FIELD: observed with method, source, timestamp and provenance.
- PEER_REVIEWED: sourced from a published study; conditions and applicability retained.
- OFFICIAL_GUIDANCE: government, research institute or standards guidance.
- TRADITIONAL_USE: culturally attributed record; permission and restrictions recorded.
- MODEL_ESTIMATE: output of a named model with inputs, version and uncertainty.
- HYPOTHESIS: proposed mechanism or relationship not yet validated.

These classes are not a universal ranking of cultural, scientific or practical value. They indicate the nature of the claim and what it can legitimately support.

## 3. Plant functional claims

A plant may have multiple claims, each separately sourced:
- edible part and food preparation;
- habitat/pollinator function;
- shade/windbreak/erosion/runoff role;
- soil or nutrient cycling hypothesis;
- medicinal traditional-use record;
- laboratory or clinical evidence;
- toxicity, allergenicity, handling and contraindication data.

Do not infer a clinical effect from ethnobotanical presence or in-vitro activity. The LGC does not provide diagnosis, dosing or treatment recommendations.

## 4. Interaction evidence

Represent each proposed relationship as a directed or undirected claim with:
- species/cultivar A and B;
- directionality and mechanism;
- effect class: positive, negative, neutral, context-dependent, unknown;
- outcome variable (yield, pest pressure, water, nutrient, pollinator, growth, etc.);
- site/climate/soil/water conditions;
- spatial distance, density, timing and management;
- source or experiment ID;
- replication count and uncertainty;
- contradictory evidence;
- validity period and review date.

Unknown is a first-class value. Do not render an untested pair as "companion plants" or "incompatible" by default.

## 5. Knowledge rights and privacy

Traditional/ecological knowledge must carry attribution, provenance, consent/permission conditions, permitted-use scope, and any community-defined restrictions. Do not expose precise locations of rare, threatened, sacred, or harvest-sensitive species without authorization.

Household garden data may reveal occupancy, routines, wealth, diet, security devices and family patterns. Collect the minimum necessary. Default public exports should aggregate or spatially generalize site coordinates. A network of gardens is not a license to publish household-level observations.

## 6. Provenance chain

~~~text
source / specimen / measurement
    -> observation or claim
    -> evidence review
    -> design constraint or recommendation
    -> human approval
    -> physical intervention
    -> follow-up observation
    -> outcome evaluation
~~~

A model estimate cannot be promoted to MEASURED_FIELD by copying its value into an observation field. Preserve the source record and derivation.

## 7. Fail-closed rules

- Unknown plant identity blocks procurement/planting recommendation when safety or legal status could be affected.
- Unknown invasive/legal status blocks planting recommendation until checked against current official rules.
- Unqualified soil/water blocks edible-harvest qualification.
- Unknown interaction remains unknown; it is not negative evidence.
- Missing ETo/Kc/soil-water inputs produce no irrigation estimate.
- Uncalibrated meter readings are excluded or flagged, not silently accepted.
- Unrecorded pesticide or contaminant history remains unresolved.
- No automated intervention that applies chemicals, releases organisms, or harvests medicinal plants.
