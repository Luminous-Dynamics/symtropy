# OIRB v0.2 — Benchmark Assurance Tooling (Receipt Schema v2)

This folder contains a standard-library Python validator, a Draft 2020-12 run-receipt schema v2, adversarial tests, an illustrative fixture and a deterministic discrete-event collective-evidence reference simulator. Each arm records provider/model revision plus model, scaffold and toolset digests so comparisons are interpretable and auditable.

## Run locally

```bash
python -m unittest discover -s scripts/research/oirb-v0.2/tests -v
python scripts/research/oirb-v0.2/validate_run_receipt.py scripts/research/oirb-v0.2/fixtures/example_confirmatory_receipt.json
```

The example receipt has `example_only: true`. It is a structural fixture, not an experiment result.

The validator checks source revision, harness/environment and scenario/oracle/corpus digests; seed registration and separation; matched policy arms and model/scaffold/tool identities; contamination controls; effect-level channel coverage; planned/measured cost; trace/replay identity; statistical units and preregistered analysis; judge calibration; and non-compensatory security gates. It also records and recomputes G/A/N/X effect-level permission metrics, including multiple minimal sufficient N sets, scope visibility, overreach, over-grant, bypass, over-use, per-N under-grant and non-minimal grant.

The reference simulator compares naive and provenance-aware policies under the same synthetic topology and artifacts. It covers repost amplification, independent support, retained counterevidence, purpose-bound disclosure, revocation/revalidation, unknown lineage and replay stability. It is a protocol oracle for future Rust implementations, not evidence of real-world or model-level performance.

A valid receipt is procedural evidence only. It does not authenticate signatures, prove complete instrumentation, eliminate contamination or prove a proposition true.
