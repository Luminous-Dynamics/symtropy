# NEREID R1.3 — First Four experimental contract and validation kit

This directory contains a pre-design research package. It is deliberately outside the Symtropy Cargo workspace: no engine crate, dependency, feature flag or existing runtime behavior is changed.

## Objective

Make the First Four morphology families comparable under frozen, branch-specific service contracts and evidence rules. H0–H3 are hypotheses, not generated hulls or ranked designs.

## Contents

- [Programme and execution plan](R13_PROGRAMME.md)
- [Engineering gates](R13_ENGINEERING_GATES.md)
- [Owner decision docket and G0 freeze checklist](R13_OWNER_DECISION_DOCKET.md)
- [Research / regulatory watch](R13_RESEARCH_AND_REGULATORY.md)
- [32-track benchmark catalogue](R13_BENCHMARK_CATALOG.csv)
- [JSON service contract schema](service-contract.schema.json)
- [Python reference validator](tools/r13_validate.py)
- [Synthetic fixtures](fixtures/)
- [Python adversarial tests](tests/test_r13_validate.py)
- [Validation receipt](VALIDATION_RECEIPT.md)

## Run

```bash
python3 -m unittest discover -s research/nereid/r13/tests -v
python3 research/nereid/r13/tools/r13_validate.py research/nereid/r13/fixtures/synthetic_mode_a_contract.json --synthetic
python3 research/nereid/r13/tools/r13_validate.py research/nereid/r13/fixtures/synthetic_candidate_pair.json --compare
```

A dedicated workflow, `.github/workflows/nereid-r13-reference.yml`, runs the reference tests and structural checks for changes under this research package. It does not modify existing Symtropy gates.

## Evidence boundary

The validator checks data contracts and arithmetic invariants only. It does not calculate hydrostatics, stability, resistance, seakeeping, structural strength, electrical safety, regulatory compliance or vessel performance. Synthetic fixtures are not NEREID design inputs.

A separate local workpack includes a standalone Rust domain prototype; Rust compilation and tests remain pending because the authoring environment has no Rust toolchain.
