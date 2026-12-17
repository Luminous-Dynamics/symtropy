#!/usr/bin/env python3
"""CAP-Q co-firing evidence gate. This is not a materials solver or product certification."""
from __future__ import annotations
from dataclasses import dataclass, asdict
from datetime import datetime, timedelta
from math import isfinite
from pathlib import Path
from typing import Any
import argparse
import json
import re

@dataclass(frozen=True)
class MetricDecision:
    metric: str
    status: str
    observed: float | None
    u95: float | None
    threshold: float
    direction: str
    reason: str

class GateInputError(ValueError):
    pass

PAIR_FIELDS = ("batch_id", "material_id", "geometry_id", "protocol_id", "fixture_id",
               "waveform_id", "temperature_c", "field_kv_cm")
PAIR_METRICS = ("wrec_j_cm3", "efficiency_pct", "breakdown_field_kv_cm",
                "electrode_continuity_pct", "leakage_current_a_cm2")

def finite_number(value: Any, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)) or not isfinite(float(value)):
        raise GateInputError(f"{name} must be finite numeric")
    return float(value)

def evaluate_trial(trial: dict[str, Any], limits: dict[str, dict[str, Any]]) -> dict[str, Any]:
    for field in ("trial_id", "batch_id", "material_id", "geometry_id", "protocol_id",
                  "fixture_id", "waveform_id", "electrode_material", "evidence_class"):
        if not isinstance(trial.get(field), str) or not trial[field].strip():
            raise GateInputError(f"missing/non-string identity field: {field}")
    if trial["evidence_class"] not in ("MEASURED", "PUBLISHED_MEASURED", "SIMULATED",
                                      "SYNTHETIC_KNOWN_TRUTH", "INFERRED"):
        raise GateInputError("unsupported evidence_class")
    if not isinstance(trial.get("measurements"), dict) or not limits:
        raise GateInputError("measurements and predeclared non-empty limits are required")
    decisions = []
    for metric, rule in limits.items():
        direction = rule.get("direction")
        if direction not in ("min", "max"):
            raise GateInputError(f"{metric}: direction must be min or max")
        threshold = finite_number(rule.get("threshold"), f"{metric}.threshold")
        unit = rule.get("unit")
        if not isinstance(unit, str) or not unit:
            raise GateInputError(f"{metric}: threshold unit required")
        record = trial["measurements"].get(metric)
        if not isinstance(record, dict):
            decisions.append(MetricDecision(metric,"UNRESOLVED",None,None,threshold,direction,"measurement missing"))
            continue
        try:
            value = finite_number(record.get("value"), f"{metric}.value")
            u95 = finite_number(record.get("u95"), f"{metric}.u95")
        except GateInputError as exc:
            decisions.append(MetricDecision(metric,"UNRESOLVED",None,None,threshold,direction,str(exc)))
            continue
        if u95 < 0 or record.get("unit") != unit:
            decisions.append(MetricDecision(metric,"UNRESOLVED",value,u95,threshold,direction,"negative uncertainty or unit mismatch"))
            continue
        if not isinstance(record.get("calibration_id"), str) or not record["calibration_id"].strip():
            decisions.append(MetricDecision(metric,"UNRESOLVED",value,u95,threshold,direction,"calibration_id missing"))
            continue
        if trial["evidence_class"] == "MEASURED":
            if record.get("calibration_status") != "VALID":
                decisions.append(MetricDecision(metric,"UNRESOLVED",value,u95,threshold,direction,"calibration is not VALID"))
                continue
            stamp, expiry, digest = record.get("timestamp_utc"), record.get("calibration_valid_until_utc"), record.get("raw_data_sha256")
            try:
                measured_at = datetime.fromisoformat(stamp.replace("Z","+00:00"))
                valid_until = datetime.fromisoformat(expiry.replace("Z","+00:00"))
            except (AttributeError, ValueError):
                decisions.append(MetricDecision(metric,"UNRESOLVED",value,u95,threshold,direction,"UTC timestamp or calibration expiry missing/invalid"))
                continue
            if measured_at.tzinfo is None or measured_at.utcoffset() != timedelta(0) or valid_until.tzinfo is None or valid_until.utcoffset() != timedelta(0) or measured_at > valid_until:
                decisions.append(MetricDecision(metric,"UNRESOLVED",value,u95,threshold,direction,"timestamp must be UTC and calibration must be in date"))
                continue
            if not isinstance(digest,str) or re.fullmatch(r"[0-9a-fA-F]{64}",digest) is None:
                decisions.append(MetricDecision(metric,"UNRESOLVED",value,u95,threshold,direction,"raw_data_sha256 missing or invalid"))
                continue
        lo, hi = value-u95, value+u95
        if direction == "min":
            if lo >= threshold: status, reason = "PASS", "lower uncertainty bound meets minimum"
            elif hi < threshold: status, reason = "FAIL", "upper uncertainty bound below minimum"
            else: status, reason = "INDETERMINATE", "uncertainty interval overlaps minimum"
        else:
            if hi <= threshold: status, reason = "PASS", "upper uncertainty bound meets maximum"
            elif lo > threshold: status, reason = "FAIL", "lower uncertainty bound above maximum"
            else: status, reason = "INDETERMINATE", "uncertainty interval overlaps maximum"
        decisions.append(MetricDecision(metric,status,value,u95,threshold,direction,reason))
    statuses = {d.status for d in decisions}
    if "FAIL" in statuses: gate = "FAIL"
    elif statuses.intersection({"UNRESOLVED","INDETERMINATE"}): gate = "INDETERMINATE"
    elif trial["evidence_class"] != "MEASURED": gate = "NON_PHYSICAL_EVIDENCE_ONLY"
    else: gate = "THRESHOLDS_MET_MEASURED_TRIAL"
    return {"trial_id":trial["trial_id"],"gate":gate,"evidence_class":trial["evidence_class"],
            "claim_ceiling":"single-trial threshold evaluation only; not batch, product, safety or standards qualification",
            "decisions":[asdict(d) for d in decisions]}

