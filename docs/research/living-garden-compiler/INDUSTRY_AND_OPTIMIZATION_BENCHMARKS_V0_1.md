# Living Garden Compiler — Industry Benchmark and Optimisation Design v0.1

Status: proposed benchmark architecture. No comparative performance is claimed.

## 1. Market and research landscape

LGC should complement proven specialist tools rather than pretend they do not exist.

### Edible-garden planning
GrowVeg Garden Planner publicly describes:
- layout planning for varied garden shapes and methods;
- locally tailored planting calendars using weather-station data;
- crop spacing, filters, succession planting and follow-on plans;
- crop rotation and a companion-planting feature described by the vendor as evidence-based;
- plant information, shopping lists and a garden journal.

GrowVeg also states that its companion-planting tool was built from analysis of 502 scientific studies. Treat this as a vendor-reported methodology claim until the study corpus, inclusion criteria, effect extraction, species coverage, contradictory findings and update process are independently audited. The correct response is to benchmark our evidence records and recommendation accuracy against the same documented plant-pair cases, not to claim that evidence-based companion planting is absent from the market.

Source: https://www.growveg.com/garden-planner-intro.aspx

This is a strong direct comparator for usability, edible-garden planning, crop calendars and horticultural content. LGC should not claim superior crop coverage or companion-planting accuracy without auditing the plant database and testing recommendations against the same cases.

### Professional landscape architecture
Vectorworks Landmark publicly describes:
- GIS, survey and drone-derived site context;
- 2D/3D modelling and sun/shade, slope and drainage analysis;
- planting schedules, quantity take-offs and construction documents;
- grading, irrigation design, water budgeting and rainwater/infiltration analysis;
- sustainability analysis including vendor-described biodiversity-net-gain, biomass-density, urban-heat and permeability workflows;
- quality assurance and site-condition data.

Sources:
- https://www.vectorworks.net/en-US/landmark/capabilities
- https://www.vectorworks.net/en-US/start/landscape-cad

This is a strong professional comparator for site geometry, visualization, documentation, irrigation and environmental/site-performance analysis. LGC should not rebuild a full CAD/BIM/3D authoring environment in v0.x. Benchmark on integration and measured household outcomes, not on CAD feature count.

### AR and consumer landscape visualization
iScape publicly describes photo-based 2D/3D augmented-reality landscape visualization, object libraries, design sharing, inventory and proposal generation.

Source: https://www.iscapeit.com/

This is a strong comparator for visualization and client communication. LGC should integrate with or export to visualization tools rather than spend early effort recreating their presentation capabilities.

## 2. The defensible differentiation

The proposed differentiator is not "more features." It is an evidence-qualified closed loop:

1. define household functions and preferences;
2. survey site conditions and uncertainty;
3. enforce legal, safety, geometric and resource constraints;
4. generate alternative layouts and seasonal schedules;
5. declare what is modelled versus measured;
6. retain observations, costs, failures and decisions;
7. compare the realized garden against matched baselines;
8. update recommendations only when evidence supports the change.

Most design tools are valuable at planning, visualization, scheduling or construction documentation. LGC's research question is whether a shared evidence and measurement layer can connect design decisions to realized ecological and household outcomes.

This is a hypothesis about a complementary product category, not a verified claim that existing products lack every such capability.

## 3. Compiler decision variables

For a site divided into zones z and seasonal periods t, define candidate decisions such as:

- plant taxon/cultivar/accession selected for each zone and period;
- number/density and spatial placement;
- annual crop cohort and sowing/transplant window;
- perennial planting and establishment year;
- bed, trellis, path, tank, compost and shade structures;
- irrigation method and hydrozone;
- mulch/soil-cover choice;
- management actions and labour allocation.

Use a time-expanded site graph. Edges represent adjacency, shade, water flow, access, pollinator/habitat connectivity or documented plant-interaction hypotheses. Each edge is typed and its evidence status retained.

## 4. Feasibility constraints

Feasibility precedes optimization. A candidate design is rejected or explicitly qualified when it violates a hard constraint.

### Physical and spatial
- site boundary and usable area;
- access, paths, reach and maintenance clearance;
- mature canopy and root-zone envelope;
- structural setbacks, utilities and safe drainage;
- sun/shade by season and time;
- slope, runoff, ponding, wind and frost pockets.

### Agronomic
- crop/cultivar suitability for temperature, frost, photoperiod, soil, water and season;
- planting density and mature size;
- crop rotation and disease-host constraints;
- water demand within a declared allocation;
- soil/media and irrigation-water suitability;
- pollination, support, rooting depth and harvest access where applicable.

