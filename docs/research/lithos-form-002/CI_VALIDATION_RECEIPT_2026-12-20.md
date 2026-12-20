# LITHOS-FORM-002 — Exact-Head CI Validation Receipt

**Tested commit:** `f29a0cf762c8c327de0e5f418e9e511e9bd7f5c0`  
**Branch:** `research/lithos-form-002`  
**Pull request:** [#8302](https://github.com/Luminous-Dynamics/symtropy/pull/8302)  
**Workflow:** [LITHOS Architecture Contract — run #43](https://github.com/Luminous-Dynamics/symtropy/actions/runs/50657140450)  
**Date:** 2026-12-20  
**Status:** PASS for the declared static contract and Rust crate checks.

## Observed results

| Gate | Result | Evidence |
|---|---|---|
| Exact-head checkout assertion | PASS | Workflow asserted the expected PR head SHA |
| JSON Schema and fixture validation | PASS | 9 schema/fixture pairs |
| Cross-file invariants | PASS | Programme, nesting, manifest, decision-query and geometry result checks |
| Great Archive concept data | PASS | 9 factorial cells |
| Great Archive programme graph | PASS | 19 declared spaces |
| Rectangular nesting fixture | PASS | 4 controlled cases |
| Benchmark manifest | PASS | 10 suites, 36 metrics |
| Decision queue fixture | PASS | 3 queries validated |
| Geometry result examples | PASS | PASS and UNSUPPORTED schema-only records |
| Rust formatting | PASS | `cargo fmt -p symtropy-architecture -- --check` |
| Rust unit tests | PASS | 76 passed, 0 failed |
| Clippy | PASS | `cargo clippy -p symtropy-architecture --all-targets --locked -- -D warnings` |

The test run used the pinned Rust 1.96.0 toolchain and the locked dependency graph.

The static validator receipt reported:
- `schemas_validated: 9`
- `fixtures_validated: 9`
- `nesting_cases_checked: 4`
- `programme_spaces: 19`
- `great_archive_concepts: 9`
- `benchmark_suites: 10`
- `benchmark_metrics: 36`
- `decision_queries_checked: 3`
- `geometry_external_suite_cases: 5217`
- `geometry_lithos_suite_run: false`
- `information_gain_model_implemented: false`

## Scope boundary

This receipt qualifies the checked Rust crate and static data contracts only. It does **not** claim:
- that any LITHOS B-rep adapter has been implemented or passed the 5,217-case external suite;
- that the external benchmark snapshot has been independently rerun by LITHOS;
- that structural, energy, daylight, fire, accessibility or code-compliance solvers have been executed;
- that a physical stone component or building prototype has been fabricated or measured;
- that a building or material is professionally certified or approved;
- that community consultation has occurred.

The rectangular nesting algorithm is a deterministic baseline for the synthetic fixtures, not an irregular 3D nesting optimizer. DECISION-001 implements the typed query selector, not the Bayesian/knowledge-gradient acquisition model.

## Separate repository workflow issue

A concurrent AERO Independent Assurance workflow (run #1251) failed before its validation logic because it invokes `tools/aero/validate_independent_assurance_benchmark.py`, which is absent from both `research/lithos-form-001` and `research/lithos-form-002), and also absent from the repository default branch at the time checked. This path issue is separate from the successful LITHOS workflow; no AERO tests were run by that failed job.

## Reproduction

From the exact tested commit:

```sh
cargo fmt -p symtropy-architecture -- --check
cargo test -p symtropy-architecture --locked
cargo clippy -p symtropy-architecture --all-targets --locked -- -D warnings
python tools/lithos/validate_contracts.py
```
