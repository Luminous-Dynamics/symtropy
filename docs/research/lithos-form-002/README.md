# LITHOS-FORM-002 — Evidence-Carrying Architectural System

**Status:** research specification + first domain-model implementation  
**Version:** 0.2.0  
**Branch:** `research/lithos-form-002`  
**Parent:** `research/lithos-form-001` / PR #8289  
**Date:** 2026-12-20

## Executive proposition

LITHOS is not intended to replace professional architectural authoring, BIM, structural analysis, energy simulation, daylight simulation, quantity surveying, or community governance. It is a **typed orchestration and evidence layer** connecting those disciplines around a generative architectural grammar.

The central object is not a render or a mesh. It is a versioned design candidate whose intent, context, spatial graph, grammar transformations, geometry, assemblies, material passports, analysis runs, decisions, and operational observations remain traceably connected.

A candidate is not qualified because it looks plausible or receives a high optimization score. It is qualified only when every declared hard requirement has passing, scoped evidence. Missing evidence, unknown conditions, and unrun tests are not passes.

## What changed from FORM-001

FORM-001 established the research language and prototype brief. FORM-002 makes five changes:

1. **Typed operations, not named gestures.** Every grammar rule declares named input ports, accepted domain types, required parameter types, output type, rule version, and provenance.
2. **Constraint-first qualification.** Hard constraints are evaluated independently of aesthetic or performance objectives. Unknown is a first-class state and blocks qualification.
3. **Interoperability rather than reinvention.** LITHOS should exchange building information through open standards and delegate specialist simulation to validated engines.
4. **Orthogonal design axes.** Tectonic direction, spatial parti, and site/climate response must be varied independently. This prevents an unfair competition in which one style is accidentally given the best plan.
5. **A building lifecycle thread.** Components retain identity through procurement, fabrication, construction, inspection, repair, replacement, reuse, and post-occupancy review.

## The industry frontier

| Capability | Established practice / comparator | LITHOS relationship |
|---|---|---|
| Early site and massing analysis | Autodesk Forma provides area, sun-hours, daylight-potential, wind, and microclimate analyses | Integrate results and their assumptions; do not recreate a proprietary or validated solver |
| Parametric architectural modelling | Rhino/Grasshopper and related computational design workflows | Add typed architectural semantics, rule preconditions, evidence state, and reproducible candidate lineage |
| Daylight and building-energy analysis | Ladybug Tools / Honeybee connect design models to Radiance, OpenStudio, and EnergyPlus | Use as specialist analysis adapters; preserve model, weather file, simulation settings, and result provenance |
| Open BIM exchange | IFC 4.3.2.0 / ISO 16739-1:2024 | Use IFC as an exchange boundary, not as LITHOS's internal grammar |
| Information delivery requirements | buildingSMART IDS 1.0 | Use IDS for machine-checkable IFC property/classification requirements; add separate geometry, dynamic, and external-data checks where IDS is not designed to operate |
| Whole-life carbon | RICS Whole Life Carbon Assessment, 2nd edition; EN 15978-aligned methods; EU Level(s) | Preserve system boundary, lifecycle modules, quantities, sources, assumptions, and uncertainty |
| Circular material recovery | Material passports and the D5 digital circular workflow | Extend component identity into design-time geometry matching, structural qualification, deconstruction, and reuse |
| Post-occupancy learning | AIA Design for Discovery and established POE practice | Bind original design claims to measured building use, comfort, utilities, repair, and adaptation |

The competitive distinction is **not** that these tools are inadequate. They are strong within their respective domains. The research opportunity is to make cross-domain decisions auditable, composable, reproducible, and persistent over the life of a building.

### Emerging Rust-native AEC infrastructure

A December 2026 ecosystem scan also identified the new CADR, IFCR and AECR/AXP projects. These are promising but very young integration candidates, not qualified dependencies. The implementation decision is to keep LITHOS focused on architectural semantics, material/cultural provenance, qualification and lifecycle evidence while evaluating geometry and IFC backends through explicit adapters. See [RUST_AEC_ECOSYSTEM_REVIEW.md](RUST_AEC_ECOSYSTEM_REVIEW.md) for a bounded adoption and conformance-test plan.

## Research hypothesis

A typed, constraint-first, provenance-preserving architectural grammar can improve:

- the proportion of design decisions with inspectable evidence;
- the rate at which invalid rule transformations are detected;
- the diversity of viable design families;
- the time required to trace an element from design intent to material source and maintenance procedure;
- the quality of comparisons between architect-led, parametric, grammar-assisted, and reuse-first workflows;

