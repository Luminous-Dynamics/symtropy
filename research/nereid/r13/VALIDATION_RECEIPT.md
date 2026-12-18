# R1.3 Validation Receipt

Date: 18 December 2026

## Local package checks executed

- Python standard-library unit tests: **26 passed / 26 total**.
- Synthetic Mode A contract CLI: PASS only with explicit `--allow-synthetic`; 4 passengers + 3 crew = 7 total persons.
- Synthetic contract without the opt-in: rejected as a production basis (expected exit code 2).
- Synthetic candidate interval comparison: INCOMPARABLE; `selection_authorized=false`.
- JSON parsing: all 7 local JSON records parsed.
- JSON Schema: Draft 2020-12 meta-schema check passed; three draft templates and the synthetic frozen fixture passed conditional validation. Negative controls (missing frozen digest, Mode A 37 passengers, Mode B 12 passengers) were rejected.
- Benchmark catalogue: 32 unique IDs and consistent six-column structure.\n- Workflow YAML structural parse: passed locally.
- Local workflow YAML structural parse: passed with PyYAML.
- ZIP archive integrity: passed.

## GitHub branch

- Repository: `Luminous-Dynamics/symtropy`
- Branch: `research/nereid-r13-first-four-lab`
- Draft PR: https://github.com/Luminous-Dynamics/symtropy/pull/8216
- PR state: open, draft, unmerged.
- The branch contains 19 authored Python unit/adversarial test methods and an isolated GitHub Actions workflow. The latest observed NEREID Actions state was pending. This receipt makes no claim that a GitHub run passed; use the Checks tab on the current PR head for the live conclusion.

## Rust

A standalone no-dependency Rust domain prototype and tests are included in the local R1.3 package. `cargo` and `rustc` are unavailable in the authoring runtime. Rust compilation, formatting and tests were NOT run. Authored tests must not be represented as passed.

## Engineering validation not performed

No H0–H3 hull geometry generation, hydrostatics, intact/damage stability, CFD, FEM, seakeeping, resistance prediction, propulsion matching, electrical transient/HIL/PHIL test, battery aging test, physical model test, sea trial, flag approval or class approval was performed.

## Interpretation

The Python checks validate data contracts, schema structure and arithmetic invariants only. Synthetic fixtures are not vessel design data and must not be reused as dimensions, payloads, route forecasts, energy predictions or safety evidence. Software PASS is not naval-engineering validity or regulatory approval.
