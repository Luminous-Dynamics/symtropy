---
title: Evidence Claim Qualification Benchmarks
version: 0.1
status: proposed
date: 2026-12-18
---

# Evidence Claim Qualification Benchmarks v0.1

## Goal

Measure whether the evidence layer prevents unsupported claims without turning every missing detail into an opaque hard failure.

## Frozen fixture classes

Positive fixtures:
- verified measured receipt with matching metric and unit;
- adequate spatial coverage and resolution;
- time window fully covers claim interval;
- sufficient sample count and completeness;
- calibration and uncertainty provided when required.

Negative fixtures:
- model estimate presented for a measured-outcome claim;
- metric or unit mismatch;
- coordinate-frame mismatch;
- insufficient spatial coverage;
- coarse spatial resolution;
- too-short time window;
- insufficient sample count or completeness;
- calibration failure;
- source digest failure;
- invalid uncertainty.

Unassessed fixtures:
- missing coordinate frame;
- missing spatial coverage or resolution;
- missing timestamps;
- missing sample counts;
- unverified source;
- calibration not assessed;
- uncertainty not supplied.

## Acceptance targets

- 100% correct classification on the frozen contract fixture suite.
- Zero false SUPPORTED outcomes on the frozen negative corpus.
- Zero missing-required-field cases incorrectly classified SUPPORTED.
- 100% of decisions return stable, machine-readable reason codes.
- Known contradiction dominates missing data: NOT_SUPPORTED takes precedence over UNASSESSED.
- No claim may be labelled MEASURED when its allowed origin excludes DirectMeasurement/DerivedMeasurement as declared by the policy.

## Future statistical evidence benchmarks

The v0.1 rule engine does not perform fusion or uncertainty calibration. A later module must be tested separately for:
- nominal 90% prediction interval coverage on held-out sites/seasons (initial research band 85–95%);
- sensor drift detection and time-to-detection;
- spatial interpolation error versus withheld reference sensors;
- uncertainty reduction per sensor installed;
- robustness to missing-not-at-random observations;
- reproducibility of the same claim from the same receipts and code version.

Do not use a high pass rate as the objective. The objective is appropriate discrimination: accept supported claims, reject contradicted claims and abstain on unknown claims.
