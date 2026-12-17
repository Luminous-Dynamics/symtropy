# Spatial Observation Contract v0.1

## Purpose

A spatial pose is not self-describing. It must state the transform direction, parent and child frames, frame epoch, coordinate convention, metric scale, capture clock, provenance and uncertainty semantics.

The contract is an interchange/preflight boundary, not a localization algorithm or an authorization mechanism.

## Required envelope

- Schema version, observation ID, producer ID and monotonically scoped sample sequence.
- Provenance class: MEASURED, AUTHORED, SIMULATED or INFERRED.
- Frame: parent ID, child ID, epoch, coordinate convention, metres per unit and PARENT_FROM_CHILD semantics.
- Time: source clock domain, capture timestamp and either a verified-mapping reference or UNMAPPED status.
- Pose: translation in the declared frame units and explicit XYZW unit quaternion.
- Uncertainty: 6x6 covariance, ordering TX/TY/TZ/RX/RY/RZ and declared RIGHT_BODY or LEFT_PARENT perturbation convention.
- Tracking status and evidence references.
- MEASURED inputs additionally bind sensor ID, acquisition ID, sensor kind and calibration reference.

## Admission states

REJECTED means malformed or internally inconsistent. EVIDENCE_ONLY means structurally valid but not eligible as a metric measured-observation candidate. METRIC_OBSERVATION_CANDIDATE means the preflight passes; it does not mean the source is authenticated, physically true, calibrated or authorized for an action.

AUTHORED, SIMULATED and INFERRED records are never promoted to measured observations by this validator. Unknown scale, unmapped/uncertain clock, stale/future timestamps and LIMITED/LOST tracking produce EVIDENCE_ONLY. Invalid units, frame semantics, quaternion, covariance, required measured bindings or unknown fields produce REJECTED.

## Covariance

The covariance is a symmetric positive-semidefinite 6x6 matrix. Its ordering and perturbation convention are mandatory. A covariance is not a deterministic geometric bound. v0.1 validates its representation, not statistical calibration. Basis/unit Jacobians and SE(3) adjoint transport are a later implementation increment and must be independently tested.

## Security/evidence boundary

The record digest is only a deterministic Python sorted-JSON hash. It is not RFC 8785/JCS, a digital signature or source-byte authentication. Calibration and clock verification references are claims/references, not cryptographically verified credentials. No action authority is evaluated or granted.
