---
title: Living Garden Compiler — paradigm shift and state-of-the-art comparison
version: 0.2
status: research-and-product-strategy
date: 2026-12-18
---

# Living Garden Compiler: from garden planner to proof-carrying landscape compiler

## Executive thesis

The opportunity is not to beat every garden-planning product at drawing, catalog breadth, or CAD feature count. It is to connect capabilities commonly split across products and disciplines:

**site evidence → admissible design space → multi-objective alternatives → build/maintenance instructions → measured outcomes → calibrated next design.**

Call this a *proof-carrying living landscape*. Every important recommendation carries:
- the observation or source that supports it;
- its spatial and temporal resolution;
- uncertainty and missing-data state;
- constraints that were checked;
- constraints that remain unassessed;
- a reproducible design/model version;
- a post-installation measurement plan.

The compiler must be able to say "not enough evidence to recommend" rather than silently filling gaps with generic assumptions.

## 1. What existing products already do well

This is a public-feature comparison based on product and standards documentation. It is not a controlled head-to-head performance evaluation.

| Product / system | Documented strengths | What LGC should not try to outspend them on | Differentiation opportunity |
|---|---|---|---|
| GrowVeg Garden Planner | Garden layout, weather-station-informed calendars, plant spacing, evidence-based companion planting, crop rotation, succession planting, shopping lists; vendor page reports 1M+ plans and 21,657 varieties across 408 crop/plant categories | Huge consumer crop catalogue, polished onboarding, generic calendar coverage | Preserve source, confidence, site constraints, local cultivar evidence and post-harvest outcomes per recommendation |
| Vectorworks Landmark | CAD/BIM landscape design, GIS, field/point-cloud context, terrain and grading, planting and tree preservation, irrigation/water budgeting, drainage, BNG/urban heat/permeability analysis, QA and schedules | Full CAD surface area, visual rendering fidelity, production drafting integrations | Compile constraints from evidence and link them to realized ecological/resource performance |
| Land F/X | CAD-integrated planting/irrigation; manufacturer catalogs; pipe sizing, flow/pressure calculations, valve/head layouts, plant schedules and detail libraries | A broad manufacturer catalogue, CAD integration and professional drafting automation | Connect hydraulic design assumptions to actual site water budgets, plant demand, sensor observations and measured performance |
| SITES | Formal performance-based sustainable-landscape rating framework with 18 prerequisites, a 200-point system and four certification levels | A certification/rating system, accredited review process or substitute for third-party certification | Provide auditable, machine-checkable evidence receipts and continuous monitoring that may support—but never replace—formal certification |
| ARC / South African research infrastructure | Local agronomy research for indigenous/traditional leafy vegetables; public agrometeorological observations and station information | Claiming authority over local cultivar performance or replacing agronomic institutions | Become a reusable evidence and trial layer that cites local science and explicitly marks agronomic data gaps |

Public product pages currently report GrowVeg's large plan/catalog scale and local weather-station calendar (vendor-reported, not independently audited); Vectorworks documents GIS/point-cloud, grading, irrigation, drainage and sustainability analysis; Land F/X documents CAD-integrated hydraulic sizing and catalogs; SITES defines a 200-point certification framework with prerequisites. ARC currently identifies local research needs in cultivation practices, water/fertilizer requirements and soil-water balance, while its agrometeorology programme reports a national station network. FAO-56 defines ETc from ETo and crop coefficients under standard, well-managed conditions. These sources establish feature overlap and upstream data opportunities, not comparative quality or market share.

## 2. The paradigm shifts

### 2.1 From drawing to compilation

A drawing is an output. A compilation is a controlled transformation from evidence and intent to a result that can be checked.

Proposed pipeline:

1. **Ingest:** surveyed boundary, coordinate-frame transform, utilities and structures, terrain/elevation, sunlight, soil, water source, climate station, species identity and local rules.
2. **Normalize:** units, datums, observation times, detection limits, spatial coverage, source provenance, taxonomic identifiers and uncertainty.
3. **Qualify:** reject malformed geometry, unverified species identity, incompatible site conditions, unsafe food-zone assumptions, unknown legal status and insufficient measurement coverage.
4. **Generate:** create feasible design alternatives; hard constraints cannot be traded away by an attractive objective score.
5. **Explain:** emit a constraint trace that shows which input and rule admitted, rejected or left each feature unresolved.
6. **Deploy:** produce a versioned bill of materials, establishment and maintenance schedule, irrigation zoning, sampling plan and construction handoff.
7. **Observe:** compare actual installation and outcome data with model predictions.
8. **Recompile:** update only parameters supported by new evidence; preserve prior versions and residuals.

### 2.2 From one "best garden" to a Pareto frontier

There is no universal best garden. A food garden, a pollinator habitat, a water-retention landscape and a low-maintenance regenerative yard have different objectives.

