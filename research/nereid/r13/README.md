# NEREID R1.3 — First Four experimental contract and validation kit

This directory contains a pre-design research package for NEREID. It is deliberately outside the Symtropy Cargo workspace: no engine crate, dependency, feature flag, CI gate or existing simulation behavior is changed.

## Objective

Make the First Four morphology families comparable under frozen, branch-specific service contracts and evidence rules. H0–H3 are hypotheses, not generated hulls or ranked designs.

## Contents

- [Programme and execution plan](R13_PROGRAMME.md)
- [Engineering gates](R13_ENGINEERING_GATES.md)
- [32-track benchmark catalogue](R13_BENCHMARK_CATALOG.csv)
- [JSON service contract schema](service-contract.schema.json)
- [Python reference validator](tools/r13_validate.py)
- [Python adversarial tests](tests/test_r13_validate.py)

## Run

```bash
python3 -m unittest discover -s research/nereid/r13/tests -v
python3 research/nereid/r13/tools/r13_validate.py research/nereid/r13/fixtures/synthetic_contract_mode_a.json
```

## Evidence boundary

The validator checks data contracts and arithmetic invariants only. It does not calculate hydrostatics, stability, resistance, seakeeping, structural strength, electrical safety, regulatory compliance or vessel performance. Synthetic fixtures are not NEREID design inputs.

The complete local R1.3 workpack also contains the current research register and a standalone Rust domain prototype; Rust compilation and tests remain pending because the current authoring environment has no Rust toolchain.
