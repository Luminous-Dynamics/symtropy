"""Fail-closed Mars district human-arrival evidence gate.

This is a deterministic evidence-contract reference, not flight software,
a robot controller, a human-rating authority, or proof of physical safety.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import re
from pathlib import Path
from typing import Any, Mapping

_SHA256 = re.compile(r"^[0-9a-f]{64}$")
_FIELDS = (
    "evidence_id", "requirement_id", "status", "evidence_class",
    "source_sha256", "result_sha256", "configuration_sha256", "scope_id",
    "claim_ceiling", "producer_org_id", "verifier_org_id",
    "independence_attestation_ref", "reviewed_at_mars_sol",
    "valid_from_mars_sol", "valid_until_mars_sol",
)

def _text(value: Any) -> bool:
    return isinstance(value, str) and bool(value.strip())

def _sol(value: Any) -> bool:
    return isinstance(value, int) and not isinstance(value, bool) and value >= 0

def _digest(value: Any) -> bool:
    return isinstance(value, str) and _SHA256.fullmatch(value) is not None

def _sha(value: Mapping[str, Any]) -> str:
    raw = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)
    return hashlib.sha256(raw.encode("utf-8")).hexdigest()

def evaluate_gate(contract: Mapping[str, Any], evidence_records: list[Any], *,
                  scope_id: str, as_of_mars_sol: int) -> dict[str, Any]:
    """Return PASS / FAIL / DEFER for exactly one declared candidate scope.

    PASS requires one current, accepted, independently reviewed record for
    every mandatory requirement. Valid negative evidence gives FAIL. Missing,
    malformed, stale, duplicate or mismatched evidence gives DEFER.
    """
    errors: list[str] = []
    if not isinstance(contract, Mapping):
        contract = {}
        errors.append("contract_not_object")
    gate_id = contract.get("gate_id")
    if not _text(gate_id):
        errors.append("missing_gate_id")
    if not _text(scope_id):
        errors.append("missing_scope_id")
    if not _sol(as_of_mars_sol):
        errors.append("invalid_as_of_mars_sol")

    raw_requirements = contract.get("requirements")
    if not isinstance(raw_requirements, list) or not raw_requirements:
        requirements: list[Mapping[str, Any]] = []
        errors.append("empty_or_missing_requirement_set")
    else:
        requirements = []
        seen: set[str] = set()
        for i, item in enumerate(raw_requirements):
            if not isinstance(item, Mapping):
                errors.append(f"requirement_{i}_not_object")
                continue
            rid = item.get("requirement_id")
            accepted = item.get("accepted_evidence_classes")
            minimum = item.get("minimum_observed_duration_mars_sols", 0)
            if not _text(rid):
                errors.append(f"requirement_{i}_invalid_id")
                continue
            if rid in seen:
                errors.append(f"duplicate_requirement_id:{rid}")
                continue
            seen.add(rid)
            if not isinstance(accepted, list) or not accepted or any(not _text(x) for x in accepted):
                errors.append(f"{rid}:invalid_accepted_classes")
                continue
            if not _text(item.get("claim_ceiling")) or not _sol(minimum):
                errors.append(f"{rid}:invalid_requirement_contract")
                continue
            requirements.append(item)

    if not isinstance(evidence_records, list):
        evidence_records = []
        errors.append("evidence_records_not_array")

    by_req: dict[str, list[Mapping[str, Any]]] = {}
    evidence_ids: dict[str, int] = {}
    unexpected: list[str] = []
    malformed: list[int] = []
    requirement_ids = {r["requirement_id"] for r in requirements}
    for index, row in enumerate(evidence_records):
        if not isinstance(row, Mapping):
            malformed.append(index)
            continue
        eid, rid = row.get("evidence_id"), row.get("requirement_id")
        if _text(eid):
            evidence_ids[eid] = evidence_ids.get(eid, 0) + 1
        if not _text(rid) or rid not in requirement_ids:
            unexpected.append(eid if _text(eid) else f"record_{index}_unknown_requirement")
            continue
        by_req.setdefault(rid, []).append(row)
    errors.extend(f"evidence_record_{i}_not_object" for i in malformed)

    results: list[dict[str, Any]] = []
    for req in sorted(requirements, key=lambda x: x["requirement_id"]):
        rid = req["requirement_id"]
        rows = by_req.get(rid, [])
        if len(rows) == 0:
            results.append({"requirement_id": rid, "status": "DEFER", "reasons": ["missing_evidence"]})
            continue
        if len(rows) != 1:
            results.append({"requirement_id": rid, "status": "DEFER", "reasons": ["duplicate_or_ambiguous_evidence"]})
            continue
        row = rows[0]
        reasons = [f"missing_{f}" for f in _FIELDS if f not in row]
        for key in ("evidence_id", "requirement_id", "evidence_class", "scope_id",
                    "claim_ceiling", "producer_org_id", "verifier_org_id",
                    "independence_attestation_ref"):
            if key in row and not _text(row[key]):
                reasons.append(f"invalid_{key}")
        for key in ("source_sha256", "result_sha256", "configuration_sha256"):
            if key in row and not _digest(row[key]):
                reasons.append(f"invalid_{key}")
        for key in ("reviewed_at_mars_sol", "valid_from_mars_sol", "valid_until_mars_sol"):
            if key in row and not _sol(row[key]):
                reasons.append(f"invalid_{key}")
        status = row.get("status")
        if status not in ("verified_pass", "verified_fail", "indeterminate"):
            reasons.append("invalid_status")
        if row.get("scope_id") != scope_id:
            reasons.append("scope_mismatch")
        if row.get("claim_ceiling") != req.get("claim_ceiling"):
            reasons.append("claim_ceiling_mismatch")
        if row.get("evidence_class") not in req.get("accepted_evidence_classes", []):
            reasons.append("evidence_class_not_accepted")
        if _text(row.get("producer_org_id")) and row.get("producer_org_id") == row.get("verifier_org_id"):
            reasons.append("producer_verifier_not_independent")
        reviewed, start, end = (row.get(k) for k in
                                 ("reviewed_at_mars_sol", "valid_from_mars_sol", "valid_until_mars_sol"))
        if all(_sol(x) for x in (reviewed, start, end)):
            if start > end or not start <= reviewed <= end:
                reasons.append("invalid_review_validity_interval")
            elif _sol(as_of_mars_sol) and reviewed > as_of_mars_sol:
                reasons.append("future_review")
            elif _sol(as_of_mars_sol) and not start <= as_of_mars_sol <= end:
                reasons.append("evidence_not_current")
        observed = row.get("observed_duration_mars_sols", 0)
        minimum = req.get("minimum_observed_duration_mars_sols", 0)
        if not _sol(observed) or observed < minimum:
            reasons.append("insufficient_or_invalid_observed_duration")
        if _text(row.get("evidence_id")) and evidence_ids.get(row["evidence_id"], 0) != 1:
            reasons.append("duplicate_evidence_id")
        reasons = sorted(set(reasons))
        if reasons:
            state = "DEFER"
        elif status == "verified_fail":
            state = "FAIL"
        elif status == "verified_pass":
            state = "PASS"
        else:
            state = "DEFER"
            reasons = ["evidence_indeterminate"]
        results.append({
            "requirement_id": rid,
            "evidence_id": row.get("evidence_id") if _text(row.get("evidence_id")) else None,
            "status": state,
            "reasons": reasons,
        })

    if any(x["status"] == "FAIL" for x in results):
        overall = "FAIL"
    elif errors or unexpected or any(x["status"] == "DEFER" for x in results) or not results:
        overall = "DEFER"
    else:
        overall = "PASS"
    receipt = {
        "schema_version": "0.1.0",
        "gate_id": gate_id if _text(gate_id) else "INVALID_GATE_ID",
        "scope_id": scope_id if _text(scope_id) else "INVALID_SCOPE_ID",
        "as_of_mars_sol": as_of_mars_sol if _sol(as_of_mars_sol) else None,
        "status": overall,
        "passed_requirement_ids": sorted(x["requirement_id"] for x in results if x["status"] == "PASS"),
        "failed_requirement_ids": sorted(x["requirement_id"] for x in results if x["status"] == "FAIL"),
        "deferred_requirement_ids": sorted(x["requirement_id"] for x in results if x["status"] == "DEFER"),
        "results": results,
        "contract_errors": sorted(set(errors)),
        "unexpected_evidence_ids": sorted(unexpected),
        "claim_ceiling": "evidence_aggregation_only_not_human_rating_or_actuation_authority",
    }
    receipt["receipt_sha256"] = _sha(receipt)
    return receipt

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--contract", required=True, type=Path)
    parser.add_argument("--evidence", required=True, type=Path)
    parser.add_argument("--scope-id", required=True)
    parser.add_argument("--as-of-mars-sol", required=True, type=int)
    args = parser.parse_args()
    contract = json.loads(args.contract.read_text(encoding="utf-8"))
    records = json.loads(args.evidence.read_text(encoding="utf-8"))
    if not isinstance(records, list):
        parser.error("evidence must be a JSON array")
    receipt = evaluate_gate(contract, records, scope_id=args.scope_id, as_of_mars_sol=args.as_of_mars_sol)
    print(json.dumps(receipt, sort_keys=True, indent=2))
    return 0 if receipt["status"] == "PASS" else 1

if __name__ == "__main__":
    raise SystemExit(main())
