# LITHOS — Rust AEC Ecosystem Review

**Snapshot date:** 2026-12-20  
**Purpose:** Avoid duplicating general-purpose CAD/BIM infrastructure; identify a responsible integration seam for LITHOS.

## 1. Executive finding

A new, rapidly evolving Rust-native AEC software stack has become visible in late 2026. It is directly relevant to implementation planning:

- **CADR** describes a Rust boundary-representation (B-rep) geometry kernel, including NURBS, geometric predicates, parametric constraints and modeling operations. The public crate is at version 0.6.5 in the December 2026 snapshot.
- **IFCR** describes Rust IFC4/IFC4.3 parsing and writing, plus IDS validation. The current public crate is at version 0.6.0. Its documented limitations include incomplete support for some IDS facets and limits around complex geometry handling.
- **AECR / aecr-axp** describes a wider Rust AEC platform built from modular domains for architecture, civil engineering, drawing, costing, code checks, synchronization, viewing and AI-assisted workflows. The public 0.30.0 release is dated 2026-12-10.

These projects mean that LITHOS should not attempt to become a second general-purpose CAD/BIM/quantity-surveying platform. The strongest differentiation is a domain layer for architectural grammar, institution identity, geological material knowledge, cultural accountability, evidence qualification, portfolio reasoning and lifecycle learning.

The projects are new and their published feature lists are primarily project/vendor claims. Their version numbers, documentation or repository activity do not establish production reliability, geometric robustness, standards conformance or suitability for a safety-critical building workflow. No independent build or conformance test was performed for this review.

## 2. Relevant implementation landscape

| Project / standard | Publicly described scope | LITHOS implication |
|---|---|---|
| CADR | Rust B-rep/CAD kernel; NURBS and parametric geometry capabilities | Potential geometry adapter candidate; do not couple the LITHOS domain model directly to it |
| IFCR | Rust IFC4/IFC4.3 parsing/writing and IDS checks | Potential open-BIM adapter candidate; validate against official IFC/IDS fixtures before adoption |
| AECR / aecr-axp | Modular Rust AEC system covering architecture and adjacent cost, code, drawing, civil, view and synchronization domains | Direct adjacent platform to monitor; compare feature coverage and consider interoperability rather than duplicating commodity AEC functionality |
| IfcOpenShell | Established open-source IFC library/toolkit with geometry processing and model workflows | Mature external reference implementation for IFC parsing and interoperability testing |
| Open CASCADE Technology | Established C++ geometric modeling kernel, B-rep operations, curves/surfaces and exchange formats | Mature reference/fallback geometry backend for comparative robustness testing |
| buildingSMART IFC 4.3 | Open exchange standard for built-asset information | Exchange boundary; not LITHOS's internal grammar |
| buildingSMART IDS 1.0 | Machine-readable requirements for checking information in IFC models | Use for supported property/classification requirements; supplement for geometric, dynamic, external-data and evidence checks |

## 3. Existing Symtropy substrate — exact boundary

The public Symtropy repository currently provides useful mathematical and simulation foundations:

- `symtropy-math` contains N-dimensional points, bivectors, rotors, transforms and physics-oriented shapes.
- `symtropy-mesh` contains triangle-mesh collider and BVH-based narrowphase functionality.

These are useful foundations for spatial computation and visualization, but they are not a construction-grade B-rep CAD kernel, IFC model engine, building-performance simulator or structural-analysis package.

The new `symtropy-architecture` crate should therefore remain a semantic and qualification layer until a separate adapter proves otherwise. Do not relabel triangle-mesh collision support as architectural CAD capability.

## 4. Recommended architecture

Keep the LITHOS-owned domain model authoritative for:

1. typed architectural operators and rule versions;
2. institution and programme semantics;
3. design-intent and cultural-meaning hypotheses;
4. site, climate and geological context references;
5. material passports and component lifecycle identity;
6. constraints, evidence state, provenance and qualification;
7. candidate comparison, uncertainty and decision records;
8. as-built, post-occupancy and adaptation history.

Define adapter boundaries without selecting a mandatory engine:

- `GeometryKernelAdapter` — solids, B-rep, mesh generation, geometric predicates, topology and export.
- `OpenBimAdapter` — IFC exchange, IDS validation and issue references.
- `AnalysisAdapter` — daylight, thermal, energy, wind, acoustics, structural and water simulation.
- `MaterialCatalogAdapter` — geology, scanned stock, test reports, environmental data and reclaimed-component availability.
- `FabricationAdapter` — CNC/stone cutting, tolerances, nesting and fabrication records.

A candidate can use different backends over time as long as the adapter contract records tool versions, input/output digests, assumptions and result provenance.

## 5. Evaluation before adoption

Before accepting CADR, IFCR, AECR or any other backend into a qualified LITHOS workflow, run a bounded integration spike:

### Geometry kernel
- B-rep validity on a frozen set of architectural primitives and booleans.
- Exact and near-degenerate cases: coincident faces, thin walls, small edges, sliver faces, self-intersections and tolerance propagation.
- NURBS, trimmed surfaces and curved stone profiles.
- Round-trip export/import and topology preservation.
- Determinism, kernel crashes, failure reporting and memory/time measurements.
- Differential results against a mature reference kernel, where possible.

### IFC / IDS
- Official buildingSMART IFC4.3 and IDS test fixtures.
- Round-trip preservation of required entities, spatial relationships, units, classifications, properties and material references.
- Negative fixtures for missing, mistyped and contradictory values.
- Clear reporting of unsupported schema features; no silent data loss.
- Comparison with IfcOpenShell on shared fixture files.

### Full AEC integration
- A small Great Archive exchange model with public, research, collections and service zones.
- Verify that room schedules, classifications, geometry references, materials and issue IDs survive round trips.
- Record what is not represented by IFC or IDS and keep those LITHOS-specific claims in explicit linked records.

### Governance and supply chain
- Review licenses, transitive dependencies, maintenance activity, security policy, release practices and contribution model before adding a dependency.
- Pin exact crate versions and checksums for reproducible builds.
- Keep integrations behind feature flags until compatibility and failure behavior are measured.
- Never treat a successful parse, geometry kernel response or IDS pass as proof of building-code compliance or structural safety.

## 6. Decision

**Do not build a general-purpose CAD engine inside `symtropy-architecture`.**

Build the LITHOS domain and evidence system first. Treat CADR, IFCR and AECR as promising but unqualified integration candidates. Keep IfcOpenShell and Open CASCADE as reference points for interoperability and robustness testing.

This is the lower-risk, higher-leverage route: LITHOS contributes the semantics and cross-lifecycle evidence model that generic geometry and BIM engines do not inherently provide, while established specialist engines do the work they are designed to do.

## 7. Public references

- CADR crate: https://crates.io/crates/cadr
- CADR documentation: https://docs.rs/cadr
- IFCR crate: https://crates.io/crates/ifcr
- IFCR documentation: https://docs.rs/ifcr
- AECR / AXP crate: https://docs.rs/crate/aecr-axp/0.30.0
- AECR source repository: https://github.com/ml-rust/aecr
- IfcOpenShell: https://github.com/IfcOpenShell/IfcOpenShell
- Open CASCADE Technology: https://occt3d.com/open-cascade-technology/index.html
- buildingSMART IFC: https://www.buildingsmart.org/standards/bsi-standards/industry-foundation--classes/
- buildingSMART IDS: https://www.buildingsmart.org/standards/bsi-standards/information-delivery-specification-ids/
