# LITHOS-MAT-001 — Geological and Recovered Material Intelligence

**Version:** 0.1.0  
**Status:** research specification  
**Parent:** LITHOS-FORM-002

## 1. Research proposition

A stone block should be represented as an individually identified, measured, condition-bearing component with a lifecycle—not merely as "sandstone", "granite", or a surface finish.

The material system should connect:

`Source → Specimen/Lot → Scan → Component → Test → Cut/Process → Assembly → Inspection → Repair → Recovery/Reuse`

This lets actual geological geometry and recovered stock influence architectural composition, while ensuring that visual patterns never substitute for mechanical tests or professional engineering.

## 2. Current state of practice

- A 2025 stone-reuse prototype demonstrated digital inventory from LiDAR scans, point clouds, meshing and the nesting of new portal components into existing stone geometry. It also documented the effort involved in registering different scan views and converting point clouds to usable surfaces. In that specific prototype, the explored recutting approach used slightly less than half of the stock stone, with the balance becoming offcuts/slurry. This is an informative benchmark case, not a universal material-yield baseline. https://doi.org/10.1007/s44150-025-00149-z
- A 2025 review of material passports identifies fragmentation, interoperability, incomplete lifecycle data and limited procurement integration as continuing barriers. https://doi.org/10.1016/j.spc.2024.12.021
- Costa, Hoolahan and Charef (2025) recommend prioritizing whole-building reuse, pre-demolition audits, deconstruction, standardized data, lifecycle passports and incorporation of recovered materials. Their interviews and consultation process included more than 50 practitioners and academics. https://doi.org/10.1038/s44296-025-00079-3
- ISO 20887:2020, reviewed and confirmed in 2025, provides principles and guidance for design for disassembly and adaptability across buildings, infrastructure and constituent parts. It intentionally does not set universal performance levels. https://www.iso.org/standard/69370.html
- RICS Whole Life Carbon Assessment, 2nd edition, provides a recognized basis for embodied and operational carbon accounting across the asset lifecycle. https://www.rics.org/profession-standards/rics-standards-and-guidance/sector-standards/construction-standards/whole-life-carbon-assessment

## 3. Paradigm shifts

| Conventional material schedule | LITHOS-MAT direction |
|---|---|
| Material type label | Individual component identity and provenance |
| Nominal dimensions | Calibrated as-found geometry and uncertainty |
| Aesthetic vein pattern | Spatially registered geological feature map |
| Supplier strength value | Test method, specimen, laboratory, date and scope |
| New stone stock | Existing/recovered component stock as a design input |
| Offcut disposal | Searchable remnant inventory and second-use pathways |
| Fixed material passport | Lifecycle passport updated by verified events |
| "Natural" equals sustainable | Whole-life impacts, sourcing and recovery evidenced separately |

## 4. Data architecture

The system must distinguish these objects:

1. **Material family** — geological or manufactured class, with classification and known variability.
2. **Source / lot** — quarry, supplier, previous building, salvage batch or reclaimed stock source.
3. **Specimen** — a sample tested or petrographically examined; it is not automatically representative of every block.
4. **Component** — an individually identified physical block/panel/element with its own scan, condition and use history.
5. **Scan artifact** — original point cloud or image set, calibration, registration and uncertainty.
6. **Geometric derivative** — mesh, surface or B-rep derived from the raw scan, with its own processing lineage and error.
7. **Test result** — laboratory or in-situ result linked to specimen/component, method, standard, test conditions and scope.
8. **Processing event** — cut, drill, polish, repair, treatment, transport, installation or removal.
9. **Assembly** — component plus connectors, bedding/mortar, anchors, sealants, adjacent materials and load/weather roles.
10. **Lifecycle event** — inspection, damage, repair, replacement, deconstruction, storage or reuse.

A family-level value must never silently be copied to every component. Record whether a value is measured on the component, measured on a representative specimen/lot, declared by a supplier, inferred from a generic database, or unknown.

## 4A. Passport evidence state is not use qualification

The passport's overall VERIFIED state describes the completeness and provenance of the **record**, not the suitability of a component for a structural or architectural role.

Required evidence is record-kind-specific:

- **Material family:** verified classification with the appropriate petrographic evidence.
- **Source lot:** verified identity plus traceable source and chain-of-custody record.
- **Specimen:** verified identity/provenance plus a scoped, documented test result. Both PASS and FAIL are valid evidence of what the test found.
- **Individual component:** verified identity/provenance, raw scan with registration error, and completed condition inspection. A material test may be attached but is not a universal prerequisite for every component record.

A failed test must remain visible. It does not make the record itself unverified; it may make a proposed use unacceptable. Conversely, a passing test does not by itself qualify every use. Structural bearing, retaining, cladding, paving, anchor and other roles require separate, role-specific properties, applicable test methods, design assumptions, connection details and qualified professional review.

## 5. Geometry capture and representation

Preserve the raw scan as the authoritative capture artifact. Store derivatives separately:

- raw point cloud or image bundle;
- calibrated and registered point cloud;
- decimated mesh for search/display;
- higher-resolution mesh for manufacturing or detailed inspection;
- B-rep/surface model only where the data quality and use case justify it;
- feature/defect annotations in a stable component coordinate frame.

Record:
- scan instrument and calibration;
- capture date, operator and environment;
- registration method and residual error;
- scale and coordinate frame;
- sampling density and occluded regions;
- mesh/decimation tolerance;
- transformation software/version and settings;
- comparison error between raw and derived geometry.

Do not discard raw points after meshing. Do not describe a decimated mesh as a metrology-grade representation unless a stated error analysis supports that use.

