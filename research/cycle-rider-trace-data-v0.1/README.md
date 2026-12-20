# Cycle Rider Trace Data Contract v0.1

**Status:** research data-interface prototype; synthetic fixtures only.  
**Snapshot:** 20 December 2026.

## Purpose

A versioned, machine-checkable record for one rider–cycle–load test run. Each trace binds an exact vehicle configuration to maneuver context, rider pseudonym, load placement, sensor calibration, clock alignment, raw signal artifacts and observed outcome.

This is a data contract and ingestion-quality gate. It is not a bicycle dynamics solver, rider-control model, safety qualification or claim that synthetic records represent real riding.

## Why this is the next layer

The research baseline has progressed from canonical Whipple equations (#8291), longitudinal braking/load-transfer screening (#8282), structural evidence boundaries (#8294) and rear-frame-fixed inertia composition (#8297). The next gap is synchronized, comparable multi-domain evidence.

- Napper, Siew and Ang (2026), *Space for cycling: A scoping review of recent evidence on the dynamic envelope for bicycle riding*, synthesizes 42 studies and reports unresolved generalization across rider experience, vehicle type, geography, trip purpose, curves and obstacle avoidance. DOI: https://doi.org/10.1016/j.trip.2025.101800
- Niccolai et al. (2026), *Investigation of User Behavior in Pedal-Assisted Vehicles: From Field Testing to Driving Cycle*, derives a Florence delivery e-cargo cycle from 50 km and four riders on one Long John and one urban route. It reports 2.1% speed–acceleration probability-distribution root-sum-square difference for its generated cycle. This is a useful reference, not a universal SOTA score. DOI: https://doi.org/10.3390/engproc2026131018
- Bush and Zhang (2025), *Modeling Human Steering Behavior Using a Custom Robotic Bicycle*, fits a cascaded rider controller to five subjects on a robotic bicycle. It is a rider-control reference, not validation of a loaded cargo-cycle model. DOI: https://doi.org/10.1016/j.ifacol.2025.12.264
- Vrignaud et al. (2024) describe an instrumented cargo-cycle method measuring steering, saddle and pedal forces, steering movement and velocity. DOI: https://doi.org/10.24352/UB.OVGU-2024-054

## Paradigm shift

**One run = one immutable evidence trace.** Never split adjacent samples from the same run across calibration and validation. Split at rider level first, then hold out vehicle configurations, loads, routes and surfaces where the research question requires generalization.

Preserve raw artifacts and SHA-256. Do not silently interpolate, resample, remove spikes, drop aborted runs or replace damaged files. Any filtering or derived channel must be a separate, versioned transformation with source hashes and explicit parameters.

## Record model

The JSON Schema is Draft 2020-12. Each trace requires stable trace/session/protocol/test-article identifiers and configuration digest; vehicle architecture; load items and attachment classes; a rider pseudonym and coarse experience band; maneuver, surface, environment and run outcome; sensor identity, units, nominal rate, clock domain, offset and synchronization uncertainty; calibration status and uncertainty; raw CSV artifact path, byte-independent hash, sample count and signal columns; and evidence class (`synthetic`, `measured` or `published_derived`).

Measured human-rider records require ethics, consent and data-custodian references. These are opaque references only; consent documents remain outside the public bundle. Synthetic fixtures require generator name and seed. Published-derived records require a source URI and derivation description.

The v0.1 privacy contract prohibits direct identifiers, precise geolocation and raw media in the trace record. A rider code must be pseudonymous and must not be reversibly derived from identity.

## Validation

Run locally:

```sh
python -m pip install -r requirements.txt
python tools/validate_dataset.py
```

The validator checks schema and evidence-class provenance; unique trace/channel IDs; rider-disjoint partitions; artifact path containment; raw-file SHA-256; expected CSV columns and sample counts; numeric finiteness; strictly increasing timestamps; nominal sample-rate tolerance; and maximum inter-sample gap ratio.

Frozen negative controls must be rejected: rider split leakage, bad artifact hash and reversed timestamps. Fixtures are generated examples, not measurements.

## Benchmarks and staged qualification

See [docs/benchmark-protocol.md](docs/benchmark-protocol.md). Hard integrity goals are 100% hash verification, 100% sample accounting, zero duplicate IDs, zero rider leakage, zero false acceptance of frozen negative controls, and retention of all aborted/unstable/contact-loss/sensor-fault outcomes.

Model-performance targets must be set after sensor repeatability and calibration are measured. Report per-domain RMSE/MAE, peak magnitude/timing error, phase/latency error, tail errors and uncertainty-interval coverage. A provisional target is 92–98% empirical coverage for nominal 95% prediction intervals on held-out runs, with interval width also reported.

For mission-cycle synthesis, report speed–acceleration joint-distribution error, stop/start behavior and peak/p95/p99 preservation. The Florence study's 2.1% SAPD result may be an aspiration for a comparable metric, not a pass/fail threshold across different routes, binning, riders or vehicles.

- **T0 — software contract:** schema, hashes, timestamp checks, split leakage and frozen negative controls.
- **T1 — sensor bench:** calibration traceability, mounting/orientation, clock-offset/drift characterization and repeatability.
- **T2 — controlled course:** staged straight, steady-turn, weave, low-speed and braking maneuvers with measured loads.
- **T3 — mission route:** representative routes, stops, grades, surface changes and rider behavior.
- **T4 — external replication:** independent teams, multiple vehicle architectures, routes and rider cohorts.

T0 does not qualify T1–T4. Human testing requires appropriate ethics review, informed consent, risk assessment, supervision, protective equipment and stop criteria.

## Standards boundary

EN 17860-3:2024 includes a dynamic lateral tipping test for multi-track carrier cycles at 0.99 m/s² centripetal acceleration, with no visible wheel lift during the prescribed circle test. This is one architecture-specific compliance check, not a universal benchmark for single-track cycles or a replacement for rider/load/route testing. Use the applicable licensed standard and target-market requirements.

## Claim ceiling

A passing validator proves only that the declared evidence package satisfies this interface and integrity checks. It does not prove sensor calibration is correct, the rider cohort is representative, the dynamics model is valid, the vehicle is safe, a standard is met or a product is superior.
