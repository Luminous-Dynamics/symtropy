# ATLAS Urban Decision Benchmark v0.1

ATLAS is a comparative decision/evaluation layer for urban-development pathways. It distinguishes existing cities, expanding peripheries and small towns, and compares repair, upgrading, infill, brownfield reuse, corridor preparation, selective town investment and new settlements against a mandatory no-build/protect alternative.

## Design rules

- Additionality before construction.
- Hard rights, water, ecology, safety, legitimacy, operability, climate and finance gates before Pareto comparison.
- No weighted composite city/civilization score.
- Every metric must carry an evidence reference, observation period and evidence mode.
- Evidence mode must match across alternatives for a given metric.
- Territorial and whole-system burdens are separate; exporting a burden is not an unconditional improvement.
- Project-stage labels do not substitute for commissioning or operational evidence.
- Synthetic cases qualify software only, never a real site.

## Composition

This is not a second city simulator, hydraulic solver, climate model, GIS registry, evidence ledger, asset registry, run-envelope schema or statutory planning authority.

Compose with:
- Symtropy #2267 (Johannesburg multi-hazard pilot);
- Symtropy #3363 (source-ground Johannesburg water evidence);
- Symtropy #1645 (synthetic civic water workflow comparison);
- the existing Humanity Atlas / CivBench run and task-sidecar contracts;
- Sol-Atlas for spatial provenance;
- Mycelix for authority, consent, evidence governance and appeal;
- LITHOS for architecture after site constraints are qualified.

The archived CityScale game plugin is not reactivated for operational urban planning.

## This initial repository contribution

This draft adds the programme contract and a dependency-free Rust hard-gate/Pareto core. The accompanying ATLAS v1.2 research package contains the fuller Draft 2020-12 schema, Python reference evaluator, 14 synthetic fixtures, CLI controls and African/South African research registers. Those are staged for follow-on integration after review.

## Local package execution

The full local package README contains Python/schema/fixture commands. The Rust core here can be checked with:

```bash
cargo fmt --manifest-path research/atlas-civilizations/v0.1/rust/Cargo.toml -- --check
cargo test --locked --manifest-path research/atlas-civilizations/v0.1/rust/Cargo.toml
cargo clippy --manifest-path research/atlas-civilizations/v0.1/rust/Cargo.toml --all-targets -- -D warnings
```

## Claim ceiling

This is a research contract and synthetic reference core. It does not qualify a parcel, establish land availability or water rights, validate engineering, authorize development, prove employment or savings, or establish that ATLAS outperforms existing planning practice.
