# R1.3 Validation Receipt

Date: 18 December 2026

## Local package checks executed

- Python standard-library unit tests: **25 passed / 25 total**.
- Synthetic Mode A contract CLI: PASS in explicitly synthetic-only scope; 4 passengers + 3 crew = 7 total persons.
- Synthetic candidate interval comparison: INCOMPARABLE; `selection_authorized=false`.
- JSON parsing: all 7 local JSON records parsed.
- Benchmark catalogue: 32 unique IDs and consistent six-column structure.
- ZIP archive integrity: recorded in the local package manifest after packaging.

## GitHub branch

- Repository: `Luminous-Dynamics/symtropy`
- Branch: `research/nereid-r13-first-four-lab`
- Draft PR: https://github.com/Luminous-Dynamics/symtropy/pull/8216
- PR state: open, draft, unmerged.
- The branch contains 18 authored Python unit/adversarial test methods and an isolated GitHub Actions workflow. The workflow is intended to execute these tests on the exact branch head. Do not infer a CI pass from workflow creation or a queued run; inspect the run conclusion separately.

## Rust

A standalone no-dependency Rust domain prototype and tests are included in the local R1.3 package. Cargo and rustc are unavailable in the current authoring runtime. Rust compilation, formatting and tests were NOT run. Authored tests must not be represented as passed.

## Engineering validation not performed

No H0–H3 hull geometry generation, hydrostatics, intact/damage stability, CFD, FEM, seakeeping, resistance prediction, propulsion matching, electrical transient/HIL/PHIL test, battery aging test, physical model test, sea trial, flag approval or class approval was performed.

## Interpretation

The Python checks validate data contracts and arithmetic invariants only. Synthetic fixtures are not NEREID design data and must not be reused as dimensions, payloads, route forecasts, energy predictions or safety evidence. Software PASS is not naval-engineering validity or regulatory approval.
