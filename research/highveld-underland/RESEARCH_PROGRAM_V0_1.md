# Highveld Underland Research Programme v0.1

## Research question

Can an urban district combine open-air ecological restoration, desirable shallow earth-sheltered civic space, and selected deep infrastructure while outperforming a matched surface-first alternative on whole-life outcomes without compromising daylight, nature access, public life, safety, or equity?

## Workstreams

### HU-R01 — Subsurface and ground-truth intelligence

Build a versioned 3D model of geology, geotechnical units, mine workings, shafts, stopes, backfill, groundwater, contamination, gas/radon risk, dolomite where present, historic subsidence, and uncertainty. Integrate mine plans only with source quality and positional confidence. No interpolated map is treated as an observation.

Outputs: evidence-backed ground model; no-go/conditional zones; confidence coverage; groundwater scenarios; investigation plan; monitoring requirements.

### HU-R02 — Ecological baseline and restoration

Map ecosystem type, condition, protected areas, wetlands, riparian zones, soil, invasive species, habitat corridors, species records, and disturbance history. Establish reference communities and local-provenance planting strategy. Protect naturally open grassland from indiscriminate tree planting.

Outputs: ecological constraints, baseline condition, restoration plan, connectivity metrics, maintenance and monitoring plan.

### HU-R03 — Daylight and human-environment engineering

Model annual daylight, direct sun, glare, sky view, court geometry, daylight shafts, light-pipe/heliostat options, thermal gains, and electric-lighting interaction. Separate natural daylight from electric light. Study visual connection, acoustics, air quality, humidity, thermal comfort, perceived enclosure, and outdoor access.

Outputs: annual daylight maps; person-hour coverage; glare/overheating risk; daylight-court typologies; room-level suitability classes.

### HU-R04 — Urban design and accessibility

Generate four matched district options. Analyze public-realm continuity, walking/cycling networks, step-free routes, public transport access, wayfinding, service access, emergency access, and civic destinations.

Outputs: section plans; district typologies; route graphs; accessibility audits; public-space programme; phasing strategy.

### HU-R05 — Water-sensitive district systems

Model catchments, rainfall, runoff, water quality, infiltration suitability, groundwater interaction, storage, lawful supply, wastewater, reuse, drought demand, fire reserve, and ecological flows. Infiltration is prohibited where contamination, mine workings, or ground instability make it unsafe.

Outputs: seasonal and drought mass balances; treatment train; flood strategy; water-quality plan; monitoring and authorisation register.

### HU-R06 — Energy, carbon, and materials

Compare above-ground and underground options using common whole-life boundaries. Include excavation, spoil processing, retaining, waterproofing, concrete, steel, plant, lighting, ventilation, pumping, dehumidification, transport, replacement, and end of life.

Outputs: end-use energy model; whole-life carbon; sensitivity to grid mix, occupancy, tariffs and maintenance; material reuse plan; embodied-carbon uncertainty.

### HU-R07 — Safety, resilience, and operations

Develop hazard analyses for fire/smoke, flood, groundwater ingress, mine-water, gas/radon, power loss, ventilation failure, lift failure, communications loss, and evacuation. Define service compartments, safe degraded modes, independent egress, emergency response, maintainability, and drills.

Outputs: hazard register; safety requirements; dependency graph; degraded-mode specifications; test and drill plans; asset replacement strategy.

### HU-R08 — Social value, equity, and governance

Co-design with residents, local communities, disability advocates, municipal services, ecology groups, and emergency responders. Study affordability, displacement, public access, perceived safety, privacy, surveillance risk, operating costs, and who controls the underground assets.

Outputs: participation record; public-access and affordability principles; privacy threat model; governance and stewardship model; post-occupancy protocol.

### HU-R09 — Reproducible computational evaluation

Use deterministic, versioned pipelines for geometry, network analysis, daylight orchestration, water/energy balances, quantity take-off, and Pareto comparison. Keep specialist engines authoritative for their domains.

Outputs: frozen fixtures, independent oracles, sensitivity reports, evidence bundles, and reproducible design comparisons.

## Existing Symtropy capability and reuse boundary

The current repository already contains adjacent components. Reuse should be evaluated before creating another engine:

- **symtropy-terrain** (crates/domains/symtropy-terrain): a Bevy/Rapier voxel terrain system with excavation/weathering events and substrate labels including bedrock, dolomite, pyrite tailings, and quartzite. This is useful for interactive terrain/excavation prototypes. It is not an engineering geological ground model, surveyed mine-plan reconciliation, calibrated geomechanics, a hydrogeological model, or a construction safety case.
- **symtropy-basin** (crates/domains/symtropy-basin): a deterministic reference model with water, soil, atmosphere, heat, toxin, radiation, erosion, root-intrusion, and infrastructure state. Its default state variables are model parameters, not Johannesburg field measurements or a validated ecological/hydrological forecast.
- **symtropy-math / symtropy-physics**: possible foundations for geometry and physical interaction, subject to exact use-case and numerical qualification.

