#!/usr/bin/env python3
"""Independent oracle for AERO's non-compensatory assurance composition v0.1.

This validates bounded, upstream-verified component propositions. It is not
an engineering approval, certification, physical-truth, or work-authority tool.
"""
from __future__ import annotations

import copy
import hashlib
import json
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[2]
AVIATION = ROOT / "docs" / "research" / "aviation"
SCHEMA = AVIATION / "schemas" / "aero_assurance_composition_v0_1.schema.json"
FIXTURE = AVIATION / "examples" / "aero_assurance_composition_v0_1.json"
CANON = "rust-serde-json-struct-order-v1"

RULES = [
    ("CLAIM_OBLIGATION_PROFILE", "CLAIM_OBLIGATION_UNIVERSE_DERIVED", []),
    ("CLAIM_RELATION_MANIFEST", "MANDATORY_OBLIGATIONS_MAPPED_TO_SOURCE_RELATIONS", ["CLAIM_OBLIGATION_PROFILE"]),
    ("QUERY_SEMANTIC_COVERAGE", "REQUIRED_RELATIONS_COVERED_BY_QUERY_IR", ["CLAIM_RELATION_MANIFEST"]),
    ("SOURCE_UNIVERSE_EXECUTION_CLOSURE", "DECLARED_QUERY_EXECUTION_CLOSED", ["QUERY_SEMANTIC_COVERAGE"]),
    ("EVIDENCE_BINDING", "EVIDENCE_BOUND_TO_CLAIM_OWNER_AND_CONFIGURATION",
     ["CLAIM_OBLIGATION_PROFILE", "SOURCE_UNIVERSE_EXECUTION_CLOSURE"]),
    ("MODEL_CREDIBILITY", "MODEL_APPLICABILITY_AND_UNCERTAINTY_VERIFIED",
     ["CLAIM_OBLIGATION_PROFILE", "EVIDENCE_BINDING"]),
    ("OBSERVER_TEMPORAL_COVERAGE", "OBSERVER_COVERAGE_AND_HISTORICAL_KNOWLEDGE_VERIFIED",
     ["SOURCE_UNIVERSE_EXECUTION_CLOSURE"]),
    ("ASSURANCE_DELTA_IMPACT", "IMPACT_CLASSIFIED_OVER_DECLARED_DEPENDENCY_GRAPH",
     ["CLAIM_RELATION_MANIFEST", "QUERY_SEMANTIC_COVERAGE", "SOURCE_UNIVERSE_EXECUTION_CLOSURE"]),
]
ORDER = {kind: index for index, (kind, _, _) in enumerate(RULES)}
RULE_BY_KIND = {kind: (proposition, predecessors) for kind, proposition, predecessors in RULES}


