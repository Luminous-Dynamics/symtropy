# Culina lifecycle functional unit — research and design note

**Research cut:** 17 December 2026  
**Tracking issue:** [KITCHEN-LIFECYCLE-SERVICE-FU-001 #8197](https://github.com/Luminous-Dynamics/symtropy/issues/8197)  
**Parent:** [CULINA-SERVICE-BENCHMARK-VALIDITY-001 #8192](https://github.com/Luminous-Dynamics/symtropy/issues/8192)  
**Contract:** `lifecycle-service-fu.json`  
**Status:** draft, synthetic contract only; no product inventory data or physical runs.

## 1. Research finding: "per meal" is already an emerging LCA unit

A June 2026 cradle-to-grave study compared gas, biogas, induction and halogen hobs using a scalable per-meal functional unit, Monte Carlo analysis and end-of-life scenarios. Its results highlight trade-offs between climate impact, energy, critical materials and maintenance rather than a universal winner. This is a direct precedent for the meal-service functional-unit strategy.

Source: Ipaki, Faregh and Moaddeli, *Eco-design strategies for household cooking appliances via life cycle assessment and Delphi study*, Journal of Engineering Research 14(2), June 2026, pp. 1858–1875. [DOI](https://doi.org/10.1016/j.jer.2025.11.005).

A separate freestanding-cooker LCA identifies use-phase electricity and manufacturing-stage electronics/metals as material contributors in the studied US product/system boundary. Its result is a reminder that regional electricity mix and exact appliance inventory can change the comparison. [Brahem et al., Procedia CIRP (2024)](https://doi.org/10.1016/j.procir.2024.02.025).

A 2024 kettle LCA examines 2,640 scenarios and finds repair/lifetime extension can reduce impacts by up to 35% in its modeled cases; the use phase contributes 48–64% in most analyzed scenarios. These are kettle-specific scenario results, not a kitchen-appliance universal. Failure timing, use intensity, repair route, lifetime extension and operating energy materially affect the outcome. [Study DOI](https://doi.org/10.1016/j.spc.2024.09.020).

## 2. Paradigm shift: compare delivered function over realized life

A component's embodied footprint is not a service result. A nameplate efficiency is not a household result. A planned appliance lifetime is not an observed lifetime.

Culina should compare matched, accepted meal services and allocate product/system lifecycle burdens across **realized or explicitly scenario-modelled accepted output**. This avoids the classic denominator traps:
- dividing by planned meals instead of accepted meals;
- assuming rated throughput is realized throughput;
- assuming the full design life is achieved;
- counting a food-loss/rejection stream as useful output;
- hiding cleaning, replacement, repair, consumables or downtime outside the boundary;
- double-counting a shared appliance/module across multiple meal workflows.

The protocol creates three nested functional units:
1. A named **meal service** with exact meal family, recipe/intent revision, portion count and acceptance protocol.
2. An **accepted serving** within that same meal family and portion/quality band.
3. A **service window** over a defined household-use period, with every allocated attempt and actual repair/replacement event retained.

Do not pool unlike meals or portion/quality bands just because they have the same mass.

## 3. Lifecycle vector, not one sustainability score

The initial vector keeps separate:
- climate impact;
- cumulative energy demand;
- water use and defensible regional water-scarcity impact;
- material/critical-resource demand;
- food loss and waste by disposition;
- repair, replacement and end-of-life outcomes;
- economic lifecycle cost per accepted meal.

Carbon is one impact category, not a proxy for all sustainability. ISO 14067:2018 is explicitly a product carbon-footprint standard for the climate-change category only; it does not evaluate other environmental or socio-economic dimensions. [ISO 14067](https://www.iso.org/standard/71206.html).

A defensible comparative LCA should follow applicable ISO 14040/14044 goal/scope, inventory, impact-assessment, interpretation and critical-review requirements. ISO 14044:2006 remains published/current with amendments after its 2022 review. [ISO 14044](https://www.iso.org/standard/38498.html). ISO 14071:2024 provides critical-review process and reviewer-competence guidance. [ISO 14071](https://www.iso.org/standard/86264.html).

Avoid hidden weighting. ISO/TS 14074:2022 describes requirements and guidance for normalization, weighting and interpretation, including documenting value choices. [ISO/TS 14074](https://committee.iso.org/standard/61117.html). Culina v0.1 prohibits a global weighted kitchen score.

## 4. Repairability is not an environmental result by itself

A repairable design is a hypothesis until the repair is executed with an exact part, qualified method, post-service verification and viable parts route. Modularity can add connectors, seals, leakage paths, manufacturing impacts or cleaning burden; a monolithic product can be difficult to repair. Neither architecture should receive a sustainability credit by label.

The protocol consumes:
- Symtropy #5890 for kitchen repairability, manual resilience and water/material accounting;
- Symthaea #10358 for appliance repair task evidence, parts, firmware support, repair/replacement and service lifetime;
- Symthaea #5705 for lifecycle and circular-manufacturing event semantics;
- Sol-Atlas #612/#694 for functional equivalence and household service over time;
- Symtropy #5919/#5922 for deterministic mass, water and electricity accounting;
- Symtropy #6031 for actual household cost per accepted serving.

No new repair database, LCA engine, resource ledger or product passport is proposed.

The European Commission opened a 3 November 2026 consultation on prospective horizontal repairability requirements. It explicitly asks about spare parts, repair/maintenance information, software/firmware, disassembly and reassembly. The consultation is open until 9 February 2027 and informs a possible delegated act, currently planned for 2027; this is a policy signal, not current South African law. [European Commission](https://environment.ec.europa.eu/news/commission-launches-consultation-easier-product-repairs-2026-11-03_en).

## 5. Required counterfactuals and uncertainty

The protocol requires at least short/central/long service-life cases, low/central/high accepted-service volume, repair vs no-repair vs module/product replacement, local historical/current/future electricity scenarios, and evidence-bound end-of-life pathways.

These are scenario slots, not preselected lifetime values. A Monte Carlo distribution must have a defensible source and correlation structure. Where that is unavailable, use deterministic scenario envelopes and label assumptions. Do not manufacture confidence intervals from arbitrary expert estimates.

Shared assets must be counted once. Allocation should use a transparent causal basis such as measured-use share, reserved capacity, time share or physical flow share. Economic allocation is not a permitted undisclosed primary basis. Alternative allocation bases should be sensitivity-tested when they could change the result.


## 6. Food-loss measurement must not be a diary-interface artifact

TU Berlin's 28 September 2026 DiFo 2.0 report found that almost 30% of digital household food-waste diary entries matched one of four quick-entry quantities (5, 15, 150 or 240 g). The project also reported that the way waste was recorded could influence results and that short interventions were difficult to attribute causally.

This does not invalidate household diaries, nor does it provide a correction factor. It shows that data-entry design, heaping, self-report and participant behaviour can affect the measured outcome.

Culina therefore separates directly weighed, assay-derived, self-reported, modelled and unknown waste values. Confirmatory mass-loss comparisons require scale identity, range/resolution, tare, calibration/check-weight evidence and stage/disposition identity. A quick-entry bucket stays self-reported unless a validated conversion method is separately provided. The study protocol should also record whether the act of tracking changed household behaviour.

Source: [TU Berlin / DiFo 2.0, 28 September 2026](https://www.tu.berlin/en/news/press-release/weniger-lebensmittelabfaelle-und-neue-fragen-fuer-die-forschung).

## 7. What would beat industry practice

A credible improvement is not merely a lower headline kg CO2e per appliance. It is an independently reviewed, geography-specific, meal-equivalent result that:
- uses exact product and module revisions;
- includes operating energy, water, food loss, cleaning, parts, repair, replacement and end-of-life within the declared boundary;
- divides by accepted meal output, not planned throughput;
- separates lifecycle categories and economic cost;
- quantifies uncertainty and allocation sensitivity;
- retains failed and indeterminate meal attempts;
- independently reviews any public comparative assertion.

The first target is **coverage and validity**, not a fabricated percentage reduction. Once matched incumbent inventories and accepted-service baselines exist, establish a minimum practically important difference through uncertainty/power analysis.

## 7. Claim ceiling

The JSON contract, schema and fixtures establish only a proposed accounting protocol. They do not provide an appliance inventory, environmental impact result, product lifetime, verified repair rate, actual recycling yield, food-waste reduction, cost saving, regulatory approval or physical performance. The Reference Kitchen profile remains unrun.