Expose a Pareto set across explicit metrics, for example:
- edible harvest (kg per net growing m² per season);
- supplemental irrigation (L per kg edible harvest and L per m² per season);
- establishment and maintenance labour (hours per season);
- lifecycle material/energy burden;
- stormwater retained or infiltrated per defined rainfall event;
- thermal exposure (degree-hours under a stated reference);
- native plant survival and phenological forage continuity;
- standardized pollinator observations per area and observation effort;
- soil carbon or other soil-health indicators with sampling uncertainty;
- lifecycle cost and replacement rate.

Never compress these into a single opaque "sustainability score". Present the trade-offs and evidence gaps. If a user chooses a priority, show how that selection changes the frontier.

### 2.3 From calendar recommendations to local causal evidence

Planting calendars are useful, but a calendar entry is not a guarantee. Distinguish:
- species-level evidence;
- cultivar-specific evidence;
- local agroecological-zone evidence;
- site-specific measured performance;
- observed performance in this garden.

For South African indigenous/traditional leafy vegetables, ARC identifies cultivation, planting/harvesting, water and fertilizer requirements, and soil-water balance as continuing research topics. That is a reason to make uncertainty visible and support well-designed trials—not to invent yield coefficients or declare a crop suitable everywhere.

### 2.4 From irrigation calculator to water-accountable landscape

Use an event- and compartment-aware water ledger rather than only annual demand totals:
- rainfall observed at a named station or on site;
- roof capture and first-flush loss;
- storage inflow, overflow and drawdown;
- irrigation delivered by zone;
- estimated crop evapotranspiration (ETc = Kc × ETo) with stage-specific Kc provenance;
- soil moisture by depth and sensor calibration;
- runoff, infiltration and drainage where measured;
- non-potable / potable source separation.

Separate measured litres from modelled ET, assumed application efficiency and inferred soil-water drawdown. FAO's ET framework is an accepted starting model, but site water balance and observed soil response remain necessary.

### 2.5 From ecological claims to service receipts

Treat every ecological service as a measured or explicitly modelled quantity, with a declared method and boundary. For example:
- "supports pollinators" becomes species/visitor observations, transect area, observation duration, weather, flower availability and season;
- "reduces heat" becomes before/after temperature or degree-hour difference, sensor height, shade exposure, reference point and uncertainty;
- "improves soil" becomes a repeated sampling protocol, depth, lab method, bulk density and confidence interval;
- "saves water" becomes instrumented and normalized comparisons with a defined baseline;
- "increases food security" cannot be inferred from garden yield alone; record harvest destination, household allocation or donated quantity only with consent and a suitable privacy model.

This is a move from attractive ecological narratives to auditable claims.

### 2.6 From single-use plan to adaptive living system

A garden changes. Trees mature, shade shifts, soils compact, pipes leak, households change and climate variability tests the design.

A design should contain:
- an initial state estimate;
- expected development envelopes;
- maintenance and pruning constraints;
- trigger conditions for review;
- sensor and sampling schedule;
- re-evaluation conditions;
- rollback or safe-intervention guidance.

LGC should optimize lifecycle performance, not only the installation-day layout.

## 3. Architecture boundaries

Keep ownership separate:
- **LGC:** parcel/site evidence, garden-specific geometry and keep-outs, botanical registry, human/site constraints, optimization, plans, measurement plan, evidence receipts, trial analysis.
- **Symtropy terrain:** terrain and spatial simulation substrates; consume versioned site/terrain snapshots where needed.
- **Symtropy ecology:** habitat fields, guilds, cohorts, flows, disturbance and ecological LOD. LGC should provide qualified design/intervention inputs, not reproduce the ecology runtime.
- **External authorities/labs:** legal boundary determination, invasive-species status, soil/water lab results, food safety, building permits and professional certification.
- **Human operator:** selects among Pareto alternatives and approves physical work.

A simulated scenario is MODEL_ESTIMATE. A sensor sample is MEASURED only within its instrument, calibration, coverage and timestamp limits. A rule engine cannot turn one into the other.

## 4. Benchmarks: prove superiority only where comparable

A fair comparison must freeze the same parcel geometry, features, plant palette, constraints, objective functions and computation/time budget for each system. Keep at least:
- manual expert design;
- simple rule-based placement;
- a current consumer planner for planting/layout tasks;
- CAD/GIS workflow for spatial/drafting tasks;
- hydraulic design baseline for irrigation tasks;
- LGC with optimization and evidence compilation.

Report task-specific performance. Do not compare an evidence compiler to a drawing tool on rendering quality and then claim overall superiority.

### Geometry and safety
- Zero false-CLEAR results on the frozen independent invalid/negative corpus.
- 100% agreement with a separately maintained GEOS oracle on supported valid geometry.
- False-BLOCKED rate reported separately; do not hide conservative over-blocking.
- Invalid geometry must be rejected, never repaired silently.
- Boundary touch, hole topology, multipart components, ring orientation, duplicate vertices, near-collinearity and scale are separate fixture classes.
- Publish supported geometry scope and predicate/construction tolerance separately.