The first courtyard prototype is deliberately standalone and dependency-free. It must not be coupled to the voxel terrain renderer or basin model until contracts, units, source provenance, and validation boundaries are explicit. The next step is adapters and evidence contracts around proven capabilities, not a duplicate terrain or ecology engine.

## System roles

- **Symtropy:** deterministic geometry, simulation orchestration, numerical fixtures, sensitivity analysis, and reproducible evaluation.
- **Symthaea:** design exploration, constraint reasoning, scenario generation, human-factors hypotheses, and decision support. It cannot authorize construction or override hard constraints.
- **Mycelix:** identity, permissions, provenance, stewardship, governance, and decision audit. Consensus is not physical truth.
- **Sol-Atlas:** spatial evidence, geometry, georeferencing, maps, route graphs, and spatial provenance. Its integration is proposed until implemented and verified.
- **Luminous Platform:** design-to-asset digital thread, versioned requirements, configuration, commissioning and operational evidence.

## Execution plan — do not wait for CI runners

### Sprint 0 — Research contract

1. Freeze the common programme and comparator assumptions.
2. Define coordinate reference system, vertical datum, units, time basis, and missing-data semantics.
3. Create a source register for mine records, geological maps, ecological layers, hydrology, climate, cadastral and transport data.
4. Separate authoritative observations, derived layers, interpretations, and assumptions.
5. Freeze benchmark IDs, fixtures, expected outputs, and claim ceilings.

### Sprint 1 — Deterministic analytical fixtures

1. Analytic court geometry, sky-view, and single-position direct-sun fixtures (HU-DAY-001 prototype started).
2. Single-event runoff capture/storage mass-balance fixtures (HU-WATER-001 prototype started).
3. Route-network distance and step-free path fixtures.
4. Seasonal catchment and drought water-balance fixtures.
5. Cut/fill fixtures on analytic surfaces.
6. End-use energy and carbon boundary fixtures.
7. Hard-gate negative controls for mine void, contamination, flood, and ecological no-go zones.

### Sprint 2 — Cross-tool validation

1. Compare spatial outputs with QGIS/GDAL and authoritative source layers.
2. Compare daylight results with an IES LM-83-23-compatible engine.
3. Compare energy and thermal outputs with a validated building-physics tool.
4. Compare water outputs with an independent hydrology/hydraulic model.
5. Record solver versions, tolerances, and discrepancies; do not tune away unexplained error.

### Sprint 3 — District options

Generate A–D using one shared programme and one site data package. Publish Pareto fronts and trade-off vectors. Retain rejected options and reasons.

### Sprint 4 — Real-site qualification

Only after G0 parcel identity, legal access, environmental screening, mine-record reconciliation, and survey access: commission appropriate geotechnical, hydrogeological, ecological, contamination, transport, and utility investigations through qualified South African professionals.

### Sprint 5 — Pilot and operation

Start with one daylight-court/public-space demonstrator on a low-risk, disturbed site. Measure seasonal comfort, daylight, air quality, energy, water, maintenance, accessibility, and user experience before scaling.

## Data contracts

Prefer open, documented exchange formats:
- GeoPackage / GeoJSON for vector geospatial data;
- GeoTIFF / Cloud Optimized GeoTIFF for rasters;
- IFC for building information;
- glTF for visualization assets;
- CSV / Parquet for time series;
- JSON Schema for evidence records.

Every spatial dataset declares CRS, vertical datum, resolution, coverage, epoch, source, license, uncertainty, and transformations. Every sensor dataset declares calibration, location, sampling, uptime, missing-data policy, and responsible party.

## Risks and stop conditions

Stop or re-scope if:
- the proposed footprint intersects uncertain mine workings that cannot be investigated or avoided;
- groundwater, mine-water, contamination, or subsidence risk cannot be bounded;
- priority habitat loss is unavoidable or the mitigation case is weak;
- the surface-first comparator performs better after full life-cycle accounting;
- daylight and outdoor access targets cannot be achieved in occupied spaces;
- ventilation, smoke control, egress, flood protection, or emergency response are not independently credible;
- public access, affordability, or community legitimacy is absent.

## Research claim ceiling

A model can reject a bad option or prioritize investigation. It cannot certify a site, prove human health benefits, establish legal rights, replace professional design, or prove operational performance. Each claim advances only through the qualification ladder in BENCHMARKS_V0_1.md.