def traceable_measured_record(record: Any) -> bool:
    if not isinstance(record,dict) or record.get("calibration_status") != "VALID": return False
    if not isinstance(record.get("calibration_id"),str) or not record["calibration_id"].strip(): return False
    if not isinstance(record.get("unit"),str) or not record["unit"]: return False
    if isinstance(record.get("value"),bool) or not isinstance(record.get("value"),(int,float)) or not isfinite(float(record["value"])): return False
    if isinstance(record.get("u95"),bool) or not isinstance(record.get("u95"),(int,float)) or not isfinite(float(record["u95"])) or float(record["u95"]) < 0: return False
    stamp, expiry, digest = record.get("timestamp_utc"), record.get("calibration_valid_until_utc"), record.get("raw_data_sha256")
    try:
        measured_at = datetime.fromisoformat(stamp.replace("Z","+00:00"))
        valid_until = datetime.fromisoformat(expiry.replace("Z","+00:00"))
    except (AttributeError, ValueError): return False
    if measured_at.tzinfo is None or measured_at.utcoffset() != timedelta(0): return False
    if valid_until.tzinfo is None or valid_until.utcoffset() != timedelta(0) or measured_at > valid_until: return False
    return isinstance(digest,str) and re.fullmatch(r"[0-9a-fA-F]{64}",digest) is not None

def audit_pair(reference: dict[str, Any], candidate: dict[str, Any]) -> dict[str, Any]:
    mismatches = []
    for field in PAIR_FIELDS:
        if field not in reference or field not in candidate:
            mismatches.append(f"{field}: missing from one or both trials")
        elif reference[field] != candidate[field]:
            mismatches.append(f"{field}: pairing mismatch")
    if reference.get("electrode_material") == candidate.get("electrode_material"):
        mismatches.append("electrode_material: reference and candidate must differ")
    if reference.get("evidence_class") != "MEASURED" or candidate.get("evidence_class") != "MEASURED":
        mismatches.append("both trials must be MEASURED")
    for role, trial in (("reference",reference),("candidate",candidate)):
        measures = trial.get("measurements",{})
        for metric in PAIR_METRICS:
            if not traceable_measured_record(measures.get(metric)):
                mismatches.append(f"{role}.{metric}: missing or untraceable record")
    # Never subtract unlike units. No implicit conversion is attempted:
    # the measurement protocol must normalize units before this audit.
    for metric in PAIR_METRICS:
        a_record = reference.get("measurements", {}).get(metric, {})
        b_record = candidate.get("measurements", {}).get(metric, {})
        if isinstance(a_record, dict) and isinstance(b_record, dict):
            if a_record.get("unit") != b_record.get("unit"):
                mismatches.append(
                    f"{metric}: unit mismatch reference={a_record.get('unit')!r}, candidate={b_record.get('unit')!r}"
                )
    eligible = not mismatches
    deltas = {}
    if eligible:
        for metric in PAIR_METRICS:
            a_record = reference["measurements"][metric]
            b_record = candidate["measurements"][metric]
            a = float(a_record["value"])
            b = float(b_record["value"])
            ua = float(a_record["u95"])
            ub = float(b_record["u95"])
            delta = b - a
            # Worst-case sum of input expanded uncertainty bounds. This
            # does not assume independence or claim a formal CI for delta.
            bound = ua + ub
            deltas[metric] = {
                "value": delta,
                "unit": a_record["unit"],
                "conservative_difference_interval": [delta - bound, delta + bound],
                "uncertainty_method": "worst_case_sum_of_input_u95_bounds; no_independence_assumption",
            }
    return {"paired_comparison_eligible":eligible,"reference_trial_id":reference.get("trial_id"),
            "candidate_trial_id":candidate.get("trial_id"),"mismatches":mismatches,
            "candidate_minus_reference":deltas,
            "claim_ceiling":"paired trial contrast only; conservative uncertainty bounds are not product qualification; causality additionally requires randomized replication and process design"}

def main() -> int:
    parser=argparse.ArgumentParser(description="Audit CAP-Q co-firing evidence")
    parser.add_argument("fixture")
    args=parser.parse_args()
    payload=json.loads(Path(args.fixture).read_text(encoding="utf-8"))
    result={"reference_gate":evaluate_trial(payload["reference_pt"],payload["limits"]),
            "candidate_gate":evaluate_trial(payload["candidate_bme"],payload["limits"]),
            "paired_comparison":audit_pair(payload["reference_pt"],payload["candidate_bme"]),
            "fixture_notice":payload.get("fixture_notice")}
    print(json.dumps(result,indent=2,sort_keys=True))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
