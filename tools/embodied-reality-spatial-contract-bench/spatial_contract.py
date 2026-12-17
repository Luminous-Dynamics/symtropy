# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
#!/usr/bin/env python3
"""Reference validator for Symtropy's Embodied Reality spatial observation contract v0.1.

This is a contract/preflight tool, not a localization system, authentication service,
Mycelix authority implementation, or physical-safety controller.
"""
from __future__ import annotations

from dataclasses import dataclass, asdict
from enum import Enum
import hashlib
import json
import math
from typing import Any, Iterable

SCHEMA_VERSION = "symtropy.spatial-observation/0.1"
SUPPORTED_CONVENTIONS = {
    "ENU_RH", "NED_RH", "OPENCV_RH", "BLENDER_RH", "UNITY_LH", "BEVY_RH"
}


class Admission(str, Enum):
    REJECTED = "REJECTED"
    EVIDENCE_ONLY = "EVIDENCE_ONLY"
    METRIC_OBSERVATION_CANDIDATE = "METRIC_OBSERVATION_CANDIDATE"


@dataclass(frozen=True)
class Policy:
    max_age_ns: int = 100_000_000
    max_future_ns: int = 5_000_000
    max_clock_uncertainty_ns: int = 2_000_000
    quaternion_norm_tolerance: float = 1e-3
    covariance_symmetry_tolerance: float = 1e-9
    covariance_psd_tolerance: float = 1e-10


@dataclass(frozen=True)
class Receipt:
    observation_id: str
    admission: str
    reasons: tuple[str, ...]
    record_sha256: str | None
    action_authorized: bool = False

    def to_dict(self) -> dict[str, Any]:
        result = asdict(self)
        result["reasons"] = list(self.reasons)
        return result


def reference_record_sha256(record: dict[str, Any]) -> str:
    """Hash this Python reference's sorted compact JSON encoding.

    This is deterministic for equivalent JSON-compatible Python values under
    this implementation. It is not a claim of RFC 8785 / JCS cross-language
    canonicalization and does not authenticate the producer or source bytes.
    """
    payload = json.dumps(record, sort_keys=True, separators=(",", ":"),
                         ensure_ascii=False, allow_nan=False).encode("utf-8")
    return hashlib.sha256(payload).hexdigest()