### Design compilation
- 100% of hard constraints have an explicit state and provenance.
- Zero unassessed hard constraints treated as PASS.
- Zero known legal, safety or geometry blockers in any emitted build-ready plan.
- Every selected design is reproducible from versioned inputs, model version and seed.

### Optimization quality
- Compare Pareto hypervolume and spread under a fixed objective normalization, reference point, evaluation budget and seed set.
- Report feasibility rate, time-to-first-feasible, number of unique feasible designs and sensitivity to input perturbation.
- Initial research target: >=10% hypervolume improvement over the strongest matched rule-based baseline under the same budget. This is a target, not an achieved result.
- Never let a weighted objective compensate for a hard-constraint violation.

### Water and food
- Normalize by area, season duration, crop identity and harvestable fraction.
- Report kg edible harvest / net growing m² / season; L supplemental irrigation / m² / season; L / kg edible harvest; labour hours / kg.
- Research target: >=10% reduction in supplemental irrigation per kg relative to a matched baseline, with edible yield no more than 5% below baseline. Test this; do not claim it in advance.
- Publish crop failure, pest losses, rejected harvest and missing measurement rates.

### Ecological services
- Native plant survival by cohort and season.
- Flowering/forage continuity by month and observed plant taxa.
- Pollinator observation rate standardized per survey area, time and weather window.
- Stormwater retention/infiltration by rainfall event and antecedent soil condition.
- Thermal effect as sensor-grounded before/after degree-hours with reference placement.
- Soil indicators with repeated sampling, depth, lab method, and uncertainty.

### Predictive calibration and resilience
- Evaluate prediction intervals on held-out sites and seasons, not random rows from the same garden.
- A nominal 90% prediction interval should achieve 85–95% empirical coverage before being advertised as calibrated.
- Measure survival and recovery under heat/dry spells and time to recover after disturbance.
- Report prediction error by crop, season, soil class, site and measurement-quality tier.

## 5. Field-trial design

Do not let a complicated polyculture trial confound an irrigation claim.

**Water/mulch experiment:** randomized complete block, 2 × 2 factorial:
- mulch: absent / specified type and depth;
- irrigation: baseline / declared treatment;
- block by sunlight/soil gradient;
- pre-register primary outcomes, exclusions, harvest definition, loss handling and analysis;
- instrument irrigation by plot and record rainfall, soil water and harvest;
- replicate over at least two seasons if practical.

**Polyculture experiment:** separate LER trial:
- each component crop grown alone and in mixture;
- same time interval, area convention and harvest protocol;
- calculate LER from component relative yields;
- also report total edible output, labour, water, pest damage and crop failure;
- do not claim higher yield from LER alone when total kg/m² or resource burden worsens.

**Ecological co-benefits:** establish baseline transects and sensor locations before construction; use matched/reference areas and repeated seasonal observations. Register observation effort and instrument placement in the evidence ledger.

## 6. Industry comparison principles

LGC should complement tools that already lead in their native domains:
- ingest CAD/GIS/terrain outputs instead of reproducing full drafting;
- ingest hydraulic calculations but verify their water-budget assumptions against observations;
- link plant catalogs to accepted taxonomy and local legal/source checks;
- map relevant SITES-like criteria to evidence fields but never award or imply certification;
- use ARC and public agrometeorological information as upstream sources with source, station and date provenance.

The defensible advantage is the evidence loop and the honesty of its claims—not the breadth of a catalogue.

## 7. Go/no-go criteria for product claims

Do not claim:
- "better than SOTA" until a controlled matched benchmark exists;
- "water-saving" without metered baseline/treatment comparisons;
- "biodiversity-enhancing" without a declared observation protocol;
- "climate resilient" without stress/season tests;
- "food safe" based solely on software checks;
- "legally compliant" without jurisdiction-appropriate professional/authority evidence.

A successful compile means the proposed plan satisfies the modeled constraints. It does not prove the model is complete or the physical result will match.

## 8. Public source register

- GrowVeg Garden Planner features and vendor-reported scale: https://www.growveg.com/garden-planner-intro.aspx
- Vectorworks Landmark capabilities: https://www.vectorworks.net/en-GB/landmark/capabilities
- Land F/X Irrigation F/X: https://www.landfx.com/products/irrigationfx.html
- SITES: https://www.sustainablesites.org/
- ARC Indigenous/Traditional African Leafy Vegetables programme: https://www.arc.agric.za/arc-vopi/Pages/Crop%20Science/Indigenous-Crops.aspx
- ARC climate monitoring services: https://arc.agric.za/arc-iscw/Pages/Climate-Monitoring-Services.aspx
- ARC Agrometeorology: https://agromet.agrisa.co.za/
- FAO crop evapotranspiration (FAO-56): https://www.fao.org/4/X0490E/x0490e0a.htm
- Global South urban agriculture review (2025): https://doi.org/10.1016/j.eiar.2025.108040
