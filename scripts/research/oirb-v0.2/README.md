# OIRB v0.2 — Benchmark Assurance Tooling

This folder contains a standard-library Python validator, a Draft 2020-12 run-receipt schema, adversarial tests and an illustrative fixture. Each arm records provider/model revision plus model, scaffold and toolset digests so comparisons are interpretable and auditable.

## Run locally

```bash
python -m unittest discover -s scripts/research/oirb-v0.2/tests -v
python scripts/research/oirb-v0.2/validate_run_receipt.py scripts/research/oirb-v0.2/fixtures/example_confirmatory_receipt.json
```

The example receipt has `example_only: true`. It is a structural fixture, not an experiment result.

The validator checks source revision, harness/environment and scenario/oracle/corpus digests; seed registration and separation; matched policy arms; contamination controls; effect-level channel coverage; cost budgets; trace/replay identity; statistical unit and preregistered analysis; human calibration for judges; and critical non-compensatory security gates.

A valid receipt is procedural evidence only. It does not authenticate signatures, prove complete instrumentation, eliminate contamination or prove a proposition true.