without worsening programme fit, accessibility, safety, environmental performance, lifecycle cost, or cultural accountability.

This is a **falsifiable hypothesis**, not a result or a claim of superiority.

## Critical design-science correction: separate the axes

The original three architectural directions are tectonic/design-language families:

- A — Lithic Classicism
- B — Geological Organicism
- C — Tectonic Futurism

The Great Archive brief also names three spatial compositions:

- The Strata Archive
- The Luminous Cloister
- The Memory Ring

These are not the same classification. A spatial parti is not a style. FORM-002 therefore requires a factorial comparison: test each tectonic family against each spatial parti, rather than tying one parti to one style. Site response and material availability are additional controlled factors.

This creates a 3 × 3 concept matrix before any integrated selection. It makes the competition more scientifically useful and reduces confounding.

## Expanded execution artifacts

- [Nine Great Archive schematic concepts](GREAT_ARCHIVE_SCHEMATIC_CONCEPTS.md) — concept cards A1–C3 with plan/section hypotheses, tectonic systems and risk questions.
- [Machine-readable concept dataset](great_archive_concepts_v0.1.json) — all nine factorial cells and their shared spatial/tectonic properties.
- [Great Archive programme graph](great_archive_programme_graph_v0.1.json) — 19 spaces, 19 required/preferred relationships, circulation systems and forbidden uncontrolled adjacencies.
- [Programme graph JSON Schema](../../../crates/domains/symtropy-architecture/schema/programme_graph.schema.json) — machine-readable contract used by the typed Rust programme model.
- [Multi-fidelity optimization and SOTA protocol](OPTIMIZATION_AND_SOTA_PROTOCOL.md) — exhaustive, NSGA-II, sequential and surrogate-assisted comparator suite.
- [DECISION-001 value-of-information search](DECISION-001_VALUE_OF_INFORMATION.md) and [query benchmark manifest](decision_evaluation_manifest_v0.1.json) — choose the next evaluation, candidate and fidelity by decision relevance and information gain.
- [Decision query selector](../../../crates/domains/symtropy-architecture/src/decision.rs), [query schema](../../../crates/domains/symtropy-architecture/schema/decision_query.schema.json) and [query queue fixture](../../../crates/domains/symtropy-architecture/fixtures/decision_query_queue.json) — executable hard-gate-first Pareto selection, not a BO model.
- [Decision query schema](decision_evaluation_manifest.schema.json) — validates the value-of-information query and acquisition-policy contract.
- [Digital thread and operational learning](DIGITAL_THREAD_AND_OPERATIONAL_LEARNING.md) — design-to-operation provenance, sensor quality, model calibration and post-occupancy evaluation.
- [Geological material intelligence](MAT-001_GEOLOGICAL_MATERIAL_INTELLIGENCE.md) — per-component identity, scan lineage, condition, testing, reuse and disassembly.
- [Exact rectangular nesting benchmark](MAT-001_RECTANGULAR_NESTING_BENCHMARK.md) and [synthetic fixture](material_nesting_benchmark_v0.1.json) — small exact reference before irregular stone optimization.
- [Nesting benchmark schema](material_nesting_benchmark.schema.json) — machine-readable contract for the four exact synthetic cases.
- [Rectangular nesting validator](../../../crates/domains/symtropy-architecture/src/nesting.rs) — deterministic low-fidelity slab placement and negative-control validation, not a production optimizer.
- [Geometry adapter conformance v0.2](GEOMETRY_ADAPTER_CONFORMANCE_v0.2.md) and [benchmark manifest](geometry_adapter_manifest_v0.1.json) — independent B-rep kernel comparison, support declaration and tolerance boundaries.
- [Geometry manifest schema](geometry_adapter_manifest.schema.json) — validates backend snapshot and keeps external suite results separate from LITHOS results.
- [Geometry adapter result schema](geometry_adapter_result.schema.json) with [PASS](geometry_adapter_result_pass_fixture.json) and [UNSUPPORTED](geometry_adapter_result_unsupported_fixture.json) examples — unsupported work cannot be reported as successful.
- [Typed Rust geometry result model](../../../crates/domains/symtropy-architecture/src/geometry.rs) — enforces the same PASS/FAIL/UNKNOWN/NOT_RUN/UNSUPPORTED/TIMEOUT status rules.
- [Rust AEC ecosystem review](RUST_AEC_ECOSYSTEM_REVIEW.md) — current CADR/IFCR/AECR landscape, B-rep benchmark, IFC 4.3.2.0/4.4 development and IDS 1.0.
- [Material passport schema](material_passport.schema.json) and [unknown-data fixture](material_passport_fixture_unknown.json) — machine-readable material records without invented measurements.
- [Climate morphology](LIGHT-001_CLIMATE_MORPHOLOGY.md) — room-specific daylight, glare, thermal, ventilation, water and resilience requirements.
- [Living symbolism and cultural governance](CULTURE-001_LIVING_SYMBOLISM.md) — attribution, permissions, restricted knowledge, plural interpretation and dissent.
- [Master roadmap](LITHOS_ROADMAP_v0.2.md) — milestones, dependencies, gates, evidence boundaries and resource strategy.
- [Benchmark manifest v0.2](benchmark_manifest_v0.2.json) — 36 proposed metrics across ten suites, including geometry conformance.
- [Exact-head CI validation receipt](CI_VALIDATION_RECEIPT_2026-12-20.md) — pinned Rust 1.96, nine schema/fixture pairs, 76 passing tests and strict Clippy.