def _finite_number(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(float(value))


def _is_nonempty_string(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _jacobi_min_eigenvalue(matrix: list[list[float]], iterations: int = 256) -> float:
    """Return the smallest eigenvalue of a real symmetric 6x6 matrix.

    Scaling before Jacobi rotations prevents intermediate overflow for valid
    finite matrices with very different physical units or large magnitudes.
    """
    scale = max(abs(value) for row in matrix for value in row)
    if scale == 0.0:
        return 0.0
    a = [[value / scale for value in row] for row in matrix]
    n = len(a)
    for _ in range(iterations):
        p, q = 0, 1
        largest = 0.0
        for i in range(n):
            for j in range(i + 1, n):
                value = abs(a[i][j])
                if value > largest:
                    largest, p, q = value, i, j
        if largest <= 1e-13:
            break
        app, aqq, apq = a[p][p], a[q][q], a[p][q]
        tau = (aqq - app) / (2.0 * apq)
        t = math.copysign(1.0, tau) / (abs(tau) + math.hypot(1.0, tau))
        c = 1.0 / math.sqrt(1.0 + t * t)
        s = t * c
        for k in range(n):
            if k == p or k == q:
                continue
            aik, akq = a[k][p], a[k][q]
            a[k][p] = a[p][k] = c * aik - s * akq
            a[k][q] = a[q][k] = s * aik + c * akq
        a[p][p] = c * c * app - 2.0 * s * c * apq + s * s * aqq
        a[q][q] = s * s * app + 2.0 * s * c * apq + c * c * aqq
        a[p][q] = a[q][p] = 0.0
    return min(a[i][i] for i in range(n)) * scale


def _unknown_fields(value: dict[str, Any], allowed: set[str]) -> bool:
    return any(key not in allowed for key in value)


def _structural_errors(record: dict[str, Any], policy: Policy) -> list[str]:
    errors: list[str] = []
    allowed_top = {
        "schema_version", "observation_id", "producer_id", "sample_sequence",
        "provenance_class", "sensor", "calibration_ref", "frame", "time",
        "pose", "uncertainty", "tracking_status", "evidence_refs",
    }
    if _unknown_fields(record, allowed_top):
        errors.append("UNKNOWN_TOP_LEVEL_FIELDS")
    required = ("schema_version", "observation_id", "producer_id", "sample_sequence",
                "provenance_class", "frame", "time", "pose", "uncertainty",
                "tracking_status", "evidence_refs")
    for key in required:
        if key not in record:
            errors.append(f"MISSING_{key.upper()}")
    if errors:
        return errors
    if record["schema_version"] != SCHEMA_VERSION:
        errors.append("UNSUPPORTED_SCHEMA_VERSION")
    if not _is_nonempty_string(record["observation_id"]):
        errors.append("INVALID_OBSERVATION_ID")
    if not _is_nonempty_string(record["producer_id"]):
        errors.append("INVALID_PRODUCER_ID")
    if not isinstance(record["sample_sequence"], int) or isinstance(record["sample_sequence"], bool) or record["sample_sequence"] < 0:
        errors.append("INVALID_SAMPLE_SEQUENCE")

    provenance = record["provenance_class"]
    if not isinstance(provenance, str) or provenance not in {"MEASURED", "AUTHORED", "SIMULATED", "INFERRED"}:
        errors.append("UNSUPPORTED_PROVENANCE_CLASS")
    tracking_status = record["tracking_status"]
    if not isinstance(tracking_status, str) or tracking_status not in {"TRACKING", "LIMITED", "LOST"}:
        errors.append("UNSUPPORTED_TRACKING_STATUS")

    frame = record["frame"]
    if not isinstance(frame, dict):
        errors.append("INVALID_FRAME_OBJECT")
    else:
        if _unknown_fields(frame, {"parent_frame_id", "child_frame_id", "frame_epoch",
                                   "coordinate_convention", "meters_per_unit", "transform_semantics"}):
            errors.append("UNKNOWN_FRAME_FIELDS")
        for key in ("parent_frame_id", "child_frame_id"):
            if not _is_nonempty_string(frame.get(key)):
                errors.append(f"INVALID_{key.upper()}")
        if frame.get("parent_frame_id") == frame.get("child_frame_id"):
            errors.append("SELF_REFERENTIAL_FRAME")
        if not isinstance(frame.get("frame_epoch"), int) or isinstance(frame.get("frame_epoch"), bool) or frame.get("frame_epoch", -1) < 0:
            errors.append("INVALID_FRAME_EPOCH")
        convention = frame.get("coordinate_convention")
        if not isinstance(convention, str) or convention not in SUPPORTED_CONVENTIONS:
            errors.append("UNSUPPORTED_COORDINATE_CONVENTION")
        if frame.get("transform_semantics") != "PARENT_FROM_CHILD":
            errors.append("UNSUPPORTED_TRANSFORM_SEMANTICS")
        scale = frame.get("meters_per_unit")
        if scale is not None and (not _finite_number(scale) or float(scale) <= 0.0):
            errors.append("INVALID_METRIC_SCALE")

    time = record["time"]
    if not isinstance(time, dict):
        errors.append("INVALID_TIME_OBJECT")
    else:
        if _unknown_fields(time, {"clock_domain_id", "capture_time_ns", "clock_mapping"}):
            errors.append("UNKNOWN_TIME_FIELDS")
        if not _is_nonempty_string(time.get("clock_domain_id")):
            errors.append("INVALID_CLOCK_DOMAIN")
        if (not isinstance(time.get("capture_time_ns"), int)
                or isinstance(time.get("capture_time_ns"), bool)
                or time.get("capture_time_ns", -1) < 0):
            errors.append("INVALID_CAPTURE_TIME")
        mapping = time.get("clock_mapping")
        if (not isinstance(mapping, dict)
                or not isinstance(mapping.get("status"), str)
                or mapping.get("status") not in {"VERIFIED", "UNMAPPED"}):
            errors.append("INVALID_CLOCK_MAPPING")
        else:
            if _unknown_fields(mapping, {"status", "mapping_id", "mapped_runtime_time_ns", "uncertainty_ns", "verification_ref"}):
                errors.append("UNKNOWN_CLOCK_MAPPING_FIELDS")
        if isinstance(mapping, dict) and mapping.get("status") == "VERIFIED":
            if not _is_nonempty_string(mapping.get("mapping_id")):
                errors.append("INVALID_CLOCK_MAPPING_ID")
            if (not isinstance(mapping.get("mapped_runtime_time_ns"), int)
                    or isinstance(mapping.get("mapped_runtime_time_ns"), bool)
                    or mapping.get("mapped_runtime_time_ns", -1) < 0):
                errors.append("INVALID_MAPPED_RUNTIME_TIME")
            if not isinstance(mapping.get("uncertainty_ns"), int) or isinstance(mapping.get("uncertainty_ns"), bool) or mapping.get("uncertainty_ns", -1) < 0:
                errors.append("INVALID_CLOCK_UNCERTAINTY")
            if not _is_nonempty_string(mapping.get("verification_ref")):
                errors.append("MISSING_CLOCK_VERIFICATION_REF")

    pose = record["pose"]
    if not isinstance(pose, dict):
        errors.append("INVALID_POSE_OBJECT")
    else:
        if _unknown_fields(pose, {"translation", "quaternion_xyzw"}):
            errors.append("UNKNOWN_POSE_FIELDS")
        translation = pose.get("translation")
        quaternion = pose.get("quaternion_xyzw")
        if not isinstance(translation, list) or len(translation) != 3 or not all(_finite_number(x) for x in translation):
            errors.append("INVALID_TRANSLATION")
        if not isinstance(quaternion, list) or len(quaternion) != 4 or not all(_finite_number(x) for x in quaternion):
            errors.append("INVALID_QUATERNION")
        elif abs(math.sqrt(sum(float(x) ** 2 for x in quaternion)) - 1.0) > policy.quaternion_norm_tolerance:
            errors.append("NON_UNIT_QUATERNION")

    uncertainty = record["uncertainty"]
    if not isinstance(uncertainty, dict):
        errors.append("INVALID_UNCERTAINTY_OBJECT")
    else:
        if _unknown_fields(uncertainty, {"representation", "ordering", "perturbation_convention", "matrix"}):
            errors.append("UNKNOWN_UNCERTAINTY_FIELDS")
        if uncertainty.get("representation") != "COVARIANCE_6X6":
            errors.append("UNSUPPORTED_UNCERTAINTY_REPRESENTATION")
        if uncertainty.get("ordering") != ["TX", "TY", "TZ", "RX", "RY", "RZ"]:
            errors.append("UNSUPPORTED_COVARIANCE_ORDERING")
        perturbation = uncertainty.get("perturbation_convention")
        if not isinstance(perturbation, str) or perturbation not in {"RIGHT_BODY", "LEFT_PARENT"}:
            errors.append("UNSUPPORTED_PERTURBATION_CONVENTION")
        matrix = uncertainty.get("matrix")
        if not isinstance(matrix, list) or len(matrix) != 6 or any(not isinstance(row, list) or len(row) != 6 for row in matrix):
            errors.append("INVALID_COVARIANCE_SHAPE")
        elif not all(_finite_number(v) for row in matrix for v in row):
            errors.append("NONFINITE_COVARIANCE")
        else:
            tol = policy.covariance_symmetry_tolerance
            if any(abs(float(matrix[i][j]) - float(matrix[j][i])) > tol for i in range(6) for j in range(6)):
                errors.append("NON_SYMMETRIC_COVARIANCE")
            else:
                min_eigen = _jacobi_min_eigenvalue([[float(v) for v in row] for row in matrix])
                if not math.isfinite(min_eigen):
                    errors.append("INVALID_COVARIANCE_EIGENVALUE")
                elif min_eigen < -policy.covariance_psd_tolerance:
                    errors.append("NON_PSD_COVARIANCE")

    evidence_refs = record["evidence_refs"]
    if not isinstance(evidence_refs, list) or not evidence_refs or not all(_is_nonempty_string(x) for x in evidence_refs):
        errors.append("MISSING_OR_INVALID_EVIDENCE_REFS")
    sensor = record.get("sensor")
    if sensor is not None and isinstance(sensor, dict) and _unknown_fields(sensor, {"sensor_id", "acquisition_id", "sensor_kind"}):
        errors.append("UNKNOWN_SENSOR_FIELDS")
    if sensor is not None and not isinstance(sensor, dict):
        errors.append("INVALID_SENSOR_OBJECT")
    if provenance == "MEASURED":
        if (not isinstance(sensor, dict)
                or not _is_nonempty_string(sensor.get("sensor_id"))
                or not _is_nonempty_string(sensor.get("acquisition_id"))
                or not isinstance(sensor.get("sensor_kind"), str)
                or sensor.get("sensor_kind") not in {"CAMERA", "IMU", "DEPTH", "XR_RUNTIME", "LIDAR", "EXTERNAL_TRACKER"}):
            errors.append("MEASURED_SOURCE_MISSING_SENSOR_BINDING")
        calibration = record.get("calibration_ref")
        if not _is_nonempty_string(calibration):
            errors.append("MEASURED_SOURCE_MISSING_CALIBRATION_REF")
    return errors


def validate_observation(record: dict[str, Any], *, now_ns: int, policy: Policy = Policy()) -> Receipt:
    """Validate syntax and conservatively classify the evidence admission level.

    METRIC_OBSERVATION_CANDIDATE does not mean authorized for a physical action.
    It only means that this record satisfies this v0.1 metric-observation preflight.
    """
    observation_id = str(record.get("observation_id", "<missing>")) if isinstance(record, dict) else "<invalid>"
    try:
        digest = reference_record_sha256(record)
    except (TypeError, ValueError):
        digest = None
    if not isinstance(record, dict):
        return Receipt(observation_id, Admission.REJECTED.value, ("RECORD_NOT_OBJECT",), digest)

    errors = _structural_errors(record, policy)
    if digest is None:
        errors.append("NON_CANONICAL_JSON_RECORD_NO_DIGEST")
    if errors:
        return Receipt(observation_id, Admission.REJECTED.value, tuple(sorted(set(errors))), digest)

    reasons: list[str] = []
    if record["provenance_class"] != "MEASURED":
        reasons.append("NON_MEASURED_PROVENANCE")
    frame = record["frame"]
    if frame["meters_per_unit"] is None:
        reasons.append("UNKNOWN_METRIC_SCALE")
    if record["tracking_status"] != "TRACKING":
        reasons.append(f"TRACKING_{record['tracking_status']}")
    mapping = record["time"]["clock_mapping"]
    if mapping["status"] != "VERIFIED":
        reasons.append("CLOCK_DOMAIN_UNMAPPED")
    else:
        mapped = mapping["mapped_runtime_time_ns"]
        uncertainty = mapping["uncertainty_ns"]
        if uncertainty > policy.max_clock_uncertainty_ns:
            reasons.append("CLOCK_MAPPING_UNCERTAINTY_EXCEEDED")
        age = now_ns - mapped
        if age > policy.max_age_ns:
            reasons.append("OBSERVATION_STALE")
        if age < -policy.max_future_ns:
            reasons.append("OBSERVATION_FROM_FUTURE")

    admission = Admission.EVIDENCE_ONLY.value if reasons else Admission.METRIC_OBSERVATION_CANDIDATE.value
    return Receipt(observation_id, admission, tuple(sorted(reasons)), digest, action_authorized=False)


def validate_batch(records: Iterable[dict[str, Any]], *, now_ns: int, policy: Policy = Policy()) -> list[Receipt]:
    """Validate observations and detect duplicate IDs / per-source sequence reuse."""
    records = list(records)
    receipts = [validate_observation(r, now_ns=now_ns, policy=policy) for r in records]
    seen_ids: set[str] = set()
    seen_sequences: set[tuple[str, str, int]] = set()
    for index, record in enumerate(records):
        if not isinstance(record, dict):
            continue
        receipt = receipts[index]
        reasons = list(receipt.reasons)
        reject = False
        oid = record.get("observation_id")
        producer = record.get("producer_id")
        sensor = record.get("sensor", {})
        sensor_id = sensor.get("sensor_id") if isinstance(sensor, dict) else "<none>"
        seq = record.get("sample_sequence")
        if isinstance(oid, str):
            if oid in seen_ids:
                reasons.append("DUPLICATE_OBSERVATION_ID")
                reject = True
            else:
                seen_ids.add(oid)
        key = (str(producer), str(sensor_id), seq) if isinstance(seq, int) and not isinstance(seq, bool) else None
        if key is not None:
            if key in seen_sequences:
                reasons.append("DUPLICATE_SOURCE_SEQUENCE")
                reject = True
            else:
                seen_sequences.add(key)
        if reject:
            receipts[index] = Receipt(receipt.observation_id, Admission.REJECTED.value,
                                      tuple(sorted(set(reasons))), receipt.record_sha256)
    return receipts


def validate_file(path: str, *, now_ns: int) -> dict[str, Any]:
    with open(path, "r", encoding="utf-8") as handle:
        payload = json.load(handle)
    if not isinstance(payload, dict) or not isinstance(payload.get("observations"), list):
        raise ValueError("input must be an object with an observations array")
    receipts = validate_batch(payload["observations"], now_ns=now_ns)
    return {
        "contract_version": SCHEMA_VERSION,
        "records": len(receipts),
        "counts": {admission.value: sum(r.admission == admission.value for r in receipts) for admission in Admission},
        "receipts": [r.to_dict() for r in receipts],
        "action_authority_evaluated": False,
        "physical_truth_established": False,
    }