### Legal, ecological and safety
- botanical identity and accession provenance;
- current local legal/invasive-species status;
- site-specific soil and water qualification before edible-harvest approval;
- toxicity, allergen, pet/child exposure and handling constraints where material;
- permission/attribution constraints for traditional knowledge and sensitive species locations.

### Household and economics
- budget and capital limits;
- labour availability and skill;
- accessibility and user preferences;
- acceptable maintenance and replacement burden;
- availability of verified seed/plant stock and suitable materials.

Unknown safety or legal status must not be treated as a pass. Experimental candidates may be shown separately from production recommendations, with containment and review requirements.

## 5. Multi-objective formulation

Do not collapse all outcomes into one arbitrary score.

Maximize or improve:
- edible harvest and household-use alignment;
- nutrient output and dietary variety;
- seasonal harvest continuity;
- native habitat resources and structural diversity;
- shade and thermal comfort;
- stormwater infiltration/retention;
- soil condition where validated;
- resilience and recovery.

Minimize:
- supplemental irrigation and constrained water withdrawals;
- labour hours and task complexity;
- establishment and recurring cost;
- purchased inputs and embodied energy;
- crop-failure risk and replacement burden;
- unresolved evidence/safety exposure.

Return a Pareto set with transparent trade-offs. Household preference weights may select among feasible alternatives, but the system must retain and display the original indicators and hard constraints.

## 6. Robust optimization under uncertainty

Use scenarios rather than a single optimistic point estimate:
- typical, dry/hot, wet/disease-pressure and frost-stress seasons;
- plausible variation in rainfall, ETo, Kc, planting dates and soil water-holding capacity;
- cultivar performance uncertainty and seed-lot variability;
- establishment failure and replacement;
- price and supply variation.

Report expected and adverse-case outcomes. Consider worst-decile or CVaR-style outcomes for water autonomy, harvest reliability and cost. Do not optimize for average yield while hiding catastrophic seasonal failure.

For perennials, evaluate establishment, canopy development, first productive year, mature production and replacement over a multi-year horizon. Annual and perennial systems must not be compared as if they have equal time-to-production.

## 7. Algorithm strategy

### Baseline 0 — deterministic rules
A transparent rule engine filters legally and physically infeasible candidates, then generates a human-readable layout and calendar. This is the minimum benchmark.

### Baseline 1 — constructive heuristic
Greedy or local-search layout and crop-succession algorithms, with explicit constraints and repeatable seeds.

### Candidate 2 — exact small-instance solver
Use CP-SAT or mixed-integer optimization on small, discretized instances to produce a reference optimum or bound. This establishes whether heuristic gaps are meaningful.

### Candidate 3 — multi-objective evolutionary search
Evaluate NSGA-II or a comparable algorithm for nonlinear, nonconvex layout and seasonal trade-offs. Compare using identical candidate libraries, constraint checks, runtime and objective evaluations.

### Later — model-assisted discovery
Bayesian optimization may prioritize field experiments where uncertainty and information gain justify it. Reinforcement learning is not a default choice: first show that sequential decisions cannot be handled by simpler optimization and a documented state/action model.

### LLM boundary
An LLM may translate household language into candidate requirements, explain alternatives and summarize records. It may not approve safety/legal gates, invent botanical facts, silently choose unsupported plant interactions, or authorize physical intervention. Deterministic validation and human review remain authoritative.

## 8. Proposed benchmark suite

### LGC-FEAS — feasibility and safety
- hard-constraint violation rate;
- unassessed/unknown constraints correctly surfaced;
- legal and safety gate coverage;
- constraint traceability and reproducibility.

Proposed gate: zero known hard-constraint violations; 100% of required constraints have a recorded state and source. Unknown is not a pass.

### LGC-OPT — multi-objective design quality
- Pareto hypervolume with a pre-registered reference point and normalized objectives;
- inverted generational distance where a reference front exists;
- constraint violation and diversity of designs;
- runtime and objective-evaluation budget.

Proposed target after a stable baseline exists: >=10% hypervolume improvement over the strongest matched baseline at equal evaluation budget, with no increase in hard-constraint violations. Treat this as an exploratory target, not a universal quality guarantee.

### LGC-ROBUST — seasonal resilience
- worst-decile edible output;
- harvestable days and seasonal coverage;
- crop failure / replacement rate;
- water autonomy and unmet demand;
- variability across weather years and held-out sites.