The evidence-aware Rust crate also binds evidence to the exact candidate artifact and verifies source → transformation → candidate lineage. A checked-in JSON candidate fixture exercises the fail-closed UNKNOWN case.

## Work packages

| ID | Work | Deliverable |
|---|---|---|
| FORM-002 | Executable grammar contract | Typed operators, named ports, typed parameters, fail-closed validation |
| DATA-001 | Open information exchange | IFC 4.3 / IDS boundary and explicit limitations |
| MAT-001 | Geological/material intelligence | Material passport, scanned component geometry, condition and reuse evidence |
| LIGHT-001 | Luminous architecture | Climate files, daylight, glare, solar, ventilation, thermal and water analysis |
| CULTURE-001 | Living symbolism | Participatory methods, permissions, attribution, plural interpretation and dissent |
| TIME-001 | Lifecycle evidence thread | Fabrication, as-built records, inspection, repair, replacement, adaptation and POE |
| ARCH-001 | Great Archive competition | 3 × 3 concept matrix, common brief, plans/sections, comparative evidence |
| PORTFOLIO-001 | Institutional network | Shared services, distributed access, phased delivery and portfolio-level performance |

## Implementation boundary

The first Rust crate, `symtropy-architecture`, is a **domain model and qualification core**. It does not generate a building mesh, solve a structure, determine code compliance, or run an environmental simulation. It formalizes the data and fail-closed decision rules needed to integrate such engines later.

No runner, compilation result, structural analysis, environmental simulation, physical prototype, or community approval is claimed by this branch.

## Primary references

- Huang et al. (2025), *Performance-Driven Generative Design in Buildings: A Systematic Review*, Buildings 15(24), 4556. https://doi.org/10.3390/buildings15244556
- Huang, Zhu & Wu (2026), *A Performance-Driven framework for building form generation based on 3D shape Grammar: A case study in BIPV performance*, Energy and Buildings 363, 117584. https://doi.org/10.1016/j.enbuild.2026.117584
- De Wolf et al. (2024), *D5 digital circular workflow: five digital steps towards matchmaking for material reuse in construction*, npj Materials Sustainability 2, 36. https://doi.org/10.1038/s44296-024-00034-8
- *Nested stone pasts and futures: stone reuse prototyping at St Leonard’s Hill* (2025). https://doi.org/10.1007/s44150-025-00149-z
- buildingSMART International, IFC 4.3.2.0 / ISO 16739-1:2024. https://www.buildingsmart.org/standards/bsi-standards/industry-foundation--classes/
- buildingSMART International, Information Delivery Specification (IDS 1.0). https://www.buildingsmart.org/standards/bsi-standards/information-delivery-specification-ids/
- RICS, Whole Life Carbon Assessment, 2nd edition. https://www.rics.org/profession-standards/rics-standards-and-guidance/sector-standards/construction-standards/whole-life-carbon-assessment
- European Commission, Level(s). https://green-forum.ec.europa.eu/green-business/levels/quick-introduction-levels_en
- AIA, Design for Discovery. https://www.aia.org/design-excellence/aia-framework-for-design-excellence/discovery
- Ladybug Tools, Honeybee. https://www.ladybug.tools/honeybee.html
- National Laboratory of the Rockies, OpenStudio. https://www.nlr.gov/buildings/openstudio
- Autodesk, Forma features. https://www.autodesk.com/products/forma/product-details
