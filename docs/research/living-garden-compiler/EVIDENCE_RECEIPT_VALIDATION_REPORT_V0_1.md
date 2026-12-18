---
title: LGC Evidence Receipt Validation Report
version: 0.1
status: passed
tested_commit: 605d4d62beae9bea82385fbbb7b24ddf73c87552
workflow_run: 50230094628
date: 2026-12-18
---

# Evidence Receipt Validation Report v0.1

## Result

The typed evidence receipt and composite claim graph modules compiled and all included tests passed as part of the standalone crate run.

- Tested commit: `605d4d62beae9bea82385fbbb7b24ddf73c87552`
- Workflow: [GitHub Actions run 50230094628](https://github.com/Luminous-Dynamics/symtropy/actions/runs/50230094628)
- Test module: `research/living-garden-compiler/src/evidence.rs`
- Evidence qualification unit tests: 21
- Composite claim graph unit tests: 8
- Total Rust unit tests: 83/83 passed

## Composite claim graph

The separate claim graph gives a claim an explicit set of named evidence requirements and links each to one unique receipt. It rejects duplicate receipt IDs, duplicate requirement IDs, duplicate links and links to unknown requirements. Missing links or missing receipts produce UNASSESSED; a failed evidence requirement makes the composite claim NOT_SUPPORTED even when another requirement is missing.

Eight graph-level unit tests passed, including supported composite claims, missing-link abstention, missing-receipt abstention, failed-over-unknown precedence and malformed graph rejection.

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
