# Service-cassette spatial tolerance integration

**Status:** synthetic-first reference adapter, v0.1. Stacked on the Embodied Reality spatial-observation contract PR #8161. Composes the service-cassette research profile PR #4183 / issue #4181.

## Purpose

Join two existing owner contracts without duplicating either:

- #4183 defines the above-ground service-cassette article, interfaces and tolerance-chain evidence requirements.
- #8161 defines provenance, frame identity, epoch, coordinate convention, metric scale, capture time, pose and covariance preflight.

This increment evaluates whether host-as-built, module-factory and installation contributions agree with a separately measured final installed interface. It is not a measurement system or engineering approval.

## What is added

- A strict manifest schema for per-interface tolerance allocations.
- A deterministic adapter that calls the parent PR's validate_batch over the complete observation set, preserving duplicate-ID and producer/sensor/sample-sequence checks, then applies per-observation frame and tolerance rules.
- Common-frame and epoch checks with no silent transform conversion.
- Translation uncertainty guards and ordered quaternion residual composition.
- Independent final installed-interface closure checks.
- Duplicate, reused and unreferenced observation rejection.
- Deferred outcomes for missing, stale, uncertain or frame-incompatible observations.
- A synthetic stage-only baseline comparison and adversarial tests.
- An exact-parent dependency in CI: the workflow fails if #8161's validator is absent.

## Run on the stacked branch

Install jsonschema==4.26.0, then run:
- python -m unittest discover -s tools/service-cassette-spatial-tolerance-bench/tests -v
- python tools/service-cassette-spatial-tolerance-bench/benchmark.py

## Claim ceiling

An ACCEPT means only that the declared synthetic/reference geometry chain closes under this bounded method. It does not prove source authenticity, calibration, physical truth, statistical coverage, fit/function, leak-tightness, electrical/data performance, commissioning, safety, code compliance or permission to actuate.

The adapter does not replace the service-cassette profile, the spatial-observation validator, physical metrology, the panel-disassembly oracle or any responsible engineering owner.