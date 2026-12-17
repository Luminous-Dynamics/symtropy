# Living Garden Compiler — Benchmark Protocol v0.1

Status: proposed protocol. Targets are hypotheses, not achieved results.

## 1. Comparison rule

Compare systems only when the functional unit, time period, crop mix, harvest state, area denominator, resource boundary, and management boundary are compatible. Do not rank unlike systems using a single headline yield.

The programme compares at least:
- conventional annual vegetable bed;
- resource-managed annual bed;
- mixed annual/perennial or polyculture design;
- indigenous/native ornamental habitat area;
- optional hydroponic or protected-cultivation comparator where the question and infrastructure budget justify it.

Each system has a distinct role. The test is whether an integrated design expands the multi-objective Pareto frontier, not whether it wins every specialist metric.

## 2. Required functional units

Report all applicable denominators separately:

1. Net harvested bed area (m²) per crop cycle.
2. Gross experimental plot area (m²) per crop cycle.
3. Whole garden footprint (m²) per year, including paths and infrastructure.
4. Active crop occupancy (m²-days or m²-years) where staggered or overlapping cohorts exist.
5. Household edible output by crop and food state.
6. Resource intensity per edible kg and, where data supports it, per kcal or nutrient output.

Never divide a crop's harvest by the whole property for one treatment and by net cropped bed area for another.

## 3. Core metrics and definitions

### Food output
- Marketable/edible fresh mass (kg) by crop, harvest event, cohort, and cycle.
- Rejected or discarded mass recorded separately.
- Yield per net core area and gross plot area.
- Annualized yield only when the observation window spans a complete, stated year or a defensible crop-cycle schedule.

### Nutritional output
Estimate nutrient output as harvested edible mass multiplied by a traceable food-composition value. Record species/cultivar, edible fraction, raw/cooked basis, moisture state, source database, and uncertainty. Nutrient concentration is not the same as bioavailability or clinical benefit. Do not label household harvest as meeting dietary requirements without a separate, qualified dietary analysis.

### Water
Record rainfall, captured rainwater, mains/borehole/other withdrawals, supplemental irrigation delivered to each plot, overflow, and storage change separately.

Primary experimental metric: delivered supplemental irrigation litres per kg edible harvest. Secondary: litres per kcal or declared nutrient output, and irrigation per m²-day.

This is an applied-water indicator, not a full water footprint. Report water source and any pumping electricity separately. Keep rainfall and irrigation separate; do not count captured rainfall again as supplemental irrigation.

### Labour
Record minutes by plot/cohort and task: site preparation, bed construction, sowing, transplanting, watering, weeding, pruning, pest observation, harvest, washing, storage, compost handling, and system maintenance.

Report establishment labour separately from recurring labour. Report kg per labour hour only if the full labour boundary is complete. Unpaid labour is still labour.

### Cost and life-cycle inputs
Record material quantities, purchase price, transport, infrastructure lifetime, replacement, seeds/starts, growing media, compost/manure, fertilizer, irrigation equipment, electricity, water charges, packaging, and waste handling. Report cash cost and imputed labour separately. Do not call retail replacement value "profit" or "savings" without a matched household consumption baseline.

### Biodiversity and habitat
Minimum garden protocol:
- native plant richness and planted area;
- flowering-month coverage;
- repeated timed pollinator observations with date, time, duration, temperature, cloud, wind, observer, and flowering patch;
- taxonomic identification confidence;
- habitat and corridor context.

A short garden observation is a local index, not a census or proof of population growth. Do not use raw visit counts without matching observation effort and weather windows.

### Soil and site
Measure repeatable indicators at fixed, georeferenced or mapped points and depth: pH, electrical conductivity, organic matter/carbon by stated method, bulk density where feasible, infiltration, compaction, and site-relevant contaminants. Use the same lab/method and comparable season for repeat sampling. Safety screening is a separate gate from soil-improvement metrics.

### Resilience
Record crop establishment, mortality, replacement, harvestable days, crop failures, recovery time after heat/dry spells, water-storage autonomy, and multi-season yield variability. Never omit a failed cohort from the denominator without explicitly explaining why.

### Microclimate and human experience
Record air/soil temperature with sensor location and shade context; canopy/shade coverage; surface temperature only with a stated method; runoff and infiltration; household access, comfort, accessibility, satisfaction, and maintenance burden. Report subjective indicators as subjective.

## 4. Intercropping metric: Land Equivalent Ratio

For a defined crop mixture:

LER = sum over crops i of (intercrop yield_i per area / sole-crop yield_i per area).

An LER above 1 indicates the mixture produced more combined relative yield than the corresponding sole crops on the same land basis under the comparison conditions.

Requirements:
- same location, season, crop cultivar, harvest definition, and management window;
- sole-crop comparator for each component;
- common area basis and comparable density accounting;
- report each partial LER as well as total LER;
- repeat over seasons and report uncertainty.

