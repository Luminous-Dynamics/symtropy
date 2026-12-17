# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Service-cassette tolerance-chain adapter for spatial-observation v0.1.

This module composes the existing Embodied Reality observation preflight. It is
not a metrology system, calibration authority, structural/MEP solver, fit test,
or permission-to-actuation system. An ACCEPT result means only that the
synthetic/reference tolerance chain closes under the declared method.
"""
from __future__ import annotations

from dataclasses import dataclass
import math
from typing import Any, Callable

SCHEMA_VERSION = "symtropy.service-cassette-tolerance-chain/0.1"
REQUIRED_STAGES = ("HOST_AS_BUILT", "MODULE_FACTORY", "INSTALLATION")


@dataclass(frozen=True)
class Result:
    case_id: str
    disposition: str
    reason_codes: tuple[str, ...]
    interface_results: tuple[dict[str, Any], ...]
    action_authorized: bool = False

    def to_dict(self) -> dict[str, Any]:
        return {
            "case_id": self.case_id,
            "disposition": self.disposition,
            "reason_codes": list(self.reason_codes),
            "interface_results": list(self.interface_results),
            "action_authorized": False,
        }


def _finite(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(float(value))


def _vec(value: Any, length: int) -> bool:
    return isinstance(value, list) and len(value) == length and all(_finite(x) for x in value)


def _unit_quaternion(value: Any) -> bool:
    if not _vec(value, 4):
        return False
    norm = math.sqrt(sum(float(x) * float(x) for x in value))
    return math.isfinite(norm) and abs(norm - 1.0) <= 1e-3


def _qnormalize(q: list[float]) -> tuple[float, float, float, float]:
    n = math.sqrt(sum(x * x for x in q))
    if not math.isfinite(n) or n <= 1e-15:
        raise ValueError("INVALID_QUATERNION")
    return tuple(x / n for x in q)  # type: ignore[return-value]


def _qmul(a: tuple[float, ...], b: tuple[float, ...]) -> tuple[float, float, float, float]:
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return (
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    )


def _qinv(q: tuple[float, ...]) -> tuple[float, float, float, float]:
    return (-q[0], -q[1], -q[2], q[3])


def _qangle(q: tuple[float, ...]) -> float:
    qn = _qnormalize(list(q))
    # q and -q represent the same orientation; use the shortest geodesic.
    w = min(1.0, max(0.0, abs(qn[3])))
    return 2.0 * math.acos(w)


def _qdistance(a: tuple[float, ...], b: tuple[float, ...]) -> float:
    return _qangle(_qmul(a, _qinv(b)))


def _observation_uncertainty(record: dict[str, Any], meters_per_unit: float, guard: float) -> tuple[list[float], float]:
    matrix = record["uncertainty"]["matrix"]
    translation = [guard * math.sqrt(max(0.0, float(matrix[i][i]))) * meters_per_unit for i in range(3)]
    # sqrt(trace) bounds the standard deviation in any unit rotational
    # direction for the declared parent-frame covariance; guard is an
    # engineering multiplier, not a probability/coverage claim.
    rotation = guard * math.sqrt(sum(max(0.0, float(matrix[i][i])) for i in range(3, 6)))
    return translation, rotation


def _measurement(record: dict[str, Any], *, receipt: Any, parent_frame: dict[str, Any],
                 child_frame_id: str) -> tuple[str, list[str]]:
    if receipt is None:
        return "REJECT", ["OBSERVATION_RECEIPT_MISSING"]
    admission = getattr(receipt, "admission", None)
    reasons = list(getattr(receipt, "reasons", ()))
    if admission == "REJECTED":
        return "REJECT", ["OBSERVATION_REJECTED", *reasons]
    if admission != "METRIC_OBSERVATION_CANDIDATE":
        return "DEFER", ["OBSERVATION_NOT_METRIC_CANDIDATE", *reasons]
    if record.get("provenance_class") != "MEASURED":
        return "DEFER", ["OBSERVATION_NOT_MEASURED"]
    frame = record.get("frame", {})
    expected = parent_frame
    checks = (
        (frame.get("parent_frame_id") == expected["parent_frame_id"], "PARENT_FRAME_MISMATCH"),
        (frame.get("frame_epoch") == expected["frame_epoch"], "FRAME_EPOCH_MISMATCH"),
        (frame.get("coordinate_convention") == expected["coordinate_convention"], "COORDINATE_CONVENTION_MISMATCH"),
        (_finite(frame.get("meters_per_unit")) and abs(float(frame["meters_per_unit"]) - float(expected["meters_per_unit"])) <= 1e-12, "FRAME_SCALE_MISMATCH"),
        (frame.get("transform_semantics") == "PARENT_FROM_CHILD", "TRANSFORM_SEMANTICS_UNSUPPORTED"),
        (frame.get("child_frame_id") == child_frame_id, "CHILD_FRAME_MISMATCH"),
        (record.get("tracking_status") == "TRACKING", "TRACKING_NOT_STABLE"),
        (record.get("uncertainty", {}).get("perturbation_convention") == "LEFT_PARENT", "COVARIANCE_CONVENTION_UNSUPPORTED"),
    )
    failed = [reason for ok, reason in checks if not ok]
    return ("DEFER", failed) if failed else ("ACCEPT", [])


def _stage_residual(contributor: dict[str, Any], record: dict[str, Any], guard: float,
                    meters_per_unit: float) -> tuple[list[float], tuple[float, float, float, float], list[float], float, list[str]]:
    observed = record["pose"]["translation"]
    nominal = contributor["nominal_translation_m"]
    residual = [(float(observed[i]) * meters_per_unit - float(nominal[i])) for i in range(3)]
    uq_t, uq_r = _observation_uncertainty(record, meters_per_unit, guard)
    q_obs = _qnormalize(record["pose"]["quaternion_xyzw"])
    q_nom = _qnormalize(contributor["nominal_quaternion_xyzw"])
    q_error = _qnormalize(list(_qmul(q_obs, _qinv(q_nom))))
    if int(contributor["rotation_sign"]) < 0:
        q_error = _qinv(q_error)
    if int(contributor["translation_sign"]) < 0:
        residual = [-x for x in residual]
    angle = _qangle(q_error)
    allocated_t = [float(x) for x in contributor["allocated_translation_tolerance_m"]]
    allocated_r = float(contributor["allocated_rotation_tolerance_rad"])
    stage_reasons = []
    for axis in range(3):
        if abs(residual[axis]) + uq_t[axis] > allocated_t[axis] + 1e-12:
            stage_reasons.append(f"STAGE_TRANSLATION_BUDGET_EXCEEDED_{axis}")
    if angle + uq_r > allocated_r + 1e-12:
        stage_reasons.append("STAGE_ROTATION_BUDGET_EXCEEDED")
    return residual, q_error, uq_t, uq_r, stage_reasons  # type: ignore[return-value]


def evaluate_chain(manifest: dict[str, Any], observations: list[dict[str, Any]], *, now_ns: int,
                   observation_validator: Callable[..., Any] | None = None,
                   observation_batch_validator: Callable[..., Any] | None = None) -> Result:
    """Evaluate one cassette tolerance-chain case.

    The production path uses the parent PR's validate_batch so duplicate
    observation IDs and producer/sensor source-sequence reuse are checked over
    the complete input set. Single-record injection is retained for isolated
    algorithm tests; stacked integration tests exercise the parent batch path.
    """
    if not isinstance(manifest, dict):
        return Result("", "REJECT", ("MANIFEST_NOT_OBJECT",), ())
    case_id = str(manifest.get("case_id", ""))
    reasons: set[str] = set()
    if manifest.get("schema_version") != SCHEMA_VERSION:
        return Result(case_id, "REJECT", ("MANIFEST_SCHEMA_VERSION_INVALID",), ())
    if not isinstance(observations, list):
        return Result(case_id, "REJECT", ("OBSERVATIONS_NOT_ARRAY",), ())
    if not isinstance(now_ns, int) or isinstance(now_ns, bool) or now_ns < 0:
        return Result(case_id, "REJECT", ("NOW_NS_INVALID",), ())
    if observation_batch_validator is None and observation_validator is None:
        from spatial_contract import validate_batch  # supplied by stacked PR #8161
        observation_batch_validator = validate_batch
    obs_map: dict[str, dict[str, Any]] = {}
    for obs in observations:
        if not isinstance(obs, dict) or not isinstance(obs.get("observation_id"), str) or not obs["observation_id"]:
            reasons.add("OBSERVATION_ID_INVALID")
            continue
        oid = obs["observation_id"]
        if oid in obs_map:
            reasons.add("DUPLICATE_OBSERVATION_ID")
        else:
            obs_map[oid] = obs
    if reasons:
        return Result(case_id, "REJECT", tuple(sorted(reasons)), ())

    try:
        if observation_batch_validator is not None:
            batch_receipts = observation_batch_validator(observations, now_ns=now_ns)
        else:
            batch_receipts = [observation_validator(record, now_ns=now_ns) for record in observations]
    except Exception:
        return Result(case_id, "REJECT", ("OBSERVATION_BATCH_VALIDATOR_ERROR",), ())
    if not isinstance(batch_receipts, list) or len(batch_receipts) != len(observations):
        return Result(case_id, "REJECT", ("OBSERVATION_BATCH_RECEIPT_COUNT_INVALID",), ())
    if observation_batch_validator is not None:
        receipt_map = {getattr(receipt, "observation_id", None): receipt for receipt in batch_receipts}
    else:
        receipt_map = {record["observation_id"]: receipt for record, receipt in zip(observations, batch_receipts)}

    frame = manifest.get("reference_frame", {})
    if not isinstance(frame, dict) or not all((
        isinstance(frame.get("parent_frame_id"), str) and frame["parent_frame_id"],
        isinstance(frame.get("frame_epoch"), int) and not isinstance(frame.get("frame_epoch"), bool) and frame["frame_epoch"] >= 0,
        isinstance(frame.get("coordinate_convention"), str) and frame["coordinate_convention"],
        _finite(frame.get("meters_per_unit")) and float(frame["meters_per_unit"]) > 0,
    )):
        return Result(case_id, "REJECT", ("REFERENCE_FRAME_INVALID",), ())
    guard = manifest.get("uncertainty_guard_factor")
    if not _finite(guard) or float(guard) < 0:
        return Result(case_id, "REJECT", ("UNCERTAINTY_GUARD_INVALID",), ())
    guard = float(guard)
    mpu = float(frame["meters_per_unit"])
    interfaces = manifest.get("interfaces")
    if not isinstance(interfaces, list) or not interfaces:
        return Result(case_id, "REJECT", ("INTERFACES_MISSING",), ())
    used_observations: set[str] = set()
    global_reject = False
    seen_interfaces: set[str] = set()
    output: list[dict[str, Any]] = []
    for interface in interfaces:
        local: set[str] = set()
        if not isinstance(interface, dict):
            reasons.add("INTERFACE_NOT_OBJECT")
            global_reject = True
            output.append({
                "interface_id": "",
                "disposition": "REJECT",
                "reason_codes": ["INTERFACE_NOT_OBJECT"],
                "action_authorized": False,
            })
            continue
        iid = interface.get("interface_id")
        if not isinstance(iid, str) or not iid or iid in seen_interfaces:
            local.add("INTERFACE_ID_INVALID_OR_DUPLICATE")
        seen_interfaces.add(iid if isinstance(iid, str) else "")
        if interface.get("stack_method") != "WORST_CASE_LINEAR_ORDERED_QUATERNION":
            local.add("UNSUPPORTED_STACK_METHOD")
        tol_t = interface.get("total_translation_tolerance_m")
        tol_r = interface.get("total_rotation_tolerance_rad")
        reconcile_t = interface.get("reconciliation_translation_tolerance_m")
        reconcile_r = interface.get("reconciliation_rotation_tolerance_rad")
        if not (_vec(tol_t, 3) and all(x > 0 for x in tol_t) and _finite(tol_r) and tol_r > 0 and
                _vec(reconcile_t, 3) and all(x >= 0 for x in reconcile_t) and _finite(reconcile_r) and reconcile_r >= 0):
            local.add("INTERFACE_TOLERANCE_INVALID")
            tol_t, tol_r, reconcile_t, reconcile_r = [0.0]*3, 0.0, [0.0]*3, 0.0
        contributors = interface.get("contributors")
        if not isinstance(contributors, list) or [x.get("stage") for x in contributors if isinstance(x, dict)] != list(REQUIRED_STAGES):
            local.add("CONTRIBUTOR_STAGE_SET_OR_ORDER_INVALID")
            contributors = contributors if isinstance(contributors, list) else []
        stage_budget_t = [0.0, 0.0, 0.0]
        stage_budget_r = 0.0
        stack_complete = "CONTRIBUTOR_STAGE_SET_OR_ORDER_INVALID" not in local
        for c in contributors:
            if not isinstance(c, dict):
                local.add("CONTRIBUTOR_INVALID")
                stack_complete = False
                continue
            if not (_vec(c.get("nominal_translation_m"), 3) and _vec(c.get("nominal_quaternion_xyzw"), 4) and
                    _vec(c.get("allocated_translation_tolerance_m"), 3) and
                    all(x > 0 for x in c.get("allocated_translation_tolerance_m", [])) and
                    _unit_quaternion(c.get("nominal_quaternion_xyzw")) and
                    _finite(c.get("allocated_rotation_tolerance_rad")) and c["allocated_rotation_tolerance_rad"] > 0 and
                    isinstance(c.get("translation_sign"), int) and not isinstance(c.get("translation_sign"), bool) and c.get("translation_sign") in (-1, 1) and
                    isinstance(c.get("rotation_sign"), int) and not isinstance(c.get("rotation_sign"), bool) and c.get("rotation_sign") in (-1, 1) and
                    isinstance(c.get("observation_id"), str) and bool(c.get("observation_id")) and
                    isinstance(c.get("child_frame_id"), str) and bool(c.get("child_frame_id"))):
                local.add("CONTRIBUTOR_FIELDS_INVALID")
                stack_complete = False
                continue
            for axis in range(3):
                stage_budget_t[axis] += float(c["allocated_translation_tolerance_m"][axis])
            stage_budget_r += float(c["allocated_rotation_tolerance_rad"])
        if any(stage_budget_t[i] > float(tol_t[i]) + 1e-12 for i in range(3)) or stage_budget_r > float(tol_r) + 1e-12:
            local.add("ALLOCATED_STAGE_BUDGET_EXCEEDS_TOTAL")

        stack_residual = [0.0, 0.0, 0.0]
        stack_u = [0.0, 0.0, 0.0]
        stack_q = (0.0, 0.0, 0.0, 1.0)
        stack_rot_u = 0.0
        for c in contributors:
            if not isinstance(c, dict) or not isinstance(c.get("observation_id"), str) or not c.get("observation_id"):
                stack_complete = False
                continue
            oid = c["observation_id"]
            if oid in used_observations:
                local.add("OBSERVATION_REUSED_ACROSS_CHAIN")
                stack_complete = False
                continue
            used_observations.add(oid)
            obs = obs_map.get(oid)
            if obs is None:
                local.add("CONTRIBUTOR_OBSERVATION_MISSING")
                stack_complete = False
                continue
            admission, obs_reasons = _measurement(obs, receipt=receipt_map.get(oid), parent_frame=frame,
                                                  child_frame_id=c["child_frame_id"])
            if admission == "REJECT":
                local.add("CONTRIBUTOR_OBSERVATION_REJECTED")
                stack_complete = False
                continue
            elif admission == "DEFER":
                local.update(obs_reasons)
                stack_complete = False
                continue
            try:
                residual, q_error, uq_t, uq_r, stage_reasons = _stage_residual(c, obs, guard, mpu)
            except (KeyError, TypeError, ValueError, OverflowError):
                local.add("CONTRIBUTOR_GEOMETRY_INVALID")
                stack_complete = False
                continue
            local.update(stage_reasons)
            for axis in range(3):
                stack_residual[axis] += residual[axis]
                stack_u[axis] += uq_t[axis]
            stack_rot_u += uq_r
            # All stage errors are encoded in the common parent frame.
            stack_q = _qnormalize(list(_qmul(q_error, stack_q)))

        installed = interface.get("installed_measurement")
        if not isinstance(installed, dict) or not isinstance(installed.get("observation_id"), str) or not isinstance(installed.get("child_frame_id"), str) or not _vec(installed.get("nominal_translation_m"), 3) or not _unit_quaternion(installed.get("nominal_quaternion_xyzw")):
            local.add("INSTALLED_MEASUREMENT_DEFINITION_INVALID")
        else:
            oid = installed["observation_id"]
            if oid in used_observations:
                local.add("INSTALLED_OBSERVATION_REUSED")
            used_observations.add(oid)
            obs = obs_map.get(oid)
            if obs is None:
                local.add("INSTALLED_OBSERVATION_MISSING")
            else:
                admission, obs_reasons = _measurement(obs, receipt=receipt_map.get(oid), parent_frame=frame,
                                                      child_frame_id=installed["child_frame_id"])
                if admission == "REJECT":
                    local.add("INSTALLED_OBSERVATION_REJECTED")
                elif admission == "DEFER":
                    local.update(obs_reasons)
                else:
                    final_residual = [float(obs["pose"]["translation"][i])*mpu - float(installed["nominal_translation_m"][i]) for i in range(3)]
                    final_u, final_rot_u = _observation_uncertainty(obs, mpu, guard)
                    final_q = _qnormalize(list(_qmul(_qnormalize(obs["pose"]["quaternion_xyzw"]),
                                                        _qinv(_qnormalize(installed["nominal_quaternion_xyzw"])))) )
                    for axis in range(3):
                        if abs(final_residual[axis]) + final_u[axis] > float(tol_t[axis]) + 1e-12:
                            local.add(f"FINAL_TRANSLATION_BUDGET_EXCEEDED_{axis}")
                        if stack_complete and abs(final_residual[axis] - stack_residual[axis]) + final_u[axis] + stack_u[axis] > float(reconcile_t[axis]) + 1e-12:
                            local.add(f"TRANSLATION_CHAIN_NOT_CLOSED_{axis}")
                    if _qangle(final_q) + final_rot_u > float(tol_r) + 1e-12:
                        local.add("FINAL_ROTATION_BUDGET_EXCEEDED")
                    if stack_complete and _qdistance(final_q, stack_q) + final_rot_u + stack_rot_u > float(reconcile_r) + 1e-12:
                        local.add("ROTATION_CHAIN_NOT_CLOSED")

        defer_prefixes = (
            "CONTRIBUTOR_OBSERVATION_MISSING", "INSTALLED_OBSERVATION_MISSING",
            "OBSERVATION_NOT_", "PARENT_FRAME_MISMATCH", "FRAME_EPOCH_MISMATCH",
            "COORDINATE_CONVENTION_MISMATCH", "FRAME_SCALE_MISMATCH",
            "TRANSFORM_SEMANTICS_UNSUPPORTED", "CHILD_FRAME_MISMATCH",
            "TRACKING_NOT_STABLE", "COVARIANCE_CONVENTION_UNSUPPORTED",
        )
        if not local:
            interface_disposition = "ACCEPT"
        elif any(reason.startswith(("OBSERVATION_REJECTED", "CONTRIBUTOR_OBSERVATION_REJECTED", "INSTALLED_OBSERVATION_REJECTED")) for reason in local):
            interface_disposition = "REJECT"
        elif any(reason.startswith(defer_prefixes) for reason in local):
            interface_disposition = "DEFER"
        else:
            interface_disposition = "REJECT"
        output.append({
            "interface_id": iid if isinstance(iid, str) else "",
            "disposition": interface_disposition,
            "reason_codes": sorted(local),
            "stack_translation_residual_m": stack_residual,
            "stack_translation_guard_m": stack_u,
            "stack_rotation_guard_rad": stack_rot_u,
            "action_authorized": False,
        })
        reasons.update(local)
    unused_observations = set(obs_map) - used_observations
    if unused_observations:
        reasons.add("OBSERVATION_UNREFERENCED")
        global_reject = True
    disposition = "ACCEPT"
    if global_reject or any(x["disposition"] == "REJECT" for x in output):
        disposition = "REJECT"
    elif any(x["disposition"] == "DEFER" for x in output):
        disposition = "DEFER"
    return Result(case_id, disposition, tuple(sorted(reasons)), tuple(output), False)