def sha_bytes(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def sha_json(value: Any) -> str:
    return sha_bytes(json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


def valid_id(value: str) -> bool:
    return bool(value) and value == value.strip() and all(33 <= ord(ch) <= 126 for ch in value)


def valid_sha(value: str) -> bool:
    return len(value) == 64 and all(ch in "0123456789abcdef" for ch in value)


def profile_sha256() -> str:
    rules = [{
        "component_kind": kind,
        "proposition_ref": proposition,
        "mandatory": True,
        "hard_gate": True,
        "predecessors": predecessors,
    } for kind, proposition, predecessors in RULES]
    return sha_json({
        "schema": "AeroAssuranceCompositionProfileCommitmentV0_1",
        "canonicalization_profile": CANON,
        "profile_id": "aero-cross-system-engineering-assurance-v0.1",
        "rules": rules,
    })


def receipt_sha256(receipt: dict[str, Any]) -> str:
    predecessors = sorted(receipt["predecessor_commitments"], key=lambda x: ORDER[x["component_kind"]])
    envelope = {
        "schema": "AeroAssuranceComponentReceiptCommitmentV0_1",
        "canonicalization_profile": CANON,
        "component_kind": receipt["component_kind"],
        "proposition_ref": receipt["proposition_ref"],
        "status": receipt["status"],
        "receipt_verification_status": receipt["receipt_verification_status"],
        "claim_id": receipt["claim_id"],
        "subject_ref": receipt["subject_ref"],
        "configuration_ref": receipt["configuration_ref"],
        "decision_context_sha256": receipt["decision_context_sha256"],
        "trust_policy_sha256": receipt["trust_policy_sha256"],
        "as_known_at_unix_ms": receipt["as_known_at_unix_ms"],
        "authority_namespace": receipt["authority_namespace"],
        "authority_role_ref": receipt["authority_role_ref"],
        "source_namespace": receipt["source_namespace"],
        "receiver_first_seen_at_unix_ms": receipt["receiver_first_seen_at_unix_ms"],
        "authority_effective_from_unix_ms": receipt["authority_effective_from_unix_ms"],
        "authority_effective_until_unix_ms": receipt["authority_effective_until_unix_ms"],
        "component_result_sha256": receipt["component_result_sha256"],
        "predecessor_commitments": predecessors,
        "global_dependency_universe_proven": receipt["global_dependency_universe_proven"],
        "physical_truth_established": receipt["physical_truth_established"],
        "engineering_acceptance_granted": receipt["engineering_acceptance_granted"],
        "physical_work_authorized": receipt["physical_work_authorized"],
    }
    return sha_json(envelope)


def state_sha256(source: dict[str, Any]) -> str:
    scope = source["scope"]
    receipt_map = {r["component_kind"]: r for r in source["receipts"]}
    ordered_receipts = []
    for kind, proposition, _ in RULES:
        receipt = receipt_map.get(kind)
        if receipt is None:
            continue
        ordered_receipts.append({
            "component_kind": kind,
            "proposition_ref": proposition,
            "status": receipt["status"],
            "component_result_sha256": receipt["component_result_sha256"],
            "receipt_sha256": receipt["receipt_sha256"],
        })
    return sha_json({
        "schema": "AeroAssuranceStateCommitmentV0_1",
        "canonicalization_profile": CANON,
        "profile_sha256": profile_sha256(),
        "claim_id": scope["claim_id"],
        "subject_ref": scope["subject_ref"],
        "configuration_ref": scope["configuration_ref"],
        "decision_context_sha256": scope["decision_context_sha256"],
        "trust_policy_sha256": scope["trust_policy_sha256"],
        "as_known_at_unix_ms": scope["as_known_at_unix_ms"],
        "receipts": ordered_receipts,
    })


def evaluate(source: dict[str, Any]) -> tuple[str, set[str], str, list[dict[str, Any]]]:
    reasons: set[str] = set()
    rejected = unverified = incomplete = False
    scope = source["scope"]
    receipts = source["receipts"]
    receipt_map: dict[str, dict[str, Any]] = {}

    if source["schema"] != "AeroAssuranceCompositionV0_1":
        rejected = True
        reasons.add("AERO_COMPOSITION_SCHEMA_MISMATCH")
    if (any(not valid_id(scope[field]) for field in ("claim_id", "subject_ref", "configuration_ref"))
            or not valid_sha(scope["decision_context_sha256"])
            or not valid_sha(scope["trust_policy_sha256"])):
        rejected = True
        reasons.add("AERO_COMPOSITION_SCOPE_OR_PROFILE_INVALID")

    for receipt in receipts:
        kind = receipt["component_kind"]
        if kind in receipt_map:
            rejected = True
            reasons.add("AERO_COMPOSITION_DUPLICATE_COMPONENT_RECEIPT")
        receipt_map[kind] = receipt
    expected_kinds = set(ORDER)
    if not set(receipt_map).issubset(expected_kinds):
        rejected = True
        reasons.add("AERO_COMPOSITION_COMPONENT_SET_MISMATCH")

    result_digests: dict[str, str] = {}
    for kind, proposition, predecessor_kinds in RULES:
        receipt = receipt_map.get(kind)
        if receipt is None:
            incomplete = True
            reasons.add("AERO_COMPOSITION_MANDATORY_COMPONENT_MISSING")
            continue

        if receipt_sha256(receipt) != receipt["receipt_sha256"]:
            rejected = True
            reasons.add("AERO_COMPOSITION_COMPONENT_RECEIPT_COMMITMENT_MISMATCH")
        if (receipt["proposition_ref"] != proposition
                or receipt["claim_id"] != scope["claim_id"]
                or receipt["subject_ref"] != scope["subject_ref"]
                or receipt["configuration_ref"] != scope["configuration_ref"]
                or receipt["decision_context_sha256"] != scope["decision_context_sha256"]
                or receipt["trust_policy_sha256"] != scope["trust_policy_sha256"]
                or receipt["as_known_at_unix_ms"] != scope["as_known_at_unix_ms"]
                or any(not valid_id(receipt[field]) for field in ("authority_namespace", "authority_role_ref", "source_namespace"))
                or not valid_sha(receipt["component_result_sha256"])):
            rejected = True
            reasons.add("AERO_COMPOSITION_COMPONENT_SCOPE_OR_PROVENANCE_MISMATCH")
        if any(receipt[field] for field in (
            "global_dependency_universe_proven", "physical_truth_established",
            "engineering_acceptance_granted", "physical_work_authorized",
        )):
            rejected = True
            reasons.add("AERO_COMPOSITION_COMPONENT_EXCEEDS_AUTHORITY_CEILING")

        if receipt["receipt_verification_status"] == "FAILED" or receipt["status"] == "FAILED":
            rejected = True
            reasons.add("AERO_COMPOSITION_COMPONENT_FAILED")
        elif receipt["receipt_verification_status"] == "UNVERIFIED" or receipt["status"] == "UNVERIFIED":
            unverified = True
            reasons.add("AERO_COMPOSITION_COMPONENT_UNVERIFIED")
        elif receipt["status"] == "INCOMPLETE":
            incomplete = True
            reasons.add("AERO_COMPOSITION_COMPONENT_INCOMPLETE")

        cutoff = scope["as_known_at_unix_ms"]
        if (receipt["receiver_first_seen_at_unix_ms"] > cutoff
                or not (receipt["authority_effective_from_unix_ms"] <= cutoff
                        < receipt["authority_effective_until_unix_ms"])):
            unverified = True
            reasons.add("AERO_COMPOSITION_RECEIPT_NOT_VALID_AT_CUTOFF")

        predecessors = sorted(receipt["predecessor_commitments"], key=lambda x: ORDER[x["component_kind"]])
        provided_kinds = [x["component_kind"] for x in predecessors]
        if (len(set(provided_kinds)) != len(provided_kinds)
                or provided_kinds != sorted(predecessor_kinds, key=lambda x: ORDER[x])):
            rejected = True
            reasons.add("AERO_COMPOSITION_PREDECESSOR_SET_MISMATCH")
        for predecessor in predecessors:
            if not valid_sha(predecessor["component_result_sha256"]):
                rejected = True
                reasons.add("AERO_COMPOSITION_PREDECESSOR_COMMITMENT_INVALID")
        result_digests[kind] = receipt["component_result_sha256"]

    for kind, _, predecessor_kinds in RULES:
        receipt = receipt_map.get(kind)
        if receipt is None:
            continue
        for predecessor_kind in predecessor_kinds:
            expected = result_digests.get(predecessor_kind)
            provided = next((x["component_result_sha256"] for x in receipt["predecessor_commitments"]
                             if x["component_kind"] == predecessor_kind), None)
            if expected is None or provided != expected:
                rejected = True
                reasons.add("AERO_COMPOSITION_PREDECESSOR_DIGEST_MISMATCH")

    state = state_sha256(source)
    recommendation_results = []
    for item in sorted(source["acquisition_recommendations"], key=lambda x: x["recommendation_ref"]):
        rec_reasons: set[str] = set()
        if (not valid_id(item["recommendation_ref"])
                or not valid_sha(item["decision_context_sha256"])
                or not valid_sha(item["assurance_state_before_sha256"])
                or not valid_sha(item["assurance_state_after_sha256"])
                or item["decision_context_sha256"] != scope["decision_context_sha256"]
                or item["physical_work_authorized"]
                or item["kind"] == "PHYSICAL_WORK"):
            rec_reasons.add("AERO_RECOMMENDATION_SCOPE_OR_AUTHORITY_INVALID")
            rec_disposition = "REJECTED"
        elif item["permission"] == "NOT_PERMITTED":
            rec_reasons.add("AERO_RECOMMENDATION_NOT_PERMITTED")
            rec_disposition = "NOT_PERMITTED"
        elif item["permission"] == "UNKNOWN":
            rec_reasons.add("AERO_RECOMMENDATION_PERMISSION_UNVERIFIED")
            rec_disposition = "UNVERIFIED"
        elif item["assurance_state_before_sha256"] != state or item["assurance_state_after_sha256"] != state:
            rec_reasons.add("AERO_RECOMMENDATION_DOES_NOT_PRESERVE_ASSURANCE_STATE")
            rec_disposition = "REJECTED"
        else:
            rec_disposition = "RECOMMENDATION_ONLY_STATE_PRESERVED"
        recommendation_results.append({
            "recommendation_ref": item["recommendation_ref"],
            "disposition": rec_disposition,
            "assurance_state_before_sha256": item["assurance_state_before_sha256"],
            "assurance_state_after_sha256": item["assurance_state_after_sha256"],
            "assurance_state_mutated": False,
            "physical_work_authorized": False,
            "reason_codes": sorted(rec_reasons),
        })

    if rejected:
        disposition = "REJECTED"
    elif unverified:
        disposition = "UNVERIFIED"
    elif incomplete:
        disposition = "INCOMPLETE"
    else:
        disposition = "READY_FOR_AUTHORITY_REVIEW"
    return disposition, reasons, state, recommendation_results


def main() -> int:
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    errors = list(Draft202012Validator(schema, format_checker=FormatChecker()).iter_errors(fixture))
    if errors:
        for error in errors:
            print(f"SCHEMA FAIL /{'/'.join(map(str, error.absolute_path))}: {error.message}")
        return 1

    baseline, reasons, state_sha, _ = evaluate(fixture)
    if baseline != "READY_FOR_AUTHORITY_REVIEW" or reasons:
        raise SystemExit(f"FAIL: baseline composition {baseline}: {sorted(reasons)}")
    if profile_sha256() != "8301b072aee581581267e019a2f6e1d431fa00eca82bbaf1270e41d5dc059543":
        raise SystemExit("FAIL: frozen composition profile digest changed")

    mutations: list[tuple[str, dict[str, Any], str]] = []
    case = copy.deepcopy(fixture)
    case["receipts"] = [r for r in case["receipts"] if r["component_kind"] != "MODEL_CREDIBILITY"]
    mutations.append(("missing model credibility", case, "INCOMPLETE"))

    case = copy.deepcopy(fixture)
    case["receipts"] = [
        r for r in case["receipts"]
        if r["component_kind"] not in ("MODEL_CREDIBILITY", "ASSURANCE_DELTA_IMPACT")
    ]
    mutations.append(("multiple missing mandatory components", case, "INCOMPLETE"))

    case = copy.deepcopy(fixture)
    case["receipts"] = [
        r for r in case["receipts"] if r["component_kind"] != "MODEL_CREDIBILITY"
    ]
    target = next(r for r in case["receipts"] if r["component_kind"] == "CLAIM_OBLIGATION_PROFILE")
    target["status"] = "FAILED"
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("missing component with failed component", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["receipts"] = [
        r for r in case["receipts"] if r["component_kind"] != "MODEL_CREDIBILITY"
    ]
    target = next(r for r in case["receipts"] if r["component_kind"] == "OBSERVER_TEMPORAL_COVERAGE")
    target["receiver_first_seen_at_unix_ms"] = 501
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("missing component with late receipt", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    target = next(r for r in case["receipts"] if r["component_kind"] == "MODEL_CREDIBILITY")
    target["status"] = "FAILED"
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("failed model hard gate", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    target = next(r for r in case["receipts"] if r["component_kind"] == "OBSERVER_TEMPORAL_COVERAGE")
    target["receiver_first_seen_at_unix_ms"] = 501
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("late observer receipt", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    target = next(r for r in case["receipts"] if r["component_kind"] == "QUERY_SEMANTIC_COVERAGE")
    target["predecessor_commitments"][0]["component_result_sha256"] = "0" * 64
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("predecessor digest mismatch", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    target = next(r for r in case["receipts"] if r["component_kind"] == "EVIDENCE_BINDING")
    target["configuration_ref"] = "configuration:other"
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("configuration scope mismatch", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    target = next(r for r in case["receipts"] if r["component_kind"] == "MODEL_CREDIBILITY")
    target["authority_effective_until_unix_ms"] = 500
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("expired component authority", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    target = next(r for r in case["receipts"] if r["component_kind"] == "SOURCE_UNIVERSE_EXECUTION_CLOSURE")
    target["global_dependency_universe_proven"] = True
    target["receipt_sha256"] = receipt_sha256(target)
    mutations.append(("component overclaims global universe", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["receipts"].append(copy.deepcopy(case["receipts"][0]))
    mutations.append(("duplicate component receipt", case, "REJECTED"))

    for name, mutant, expected in mutations:
        actual, errors, _, _ = evaluate(mutant)
        if actual != expected or not errors:
            raise SystemExit(f"FAIL: {name} expected {expected}, got {actual}: {sorted(errors)}")

    permuted = copy.deepcopy(fixture)
    permuted["receipts"].reverse()
    if evaluate(permuted)[0] != "READY_FOR_AUTHORITY_REVIEW" or evaluate(permuted)[2] != state_sha:
        raise SystemExit("FAIL: receipt ordering changed composition or assurance-state digest")

    permitted_action = copy.deepcopy(fixture)
    permitted_action["acquisition_recommendations"] = [{
        "recommendation_ref": "action:acquire-material-test",
        "kind": "EVIDENCE_ACQUISITION",
        "permission": "PERMITTED",
        "decision_context_sha256": permitted_action["scope"]["decision_context_sha256"],
        "assurance_state_before_sha256": state_sha,
        "assurance_state_after_sha256": state_sha,
        "physical_work_authorized": False,
    }]
    action_result = evaluate(permitted_action)
    if (action_result[0] != "READY_FOR_AUTHORITY_REVIEW"
            or action_result[2] != state_sha
            or action_result[3][0]["disposition"] != "RECOMMENDATION_ONLY_STATE_PRESERVED"):
        raise SystemExit("FAIL: permitted EVSI action mutated the composition state")

    mutation_action = copy.deepcopy(permitted_action)
    mutation_action["acquisition_recommendations"][0]["assurance_state_after_sha256"] = "0" * 64
    action_result = evaluate(mutation_action)
    if action_result[3][0]["disposition"] != "REJECTED" or action_result[2] != state_sha:
        raise SystemExit("FAIL: state-mutating action recommendation was not isolated/rejected")

    denied_action = copy.deepcopy(permitted_action)
    denied_action["acquisition_recommendations"][0]["permission"] = "NOT_PERMITTED"
    action_result = evaluate(denied_action)
    if action_result[3][0]["disposition"] != "NOT_PERMITTED" or action_result[2] != state_sha:
        raise SystemExit("FAIL: denied evidence action was not preserved as not permitted")

    unknown_action = copy.deepcopy(permitted_action)
    unknown_action["acquisition_recommendations"][0]["permission"] = "UNKNOWN"
    action_result = evaluate(unknown_action)
    if action_result[3][0]["disposition"] != "UNVERIFIED" or action_result[2] != state_sha:
        raise SystemExit("FAIL: unknown evidence action permission was promoted")

    physical_action = copy.deepcopy(permitted_action)
    physical_action["acquisition_recommendations"][0]["kind"] = "PHYSICAL_WORK"
    physical_action["acquisition_recommendations"][0]["physical_work_authorized"] = True
    action_result = evaluate(physical_action)
    if action_result[3][0]["disposition"] != "REJECTED":
        raise SystemExit("FAIL: physical-work recommendation was not rejected")

    print("PASS: closed composition profile and eight predecessor-linked component receipts")
    print(f"PASS: {len(mutations)} scope, chronology, authority and hard-gate mutations")
    print("PASS: order-invariant assurance-state digest")
    print("PASS: permitted EVSI recommendations preserve the exact state digest")
    print("LIMIT: ready for authority review is not engineering acceptance, certification or work authorization")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