LER is not a universal measure of nutrition, labour, water, biodiversity, or profit. It is one complementary land-use metric.

## 5. Pilot experiment: 2 × 2 factorial

Four treatments:
- A: measured manual irrigation, no mulch;
- B: measured manual irrigation, standardized mulch;
- C: measured drip irrigation, no mulch;
- D: measured drip irrigation, standardized mulch.

Design:
- four randomized complete blocks;
- each block contains all four treatments;
- 16 plots total;
- 1.2 m² gross plot and 0.8 m² central harvest core per plot;
- 19.2 m² total gross plot area and 12.8 m² total harvest-core area.

Use one focal crop/cultivar/seed lot per cycle, matched planting density, fertility, pest-management rules, and harvest boundary. Define the irrigation trigger in advance and apply the same soil-moisture decision rule across treatments. Calibrate meter/container and drip output. Record plot deviations.

Primary outcomes:
1. edible kg per 0.8 m² harvest core per crop cycle;
2. supplemental irrigation litres per plot and per kg edible output;
3. total labour minutes per plot and per kg output.

Secondary:
- survival and replacements;
- soil moisture distribution;
- pest/disease damage;
- discarded produce;
- input cost and energy.

Factorial model, where its assumptions are reasonably met:
Y = grand mean + block + mulch + irrigation delivery + mulch×irrigation + residual.

With four blocks at one property, this is an exploratory pilot. Report raw block-level data, treatment means, effect sizes, uncertainty intervals, and protocol deviations. Do not treat a non-significant result as evidence of equivalence. Determine a larger multi-site sample using pilot variance and an explicit minimum relevant effect.

Analyse by assigned treatment (intention-to-treat); retain failed plots and replacements. Missing observations stay missing with a reason; a verified observed zero is different from missing data.

## 6. Separate polyculture experiment

Do not add companion species to the factorial irrigation trial. That would confound the mulch and irrigation effects with species composition.

Run a separate matched polyculture trial with sole-crop comparators and calculate partial and total LER. Also measure labour, water, edible yield, crop quality, and habitat observations. A mixture that raises LER but substantially increases labour or irrigation is not automatically better.

## 7. Proposed development gates

These are provisional programme objectives to evaluate after a local baseline is available:

- water: at least 20% lower supplemental irrigation L/kg than a matched baseline, with edible yield no worse than 10% below baseline;
- food output: pursue at least 10% higher edible yield per gross bed m² against a matched conventional control without worsening water or labour intensity;
- labour: improve kg/hour relative to baseline; use 1.29 kg/hour only as a contextual reference from the 13-site Sydney/Wollongong study, not a Highveld standard;
- biodiversity: demonstrate a repeatable increase in standardized local observations, not a universal percentage target;
- resilience: reduce unplanned crop failures and document recovery across at least two seasonal cycles;
- soil: no deterioration in safety; demonstrate improvement only with repeat laboratory/field methods;
- safety: every edible zone passes a documented site-specific soil, water, botanical and handling review before harvest is represented as consumable.

These targets are not additive. A safety failure blocks edible qualification. A claimed improvement must be tested against a matched comparator and include uncertainty.

## 8. External context

McDougall et al. (2019 issue date; accepted 2018) studied 13 small urban gardens/farms in Sydney and Wollongong over one year. The study reported mean yield 5.94 kg/m², mean labour productivity 1.29 kg/hour, and substantial input/labour inefficiency. Its area, crop, climate, cost and management boundaries differ from Johannesburg; use it as context, not a target that can be directly transferred.

Acevedo-De-los-Ríos et al. (2025) reviewed 272 Global South urban-agriculture studies and highlighted differences in yield, water, energy and carbon across typologies, along with gaps in accounting for urban co-benefits.

The global agroforestry synthesis by Torralba et al. (2025) reported an overall positive average for ecosystem services and biodiversity, but with heterogeneous outcomes and some negative comparisons. It does not prove that any specific backyard guild will deliver the same effect.

## 9. Source links

- McDougall, R., Kristiansen, P., & Rader, R. (2019). Small-scale urban agriculture results in high yields but requires judicious management of inputs to achieve sustainability. PNAS. https://doi.org/10.1073/pnas.1809707115
- Acevedo-De-los-Ríos, A. et al. (2025). Environmental performance of urban agriculture in the global south. Environmental Impact Assessment Review 115, 108040. https://doi.org/10.1016/j.eiar.2025.108040
- Torralba et al. (2025). Enhancement of Agroecosystem Multifunctionality by Agroforestry: A Global Quantitative Summary. Global Change Biology. https://doi.org/10.1111/gcb.70234
- FAO Irrigation and Drainage Paper 56. https://www.fao.org/4/X0490E/x0490e00.htm