### LGC-RESOURCE — inputs and productivity
- supplemental irrigation L/kg edible harvest;
- output per labour hour with complete labour accounting;
- cost per edible kg and household consumption displacement;
- purchased water, energy, growing media and nutrients;
- land-use efficiency using matched crop comparators.

### LGC-EVIDENCE — recommendation traceability
- fraction of claims with source/provenance and conditions;
- fraction of unknown claims correctly left unknown;
- contradictory evidence surfaced;
- versioned source and recommendation history;
- measured / modelled / traditional-use / hypothesis distinction preserved after export.

Proposed target: 100% traceability for claims that drive a planting or safety decision.

### LGC-PRED — prediction accuracy and calibration
- crop yield and water-demand error on held-out cohorts;
- prediction interval coverage and width;
- calibration by crop, season, property and growing system;
- error under data missingness and out-of-distribution conditions.

Proposed statistical target: a nominal 90% prediction interval should achieve coverage compatible with 90% on held-out data, with uncertainty bounds and stratified reporting. This is not meaningful until adequate independent observations exist.

### LGC-TRANSFER — external validity
- performance on held-out properties, microclimates and seasons;
- calibration effort required after transfer;
- performance degradation and abstention rate under missing site information.

### LGC-OPS — actual household utility
- installation cost and time;
- recurring labour and maintenance;
- edible output actually consumed;
- accessibility, usability and satisfaction;
- plant replacement and failures;
- proportion of household needs plausibly displaced by the garden.

## 9. Head-to-head benchmark design

Every comparator receives:
- the same site geometry and measured site inputs;
- the same species/cultivar candidate set where the tool permits;
- the same household requirements and budget;
- the same water and labour limits;
- the same weather scenarios;
- the same implementation time and optimization budget.

Compare:
1. manual expert design;
2. rule-based edible-garden planner;
3. conventional landscape-design workflow;
4. deterministic LGC baseline;
5. optimized LGC.

Do not penalize a professional CAD tool for not being an agronomic optimizer. Compare specialist functions on their own tasks, then compare integrated realized outcomes on a shared physical site.

For commercial tools, distinguish vendor-described capabilities from independently verified performance. Audit source quality, local species coverage, geographic climate applicability and export interoperability before scoring.

## 10. Proposed field-performance gates

Retain the separate experimental targets from BENCHMARK_PROTOCOL_V0_1.md:
- explore >=20% less supplemental irrigation per kg than matched baseline;
- edible yield no worse than 10% below matched baseline;
- explore >=10% greater edible yield per gross bed m² without worsening water/labour/safety;
- measure labour using complete task logs;
- demonstrate repeatable biodiversity observations under standardized effort;
- validate soil change with comparable lab/method/depth and multi-season baseline.

These targets must be revised using local pilot variance, minimum relevant effect sizes and measurement uncertainty. They are not achieved values or industry standards.

## 11. Interoperability and scope discipline

Do not rebuild mature visualization, CAD, GIS or weather infrastructure in v0.x.

Prefer open exports and adapters:
- GeoJSON for zones, beds and site features;
- CSV/Parquet for observations and trial logs;
- ICS/CSV for seasonal operations;
- DXF/SVG/PDF for layout handoff;
- GLTF for optional 3D visualization;
- stable JSON schema for plants, cohorts, interventions and evidence.

Keep core computation local/offline-capable. Do not require a proprietary cloud account or sensors for ordinary operation.

## 12. Immediate work sequence

1. Freeze the measurement and evidence data contract.
2. Implement deterministic feasibility checks before optimization.
3. Build a small synthetic site fixture with known geometry and constraints.
4. Implement a rule-based layout baseline.
5. Add an exact solver for small test sites and compare heuristic gaps.
6. Build weather/resource scenario fixtures with uncertainty.
7. Only then evaluate evolutionary or model-assisted optimizers.
8. Validate predictions against independent field seasons and properties.

## 13. Sources

- GrowVeg Garden Planner official capabilities and vendor-described companion-planting method: https://www.growveg.com/garden-planner-intro.aspx\n- GrowVeg companion-planting methodology statement: https://www.growveg.com/garden-planner-intro.aspx/gardenplanner/
- Vectorworks Landmark official capabilities: https://www.vectorworks.net/en-US/landmark/capabilities
- Vectorworks landscape CAD overview: https://www.vectorworks.net/en-US/start/landscape-cad
- iScape official product capabilities: https://www.iscapeit.com/
- Global South urban agriculture review (2025): https://doi.org/10.1016/j.eiar.2025.108040
- Agroforestry ecosystem-service synthesis (2025): https://doi.org/10.1111/gcb.70234
