# R1.3 Validation Receipt

Date: 18 December 2026

## Local package checks executed

- Python standard-library unit tests: **26 passed / 26 total**.
- Synthetic Mode A contract CLI: PASS only with explicit `--allow-synthetic`; 4 passengers + 3 crew = 7 total persons.
- Synthetic contract without the opt-in: rejected as a production basis (expected exit code 2).
- Synthetic candidate interval comparison: INCOMPARABLE; `selection_authorized=false`.
- JSON parsing: all 7 local JSON records parsed.
- JSON Schema validation: 3 intentionally incomplete draft templates pass the draft schema; the synthetic frozen fixture passes the frozen schema condition.
- Benchmark catalogue: 32 unique IDs and consistent six-column structure.
- Archive integrity: final local ZIP passed `unzip -t`; SHA-256 is recorded in the downloadable workpack receipt.

## GitHub branch

- Repository: `Luminous-Dynamics/symtropy`
- Branch: `research/nereid-r13-first-four-lab`
- Draft PR: https://github.com/Luminous-Dynamics/symtropy/pull/8216
- PR state: open, draft, unmerged.
- The branch contains 19 authored Python unit/adversarial test methods and an isolated GitHub Actions reference workflow. The last observed NEREID workflow and repository CI runs were pending. A queued or pending run is not a pass; inspect the run conclusion separately.

## Rust

A standalone no-dependency Rust domain prototype and tests are included in the local R1.3 package. Cargo and rustc are unavailable in the authoring runtime. Rust compilation, formatting and tests were NOT run. Authored tests must not be represented as passed.

## Engineering validation not performed

No H0–H3 hull geometry generation, hydrostatics, intact/damage stability, CFD, FEM, seakeeping, resistance prediction, propulsion matching, electrical transient/HIL/PHIL test, battery aging test, physical model test, sea trial, flag approval or class approval was performed.

## Interpretation

The Python checks validate data contracts and arithmetic invariants only. Synthetic fixtures are not vessel design data and must not be reused as dimensions, payloads, route forecasts, energy predictions or safety evidence. Software PASS is not naval-engineering validity or regulatory approval.