## 6. Geological and condition features

Where relevant and measurable, capture:
- petrographic classification and report;
- bedding, foliation, grain and orientation;
- veins, inclusions and color variation;
- discontinuities, fractures, cracks and prior repairs;
- weathering, salt, biological growth, staining and surface loss;
- holes, notches, anchor damage and previous cuts;
- dimensional stability and moisture behavior;
- exposure history and environmental conditions.

A visual vein or grain pattern is not a mechanical property. A scan can record visible discontinuities but cannot establish internal soundness. Ultrasonic, petrographic, core, flexural or other testing must be selected by qualified specialists for the intended role.

## 7. Natural-stone test catalogue

The adapter should reference applicable methods, standards edition and jurisdiction, rather than hardcode assumed universal values. Depending on stone type, exposure and intended use, relevant test categories may include:

- petrographic examination (e.g. EN 12407);
- density and open/total porosity (e.g. EN 1936);
- water absorption at atmospheric pressure (e.g. EN 13755);
- capillary water absorption (e.g. EN 1925);
- uniaxial compressive strength (e.g. EN 1926);
- flexural strength (e.g. EN 12372 / EN 13161);
- frost resistance (e.g. EN 12371);
- salt crystallization resistance (e.g. EN 12370);
- anchor-hole breaking load (e.g. EN 13364);
- thermal/moisture cycling where appropriate.

This list is not a universal test schedule. The project engineer, conservation specialist and accredited laboratory determine which tests are applicable and how representative the samples are. Test values must carry units, specimen identity, direction/orientation, conditioning, method, lab accreditation/scope, uncertainty and report artifact.

## 8. Design and nesting pipeline

1. Inventory available stock and assign unique component IDs.
2. Capture/verify geometry with a declared error budget.
3. Annotate orientation, condition and no-cut / restricted regions.
4. Define intended component functions and dimensional/tolerance requirements.
5. Generate candidate cuts and component placements.
6. Check tool access, kerf, edge distance, lifting, transport, clamping and machine envelope.
7. Evaluate material yield, offcut geometry, processing time/energy, transport and whole-life impacts.
8. Apply structural/material evidence requirements independently.
9. Produce fabrication records and retain actual as-cut geometry.
10. Store offcuts/remnants as new searchable stock records.

The optimization must not maximize yield at the expense of structural suitability, durability, safe handling or repairability. A high-yield cutting plan that creates fragile sections or unsuitable grain orientation is rejected.

## 9. Multi-objective optimization

Candidate objectives:
- recovered material mass/volume retained in useful components;
- virgin material displaced, by equivalent qualified function;
- cut loss, slurry and non-recoverable waste;
- machining energy, water and time;
- transport and handling impacts;
- embodied carbon under a declared lifecycle method;
- number and complexity of unique cuts;
- future disassembly and component recoverability;
- aesthetic/visual coherence, reviewed by humans rather than inferred solely from image similarity.

Hard constraints include component integrity, qualified load role, minimum edge distances, lifting and handling safety, machine limits, connection compatibility, fire/weather requirements and project code. The optimizer cannot waive these.

## 10. Initial benchmark corpus

Create a public synthetic corpus first, then add scanned real stock only with appropriate rights and source permission.

Each fixture should include:
- raw scan or synthetic ground-truth solid;
- calibrated coordinate frame and known dimensions;
- reference surface/solid and tolerance;
- defined defects and no-cut regions;
- cutting tool and kerf constraints;
- target component geometry;
- expected feasible/infeasible outcomes;
- fabrication and handling envelope;
- reference manual nesting result and assumptions.

Compare:
1. manual expert nesting;
2. 2D/flat nesting where applicable;
3. 3D geometry-aware nesting;
4. LITHOS geometry + provenance + lifecycle-aware optimization.

## 10A. First exact reference fixture

The repository includes [MAT-001_RECTANGULAR_NESTING_BENCHMARK.md](MAT-001_RECTANGULAR_NESTING_BENCHMARK.md) and [material_nesting_benchmark_v0.1.json](material_nesting_benchmark_v0.1.json). These fixtures define a 1,200 × 600 × 100 mm synthetic slab, four feasible parts, a no-cut stripe, an over-capacity case and an impossible-part negative control. Their yield is arithmetic fixture output only. They do not represent physical stone, real scan accuracy or environmental benefit.

## 11. Proposed research targets

These are proposed targets, not achieved outcomes:

- 100% of principal components have a unique, traceable passport record.
- 100% of accepted derived geometry retains raw-scan lineage, transformation version and measured/declared tolerance.
- 0 fabricated or qualified components rely on undocumented material values.
- 0 silently accepted cuts through declared no-cut regions or outside machine constraints.
- Every accepted structural use has the appropriate project-specific test and professional review evidence.
- Measure and publish reuse yield by mass and volume, not one convenient percentage.
- Aim for at least a 10 percentage-point improvement in useful qualified component yield over an expert baseline on selected fixtures, with equal safety and quality requirements. This is an ambitious research hypothesis; publish negative results.
- Report processing energy, water, handling and transport, not only waste avoided.
- 100% of critical assemblies have a removal and repair sequence before qualification.

## 12. Evidence boundary

- A passport is not a certificate.
- A scan is not a structural test.
- A supplier declaration is not independent verification.
- A generic EPD is not automatically representative of a specific quarry, process or reused component.
- A material with lower mass is not automatically lower-impact.
- A reclaimed component is not automatically suitable for a new structural role.
- A successful nesting algorithm is not proof of safe fabrication.

The aim is to make a geological component computable without stripping away its uncertainty, history or physical limitations.
