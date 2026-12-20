# symtropy-architecture

First implementation slice for LITHOS-FORM-002.

## Included

- Typed artifact references and SHA-256 digest format checks.
- Eight architectural grammar operators with named input ports, required typed parameters and output kinds.
- Rule-application validation.
- Evidence records with PASS / FAIL / UNKNOWN / NOT_RUN states.
- Candidate qualification that fails closed on missing or unknown hard-constraint evidence.
- Candidate-scoped evidence binding: evidence must name the exact candidate artifact and a required claim.
- Connected provenance chains: transformation inputs must match registered source or preceding output artifacts; final output must match the candidate.
- Imported/architect-authored baseline support through explicit source-artifact identity.
- JSON Schema and a checked-in Great Archive fixture for the candidate record.
- Unit tests for valid/invalid rule applications, provenance-chain integrity, foreign/orphan evidence and fail-closed qualification.
- Typed geological material passports with source/provenance, raw scans, derived geometry, tests, condition, properties and lifecycle references.
- Material test evidence is bound to the passport record it supports; an unrelated specimen/component report cannot promote another passport to verified.
- Verified material summaries require a documented passing test, and failed tests remain preserved as failures.
- Typed Great Archive spatial programme graph validation with JSON Schema and checked-in fixture.
- Material passport validation that prevents unsupported "verified" summaries, numeric properties without units/evidence and test PASS/FAIL records without result artifacts.
- Typed spatial programme graph validation for zone definitions, relationships, forbidden adjacencies, route continuity and circulation access classes.
- Checked-in JSON fixtures for candidate qualification, material passports and Great Archive programme zoning.

## Schemas and fixtures

- `schema/candidate.schema.json` — candidate and evidence record.
- `schema/programme_graph.schema.json` — spatial programme, zone, relationship and circulation record.
- `src/nesting.rs` — deterministic rectangular slab placement validator exercised against the checked-in synthetic nesting fixture.
- `fixtures/great_archive_candidate_unknown.json` — candidate with UNKNOWN hard evidence; must remain NOT_QUALIFIED.
- `fixtures/material_passport_unknown.json` — unidentified component with no invented properties or tests.
- `fixtures/great_archive_programme_graph.json` — shared 19-space Great Archive programme graph.
- `../../../../docs/research/lithos-form-002/material_nesting_benchmark_v0.1.json` — exact synthetic slab layouts and negative controls.
- [Synthetic nesting benchmark schema](../../../../docs/research/lithos-form-002/material_nesting_benchmark.schema.json) and fixture — exact rectangular reference cases; not physical stone tests.

The Rust sources contain 43 authored unit tests across grammar/evidence, material passports, programme graphs and rectangular stock-layout validation. They have not been executed until an exact-commit Cargo run is recorded.

## Explicitly not included

- Solid/B-rep/mesh generation or geometric validity checking.
- Structural, fire, accessibility-code, energy, daylight, acoustic, cost or lifecycle solvers.
- IFC import/export, IDS validation, BCF exchange or material-passport persistence.
- Cultural review, professional authorization or legal certification.

The crate is a domain contract and qualification core. Geometry and analysis engines must be integrated through later adapters and independently validated.

## Initial local checks

Run:

\`\`\`sh
cargo test -p symtropy-architecture
cargo clippy -p symtropy-architecture --all-targets -- -D warnings
\`\`\`

No result from these commands is claimed by the research branch until they are run against the exact commit.
