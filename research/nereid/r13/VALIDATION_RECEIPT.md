# R1.3 Validation Receipt

Date: 18 December 2026

## Executed checks

- Python standard-library unit tests: 22 passed.
- Service-contract CLI synthetic fixture: PASS, synthetic-only scope.
- Candidate interval comparison CLI: INCOMPARABLE as expected; selection_authorized=false.
- JSON parsing: all 7 local JSON records parsed.
- Benchmark catalogue: 32 unique IDs and consistent six-column structure.
- ZIP archive integrity: checked after packaging.

## Rust

A standalone no-dependency Rust domain prototype and tests are included in the local R1.3 package. Cargo and rustc are unavailable in the current authoring runtime. Rust compilation, formatting and tests were NOT run. Authored tests must not be represented as passed.

## Not performed

No H0–H3 geometry generation, hydrostatics, intact/damage stability, CFD, FEM, seakeeping, resistance prediction, propulsion matching, electrical transient/HIL/PHIL test, battery aging test, physical model test, sea trial, flag approval or class approval was performed.

## Interpretation

The Python tests validate data contracts and arithmetic invariants only. Synthetic fixtures are not NEREID design data and must not be reused as dimensions, payloads, route forecasts, energy predictions or safety evidence. Software PASS is not naval-engineering validity or regulatory approval.
