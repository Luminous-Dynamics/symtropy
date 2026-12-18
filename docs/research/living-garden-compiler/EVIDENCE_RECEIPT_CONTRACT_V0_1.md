---
title: Evidence Receipt Contract
version: 0.1
status: prototype-contract
date: 2026-12-18
---

# Evidence Receipt Contract v0.1

## Purpose

A landscape compiler must not allow a claim to be supported by evidence of the wrong origin, unit, spatial footprint, time window or measurement quality. This contract qualifies one evidence receipt against one explicit claim requirement.

It is intentionally narrower than a full provenance database. It does not ingest sensor files, validate source authentication, calculate a digest from bytes, resolve legal source authority or perform multi-source statistical fusion.

## Evidence origin is not interchangeable

The model distinguishes:
- DirectMeasurement
- DerivedMeasurement
- ModelEstimate
- PublishedLiterature
- ExpertReview
- Assumption

A policy declares which origins can support a claim. A soil-moisture measurement claim should not be satisfied by a model estimate merely because both values use the same unit.

## Receipt structure

A receipt records:
- stable evidence ID;
- metric and unit;
- origin;
- source ID, URI and SHA-256 digest;
- source-integrity state (verified / unverified / failed);
- site-local coordinate-frame ID where spatial support matters;
- represented area and spatial resolution;
- observation start/end timestamps;
- expected and observed sample counts;
- instrument calibration state;
- uncertainty estimate and unit.

The source-integrity field is an assertion from the ingestion/trust layer. The receipt evaluator does not hash the file or verify the URI itself. Only the ingestion layer may set VERIFIED after checking the underlying bytes and source policy.

## Claim requirement

A claim requirement can constrain:
- metric and unit;
- allowed evidence origins;
- coordinate frame;
- minimum represented area;
- maximum spatial cell/footprint scale;
- required time interval;
- minimum sample count;
- minimum sample completeness;
- source-integrity verification;
- calibration status;
- uncertainty availability.

A "whole property" claim should require adequate coverage or a separately validated sampling design. One sensor point does not automatically represent an entire site. The v0.1 field for spatial coverage is the declared area represented by the measurement/sampling design; this module does not infer that coverage from sensor count.

## Decision semantics

- SUPPORTED: every declared requirement is met.
- NOT_SUPPORTED: a known mismatch or known insufficiency exists.
- UNASSESSED: one or more required attributes are missing or not yet reviewed, with no known contradiction.

If a known failure and an unknown item co-exist, NOT_SUPPORTED takes precedence. Unknown evidence is never treated as a pass.

Reasons are stable enums to make each qualification decision machine-readable and testable. A caller should preserve the receipt, requirement, result, reason list, code version and source-ingestion digest together.

## Limitations and next steps

- One receipt is evaluated at a time; v0.1 does not combine multiple sensors or spatial samples into a statistically valid site-level estimate.
- Coverage and spatial resolution are caller-supplied metadata; a future survey/sensor-layout subsystem must compute or verify them.
- Uncertainty values are carried and checked for presence/units, not fused.
- Temporal validation checks interval coverage and sample completeness; it does not handle irregular sampling, sensor drift or autocorrelation.
- Source verification is delegated upstream.
- Sensitive household data should not be placed in public receipts. Store personal details separately behind access controls and expose only the minimum evidence needed.

The next research target is a spatial sampling planner that chooses sensor/transect placements to reduce uncertainty while satisfying budget, coverage, privacy and maintenance constraints.
