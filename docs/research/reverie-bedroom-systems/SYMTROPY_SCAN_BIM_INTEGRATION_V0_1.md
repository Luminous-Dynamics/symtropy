# REVERIE × Symtropy Scan-to-BIM integration note v0.1

**Status:** Architecture proposal; no source code changed in the existing scan-to-BIM implementation.

## 1. Reuse, do not duplicate

Symtropy already has `docs/research/built-asset/scan-bim/SCAN_BIM_REPLAY_CONTRACT_V0_4.md` and `tools/scan-bim-replay-contract/`. That work defines a manifest/receipt discipline for artifact identity, SHA-256 verification, coordinate frames, SI units, visibility/observation accounting, separate candidate/evaluator artifact roots and explicit metric profiles. Its own status says it does not perform point-cloud parsing, registration, reconstruction, meshing, IFC authoring, ray-cast visibility derivation or the complete official geometric scoring pipeline.

REVERIE should reuse this boundary and add only the bedroom-specific semantics. It should not create a competing BIM replay engine or claim that a verified manifest proves geometric correctness.

## 2. REVERIE room-model extensions

A REVERIE room asset should link to (not replace) the scan-to-BIM asset identity and add:

- room archetype, dimensions, coordinate reference and units;
- envelope assemblies, glazing, shading, door/window states and declared infiltration assumptions;
- supply/extract terminals, transfer paths, filters, silencers and service access zones;
- bed platforms, two occupant zones, pillow and breathing-zone sampling points;
- eye-position reference points for spectral light measurement;
- cold surfaces and condensation-critical interfaces;
- electrical circuits, device power meters and service isolation points;
- equipment model/serial/firmware, configuration digest and maintenance status.

All locations should use one declared room coordinate frame and SI units. A room scan or BIM model may support placement and geometry review; it does not determine actual airflow, thermal comfort, IAQ, sound transmission or sleep outcome.

## 3. Evidence separation

Follow the scan-to-BIM candidate/evaluator separation pattern:

**Candidate side:** room model, sensor metadata, as-built geometry, device configuration, control policy, simulation inputs, measured candidate outputs.

**Evaluator side:** calibration references, independent test fixture identity, holdout assignment, independent airflow/thermal/acoustic measurements, and adjudicated acceptance results.

Never put ground truth, participant identifiers, private dwelling scans, or evaluator-only data in the candidate source package. Public fixtures must be synthetic or explicitly licensed. The receipt should bind manifest bytes, software/configuration digests, model input IDs and output hashes.

## 4. Geometry does not equal environment

Keep separate records for:

1. geometric visibility and scan completeness;
2. sensor coverage and temporal data quality;
3. simulated physical state;
4. measured physical state;
5. occupant-reported comfort/outcomes.

A fully captured BIM surface does not prove that a sensor measured the air at a breathing zone. A CFD contour does not prove that the real diffuser achieved the modeled flow. A valid exposure record does not prove that the sensor is correctly placed or calibrated unless its calibration and placement evidence is independently checked.

## 5. Integration contract

The first integration should be documentation and manifest-level only:

- reference the existing Scan-to-BIM contract and version;
- record exact asset manifest digest and geometry revision;
- define REVERIE sensor/actuator location IDs against the room coordinate frame;
- bind measurement records to the same room/run/configuration identity;
- keep simulation and measured observation namespaces distinct;
- preserve independent evaluator roots and negative-control tests.

A later implementation may add a REVERIE room-profile schema that references scan-to-BIM scene IDs and adds bedroom-specific zones. That schema must be additive, versioned and independently validated before implementation.

## 6. Initial engineering experiment

Use a synthetic reference room to map: two breathing zones, two pillow zones, eye-level light points, supply/extract terminals, a transfer path, bed cold-surface sensors, and HVAC/bed power meters. Then compare the manifest-defined placements with the built room and independently survey actual locations. This creates a reproducible route from architectural design to commissioning without treating the BIM model as truth.

## 7. Non-claims

This integration note does not claim to generate IFC, reconstruct rooms, compute visibility, run CFD, certify SANS compliance, prove calibration, or validate environmental performance. It is a reuse and data-contract proposal that avoids duplicating existing Symtropy work.