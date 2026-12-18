# Mountainheart Research Programme v0.1

## Research question

Can a mountain estate be designed as a coupled socio-ecological and engineered system—maximizing durable human value while minimizing terrain intervention, ecological loss, whole-life carbon, water stress, and operational fragility—and can every important design claim be traced to reproducible evidence?

## Seven workstreams

### MH-R01 — Geological Intelligence Engine
Transform site observations into a versioned ground model with explicit confidence and uncertainty. Inputs: geological maps, remote sensing, topography, walkover, boreholes, test pits, geophysics, groundwater, laboratory results, historic slope / erosion evidence. Outputs: material units, discontinuities, weathering, groundwater envelopes, geohazard zones, foundation / excavation hypotheses, uncertainty map, source traceability.

### MH-R02 — Terrain-Adaptive Architecture Optimizer
Generate and compare massing against common hard constraints and performance models. Inputs: survey surface, cadastral boundary, buildable zones, slope, aspect, access, views, buffers, programme, climate, service corridors. Outputs: option geometry, cut/fill, retaining demand, access/service lengths, solar/view metrics, floor areas, uncertainty. Use constrained multiobjective optimization and Pareto fronts; statutory, life-safety, and ecological hard constraints are never traded away.

### MH-R03 — Subterranean Environmental Engineering
Test whether embedded spaces can be safe, dry, healthy, maintainable, and pleasant. Variables: soil/rock contact, thermal lag, moisture transport, waterproofing, groundwater, radon, ventilation, smoke control, fire separation, egress, daylight, acoustics, and maintenance access. Earth sheltering is not automatically energy-efficient.

### MH-R04 — Regenerative Hydrology
Model catchments and water systems over seasonal and drought conditions: rainfall/runoff, infiltration, recharge, streamflow, lawful abstraction, storage, domestic demand, irrigation, pools, fire reserve, wastewater, reuse, stormwater, erosion, ecological flow. Mass balance must close within declared tolerance; rights and physical yield remain separate.

### MH-R05 — Adaptive Spatial Architecture
Treat multi-mode rooms as operational systems. Each mode specifies capacity, furniture/equipment, setup/teardown time, accessible circulation, acoustics, thermal / ventilation loads, power/data, fire/egress, staffing, and storage.

### MH-R06 — Mountainheart Evidence Graph
Link claims to design versions, source observations, calculations, reviews, construction, commissioning, and operation. Provenance, status, uncertainty, supersession, revocation, and dependency invalidation are explicit.

### MH-R07 — Circular Mountain Construction
Reduce lifecycle impacts through terrain-sensitive construction and reversible assemblies. Study excavated material characterization/reuse, local stone, timber sourcing, low-carbon concrete, modularity, repair, disassembly, replacement cycles, logistics, waste, and transport.

## Computational pipeline

1. Site identity: cadastral boundary, title, coordinate reference system, vertical datum.
2. Observation ingestion: source files, survey metadata, date, instrument, method, responsible party, checksum.
3. Ground / water / ecology models: separate source observations from interpretations and derived surfaces.
4. Constraint synthesis: hard no-go, conditional, and preferred zones with reason codes.
5. Parametric design: generate four strategies from one functional brief.
6. Engineering orchestration: specialist tools for geotechnical, structural, energy, daylight, water, fire, access, and carbon.
7. Multiobjective analysis: Pareto trade-offs, sensitivity, uncertainty, robustness.
8. Independent verification: recompute key quantities and challenge assumptions.
9. Decision record: preserve alternatives, rejected options, evidence gaps, and rationale.
10. Operational learning: compare predictions with measured performance.

## Paradigm shift — optimize the mountain, not just the building

Identify ecological and hydrological functions; establish ground-model confidence; identify the least damaging feasible envelope; optimize access and infrastructure before building placement; fit the programme into that envelope; compare experience and lifecycle outcomes. The mountain is not a blank canvas.

## Optimization formulation

Minimize whole-life GHG emissions; risk-adjusted capital and lifecycle cost; cut/fill and retaining intervention; disturbed priority habitat; potable-water stress; operational energy and critical-service fragility; maintenance burden.

Maximize validated functional utility; daylight and outdoor usability; accessibility and wayfinding; ecological restoration and connectivity; repairability and adaptability; robustness under climate, tariff, occupancy, and supply-chain scenarios.

Subject to legal/planning requirements; environmental authorisations and protected-area constraints; water-use rights and ecological flows; structural/geotechnical safety; fire, egress, accessibility, health, and building regulations; budget, logistics, and operational capability.

Do not publish one composite score until normalization, weights, stakeholder values, and sensitivity are justified. Keep Pareto alternatives visible.

## Validation ladder

- **L0 contract:** schemas, units, coordinate systems, null handling, provenance, malformed-input rejection.
- **L1 analytical fixtures:** planes, slopes, catchments, energy balances, geometric quantities with known answers.
- **L2 numerical convergence:** mesh/timestep refinement, solver tolerances, conservation.
- **L3 independent implementation:** compare against independent oracle or trusted specialist software.
- **L4 real-site validation:** survey and monitoring data with independent professional review.
- **L5 construction validation:** compare predicted quantities and ground conditions with as-built records.
- **L6 operational validation:** measured energy, water, comfort, maintenance, ecological outcomes over defined periods.

Queued, skipped, or synthetic-only tests are not real-site validation.

## Near-term execution

1. Build machine-readable property evidence request and hard-gate register.
2. Define common accommodation schedule and area boundary.
3. Obtain exact parcel and survey data for leading candidate.
4. Define open terrain / hydrology / ecology data contracts.
5. Create analytical fixtures for cut/fill, slope, solar exposure, and water balance.
6. Generate four design alternatives with identical assumptions.
7. Establish cost and whole-life carbon baselines with local professionals.
8. Commission specialist investigations only after legal and environmental screening.

## Tooling boundaries

Rust suits deterministic geometry, typed contracts, optimization orchestration, and reproducible evaluation. Prefer open exchange formats where practical: GeoJSON, GeoPackage, GeoTIFF/COG, IFC, glTF, CSV/Parquet, JSON Schema. Do not replace QGIS/GDAL, BIM authoring, structural/geotechnical packages, building-physics tools, or qualified professional judgement.

Every run should record tool identity/version/configuration, input and output digests, units, coordinate reference systems, and uncertainty.