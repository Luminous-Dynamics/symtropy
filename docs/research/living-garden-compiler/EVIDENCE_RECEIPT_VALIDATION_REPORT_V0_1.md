---
title: LGC Evidence Receipt Validation Report
version: 0.1
status: passed
tested_commit: 0f844b9709040bbac39d067fbeb379a5173f60fa
workflow_run: 50229566788
date: 2026-12-18
---

# Evidence Receipt Validation Report v0.1

## Result

The typed evidence receipt and claim-support qualification module compiled and all included tests passed as part of the standalone crate run.

- Tested commit: `0f844b9709040bbac39d067fbeb379a5173f60fa`
- Workflow: [GitHub Actions run 50229566788](https://github.com/Luminous-Dynamics/symtropy/actions/runs/50229566788)
- Test module: `research/living-garden-compiler/src/evidence.rs`
- Evidence qualification unit tests: included in the 75/75 Rust unit tests

## Contract coverage

The tests cover:
- valid measured receipt supporting a correctly scoped claim;
- model estimate rejected when a direct measurement is required;
- wrong metric/unit and wrong coordinate frame;
- insufficient or unassessed spatial coverage;
- inadequate spatial resolution;
- insufficient time window;
- insufficient sample count and sample completeness;
- failed and unassessed calibration;
- unverified and failed source integrity;
- missing uncertainty;
- malformed SHA-256 string;
- uncertainty with mismatched unit;
- known contradiction taking precedence over missing/unassessed metadata;
- invalid requirement and receipt counts.

## Decision semantics

- SUPPORTED: all declared requirements were met.
- NOT_SUPPORTED: a known contradiction or insufficiency exists.
- UNASSESSED: a required field is missing or not reviewed, without a known contradiction.

No unknown value is converted to a pass.

## Limits

The module does not calculate a SHA-256 digest from source bytes, prove that a URI is authentic, estimate coverage from sensor geometry, combine multiple sensors statistically, detect drift, or calibrate uncertainty distributions. The trusted ingestion/survey layer must verify source bytes and supply the digest-integrity assertion. The evidence model qualifies one receipt against one requirement; spatial sampling design and multi-receipt uncertainty fusion remain separate future work.

A software-supported evidence claim is not a food-safety, legal, laboratory or professional certification.
