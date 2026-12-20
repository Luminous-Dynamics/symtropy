# symtropy-architecture

Initial Rust domain implementation for LITHOS-FORM-002.

## Included

### Architectural grammar and evidence

- Eight architectural grammar operators with typed input ports, unit-bearing parameters and output kinds.
- Rule-version validation, immutable artifact references and SHA-256 digest-format checks.
- Connected source → transformation → candidate provenance.
- Evidence scoped to the exact candidate artifact and a declared requirement claim.
- Fail-closed hard-constraint qualification with PASS / FAIL / UNKNOWN / NOT_RUN states.

### Geological material passports

- Typed material family, source lot, specimen and component records.
- Source and chain-of-custody references, raw scan and derived geometry lineage, condition/defects, material properties, test records and lifecycle references.
- Numeric properties require units and supporting artifacts.
- PASS/FAIL test records require result artifacts and identify the record they apply to.
- VERIFIED passport evidence is record-kind-specific: material families require verified classification; source lots add traceable provenance and chain of custody; specimens require a scoped PASS or FAIL test report; components require provenance, scan registration and completed condition inspection.
- A VERIFIED passport is not a use-suitability statement. Structural, cladding, paving or other roles need separate evidence and professional qualification.

### Spatial programme graph

- Typed public, controlled research, protected collections, staff/conservation, logistics and outdoor zones.
- Relationship and forbidden-adjacency validation.
- Circulation route continuity and access-class checks.
- Great Archive programme fixture with 19 spaces, 19 relationships and explicit forbidden relationships.

### Rectangular stock-layout validator

- Low-fidelity 2D slab placement validation.
- Stock perimeter margins, kerf separation, part thickness, duplicate IDs and no-cut regions.
- Deterministic bottom-left rectangle-packing baseline with stable ordering, 0°/90° orientation search, exclusion-zone union-area accounting and a conservative area upper bound; it never claims optimality when it has not reached the bound.
- Fixture-backed tests for feasible layouts, no-cut zones, overlap, insufficient kerf and impossible parts.
- This is not a nesting optimizer, B-rep engine, CNC toolpath generator or structural qualification system.

## Schemas and fixtures

Within this crate:

- [Candidate schema](schema/candidate.schema.json)
- [Spatial programme graph schema](schema/programme_graph.schema.json)
- [Unknown-evidence candidate fixture](fixtures/great_archive_candidate_unknown.json)
- [Unknown material passport fixture](fixtures/material_passport_unknown.json)
- [Great Archive programme graph fixture](fixtures/great_archive_programme_graph.json)

Research-level material fixtures and benchmarks:

- [Material passport schema](../../../docs/research/lithos-form-002/material_passport.schema.json)
- [Synthetic rectangular nesting benchmark schema](../../../docs/research/lithos-form-002/material_nesting_benchmark.schema.json)
- [Synthetic rectangular nesting benchmark data](../../../docs/research/lithos-form-002/material_nesting_benchmark_v0.1.json)
- [Geometry adapter conformance protocol](../../../docs/research/lithos-form-002/GEOMETRY_ADAPTER_CONFORMANCE_v0.2.md) and manifest/schema.
- [Decision value-of-information protocol](../../../docs/research/lithos-form-002/DECISION-001_VALUE_OF_INFORMATION.md) and query manifest/schema.

The source currently contains 54 authored unit tests across grammar/evidence, material passports, spatial programmes and rectangular stock-layout validation. **They have not been executed.** A JSON fixture being committed or fetched is not a substitute for a Cargo test run.

## Explicitly not included

- General solid, B-rep or mesh generation.
- Structural, fire, building-code, accessibility, energy, daylight, acoustic, cost or lifecycle solvers.
- IFC import/export, IDS validation or BCF exchange.
- CNC toolpath generation or production nesting.
- Cultural approval, professional authorization, permit approval or legal certification.

The crate owns domain semantics and bounded validation. Geometry and analysis backends must be integrated through explicit adapters and independently qualified.

## Local validation

Run against the exact branch head:

```sh
cargo fmt --check
cargo test -p symtropy-architecture
cargo clippy -p symtropy-architecture --all-targets -- -D warnings
```

No compile, test, rustfmt or Clippy result is claimed by this research branch until those commands have actually run.
