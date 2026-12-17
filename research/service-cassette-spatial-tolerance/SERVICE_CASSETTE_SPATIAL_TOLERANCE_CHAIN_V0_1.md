# Service-cassette spatial tolerance chain v0.1

## Purpose and owner boundaries

This adapter composes:

- ABOVEGROUND-SERVICE-CASSETTE-001 #4181 / protocol PR #4183, which requires explicit design datums, host as-built measurements, factory measurements, installation sequence, qualified buffers and final installed-interface evidence.
- Embodied Reality spatial-observation programme #8160 / PR #8161, which defines frame, epoch, coordinate convention, metric scale, capture time, provenance, tracking and 6x6 covariance preflight.

It does not replace either owner and does not infer engineering authority from a preflight result.

## Declared tolerance-chain method

Each interface declares exactly three ordered contributors:

1. HOST_AS_BUILT
2. MODULE_FACTORY
3. INSTALLATION

Every contributor binds a unique observation ID and child frame, nominal translation and XYZW quaternion in the common parent frame, a signed contribution direction, per-axis allocated translation tolerance and allocated rotation tolerance. A distinct final installed-interface observation is mandatory.

The supported method is WORST_CASE_LINEAR_ORDERED_QUATERNION:

- translation residual is measured parent-frame translation converted to metres minus declared nominal translation;
- signed translation residuals are accumulated in declared stage order;
- each translation guard is guard_factor * sqrt(C_ii) * metres_per_unit;
- translation guards are added linearly, making no independence assumption;
- rotational residual is q_observed * inverse(q_nominal), with the declared sign, composed in the declared stage order;
- the rotation guard is guard_factor * sqrt(trace(C_rotation)), accumulated linearly;
- each contributor must satisfy its allocated tolerance;
- stage allocations must not exceed the total interface tolerance on any axis;
- the separately measured final installed interface must satisfy the total tolerance;
- the final measurement must reconcile with the predicted chain within the predeclared reconciliation tolerance.

The guard factor is an engineering multiplier, **not** a probability, confidence level or calibrated coverage guarantee. The parent spatial contract checks the covariance representation; it does not establish covariance calibration.

## Admission and frame requirements

The complete observation set first passes the parent validate_batch function. This preserves duplicate observation-ID and (producer, sensor, sample-sequence) checks across the batch. Each consumed observation must then have a METRIC_OBSERVATION_CANDIDATE receipt, be marked MEASURED, and match:

- exact parent frame ID and frame epoch;
- coordinate convention and metres-per-unit;
- declared child-frame ID;
- PARENT_FROM_CHILD transform semantics;
- TRACKING state;
- LEFT_PARENT covariance perturbation convention.

No coordinate conversion, frame graph traversal or RIGHT_BODY covariance transport is attempted. A mismatch defers the interface rather than guessing.

The parent batch validator is authoritative for observation-ID and per-source sample-sequence uniqueness. Each observation ID may additionally be consumed exactly once in the tolerance chain. Duplicate IDs, cross-interface reuse, unreferenced observations and malformed interface entries reject the case. Chain-closure residuals are not evaluated from an incomplete or deferred contributor stack.

## Dispositions

- **ACCEPT:** all required observations pass parent preflight and the declared geometric chain closes.
- **DEFER:** required observation is absent, is not a metric candidate, is stale/limited or is incompatible with the fixed frame/covariance profile.
- **REJECT:** malformed manifest, duplicate or unused identity, invalid stages, budget violation, rejected parent observation or measured chain outside declared limits.

No result grants action authority.

## Limitations and next work

- No coordinate-frame graph or SE(3) adjoint covariance transport.
- No point-cloud registration, feature extraction, SLAM/VIO or source-byte authentication.
- No calibration verification, metrology traceability or statistical uncertainty coverage.
- No qualified buffer-assembly mechanics; buffer allowance must not become implicit extra tolerance.
- No actual mechanical fit, water leakage, electrical isolation, data throughput, ventilation performance or commissioning.
- No structural, pressure, fire, life-safety, code or product qualification.

A later increment should independently validate frame-transform ancestry and covariance transport, buffer mechanics, repeated assembly-cycle degradation and instrumented laboratory results.