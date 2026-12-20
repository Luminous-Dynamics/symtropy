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

### Geometry adapter result envelope

- Typed Rust result records for operation, backend/adapter build identity, inputs/outputs, units, coordinate frame, tolerances, topology validity, unsupported features, diagnostics and explicit status.
- PASS requires an output artifact and valid topology with no unsupported features.
- UNSUPPORTED and TIMEOUT require no output artifact and explicit unsupported/diagnostic records.
- A schema-example fixture cannot be reported as a measured backend run.
- This validates the result contract only; no B-rep kernel or geometry adapter has been selected or qualified.

### Decision-focused evaluation queries

- Typed evaluation queries bind candidate artifact, claim, evaluator/version, fidelity, cost basis, information-gain estimate and decision relevance.
- Hard claims are prioritized before soft objectives.
- Candidate queries are filtered into a non-dominated frontier across information gain, decision relevance, normalized cost and hard-gate authority.
- Deterministic tie-breaks are auditable; no weighted scalar combines safety and design objectives.
- A hard-gate closure requires a hard qualification query, sufficient fidelity and an explicit qualification-policy reference. The host must still authenticate that policy reference against its trusted registry.
- The selector does not calculate information gain or implement Bayesian optimization; it validates estimates supplied by an acquisition model.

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
- [Decision evaluation query schema](schema/decision_query.schema.json)
- [Unknown-evidence candidate fixture](fixtures/great_archive_candidate_unknown.json)
- [Unknown material passport fixture](fixtures/material_passport_unknown.json)
- [Great Archive programme graph fixture](fixtures/great_archive_programme_graph.json)
- [Decision query queue fixture](fixtures/decision_query_queue.json) — hard screening, authorized qualification and soft objective trade-off.
- [Geometry adapter result schema](../../../docs/research/lithos-form-002/geometry_adapter_result.schema.json) and PASS/UNSUPPORTED schema-only examples.

Research-level material fixtures and benchmarks:

- [Material passport schema](../../../docs/research/lithos-form-002/material_passport.schema.json)
- [Synthetic rectangular nesting benchmark schema](../../../docs/research/lithos-form-002/material_nesting_benchmark.schema.json)
- [Synthetic rectangular nesting benchmark data](../../../docs/research/lithos-form-002/material_nesting_benchmark_v0.1.json)
- [Geometry adapter conformance protocol](../../../docs/research/lithos-form-002/GEOMETRY_ADAPTER_CONFORMANCE_v0.2.md) and manifest/schema.
- [Decision value-of-information protocol](../../../docs/research/lithos-form-002/DECISION-001_VALUE_OF_INFORMATION.md) and query manifest/schema.

The source currently contains 76 authored unit tests across grammar/evidence, material passports, spatial programmes, rectangular stock-layout validation, decision-query selection and geometry result validation. **They have not been executed.** A JSON fixture being committed or fetched is not a substitute for a Cargo test run.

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

## Latest exact-head validation

[CI validation receipt](../../../docs/research/lithos-form-002/CI_VALIDATION_RECEIPT_2026-12-20.md): pinned Rust 1.96.0, 76 tests passed, formatting and strict Clippy passed.
