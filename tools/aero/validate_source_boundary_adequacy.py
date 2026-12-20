#!/usr/bin/env python3
"""Independent oracle for AERO claim-scoped source-boundary adequacy v0.1.

This verifier checks a bounded expected-boundary / census envelope. It does not
authenticate signatures, prove the architecture model complete, parse SQL,
qualify a real discovery principal, or establish source/physical truth.
"""
from __future__ import annotations

import copy
import hashlib
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[2]
AVIATION = ROOT / "docs" / "research" / "aviation"
SCHEMA = AVIATION / "schemas" / "aero_source_boundary_adequacy_v0_1.schema.json"
FIXTURE = AVIATION / "examples" / "aero_source_boundary_adequacy_v0_1.json"


def sha_lines(domain: str, rows: list[str]) -> str:
    payload = domain + "\n" + "\n".join(sorted(rows)) + "\n"
    return hashlib.sha256(payload.encode("utf-8")).hexdigest()


def boundary_commitment(boundary: dict[str, Any]) -> str:
    rows = [
        "profile:" + boundary["boundary_profile_ref"],
        "authority:" + boundary["authority_ref"],
        "architecture:" + boundary["architecture_snapshot_sha256"],
        "claim_profile:" + boundary["claim_obligation_profile_sha256"],
    ]
    rows.extend(
        f"source:{x['source_family_ref']}:{int(x['required'])}"
        for x in boundary["expected_source_families"]
    )
    rows.extend(
        "interface:"
        + ":".join(
            [
                x["interface_ref"],
                x["from_source_family_ref"],
                x["to_source_family_ref"],
                str(int(x["required"])),
            ]
        )
        for x in boundary["expected_interfaces"]
    )
    rows.extend("object_class:" + x for x in boundary["required_catalogue_object_classes"])
    return sha_lines("AERO-SOURCE-BOUNDARY-CUT-V0.1", rows)


def derivation_commitment(derivation: dict[str, Any]) -> str:
    rows = [
        "basis:" + derivation["basis_ref"],
        "deriver:" + derivation["deriver_ref"],
    ]
    rows.extend("source:" + x for x in derivation["source_family_refs"])
    rows.extend("interface:" + x for x in derivation["interface_refs"])
    rows.extend("failure_domain:" + x for x in derivation["failure_domain_refs"])
    return sha_lines("AERO-BOUNDARY-DERIVATION-V0.1", rows)


def census_commitment(census: dict[str, Any]) -> str:
    rows = [
        "census:" + census["census_ref"],
        "owner:" + census["source_owner_ref"],
        "snapshot:" + census["catalogue_snapshot_ref"],
        "principal:" + census["principal_ref"],
        "tool:" + census["discovery_tool_ref"],
        "visibility:" + census["visibility_state"],
        "privilege:" + census["privilege_evidence_status"],
        "unknown_dependencies:" + str(census["unknown_dependency_count"]),
        "first_seen:" + str(census["first_seen_unix_ms"]),
        "authority_from:" + str(census["authority_effective_from_unix_ms"]),
        "authority_until:" + str(census["authority_effective_until_unix_ms"]),
    ]
    rows.extend("source:" + x for x in census["source_family_refs"])
    rows.extend("interface:" + x for x in census["interface_refs"])
    rows.extend("object_class:" + x for x in census["enumerated_object_classes"])
    rows.extend("failure_domain:" + x for x in census["failure_domain_refs"])
    return sha_lines("AERO-SOURCE-CENSUS-V0.1", rows)


def recompute_commitments(case: dict[str, Any]) -> None:
    boundary = case["authority_boundary"]
    digest = boundary_commitment(boundary)
    boundary["expected_boundary_sha256"] = digest
    boundary["receipt_boundary_sha256"] = digest
    for derivation in case["boundary_derivations"].values():
        derivation["manifest_sha256"] = derivation_commitment(derivation)
    case["owner_census"]["manifest_sha256"] = census_commitment(case["owner_census"])
    if case["observer_census"] is not None:
        case["observer_census"]["manifest_sha256"] = census_commitment(case["observer_census"])


def evaluate(case: dict[str, Any]) -> tuple[str, list[str]]:
    reasons: set[str] = set()
    scope = case["scope"]
    boundary = case["authority_boundary"]
    owner = case["owner_census"]
    observer = case["observer_census"]
    policy = case["independence_policy"]
    rejected = False
    boundary_gap = False
    census_incomplete = False
    unverified = False

    if scope["window_start_unix_ms"] >= scope["window_end_unix_ms"]:
        rejected = True
        reasons.add("CLAIM_BOUNDARY_TIME_WINDOW_INVALID")
    if not (scope["window_start_unix_ms"] <= scope["as_known_at_unix_ms"]):
        rejected = True
        reasons.add("AS_KNOWN_CUTOFF_PRECEDES_CLAIM_WINDOW")

    if boundary["authority_status"] == "DENIED":
        rejected = True
        reasons.add("BOUNDARY_AUTHORITY_DENIED")
    elif boundary["authority_status"] == "UNVERIFIED":
        unverified = True
        reasons.add("BOUNDARY_AUTHORITY_UNVERIFIED")

    expected_digest = boundary_commitment(boundary)
    if boundary["expected_boundary_sha256"] != expected_digest:
        rejected = True
        reasons.add("EXPECTED_BOUNDARY_COMMITMENT_MISMATCH")
    if boundary["receipt_boundary_sha256"] != expected_digest:
        rejected = True
        reasons.add("AUTHORITY_RECEIPT_DOES_NOT_BIND_EXPECTED_BOUNDARY")

    expected_sources = {
        x["source_family_ref"] for x in boundary["expected_source_families"] if x["required"]
    }
    expected_interfaces = {
        x["interface_ref"] for x in boundary["expected_interfaces"] if x["required"]
    }
    required_classes = set(boundary["required_catalogue_object_classes"])

    derivations = case["boundary_derivations"]
    arch = derivations["architecture"]
    claim = derivations["claim_obligations"]
    for name, derivation in (("ARCHITECTURE", arch), ("CLAIM_OBLIGATIONS", claim)):
        if derivation["manifest_sha256"] != derivation_commitment(derivation):
            rejected = True
            reasons.add(name + "_DERIVATION_COMMITMENT_MISMATCH")

    if (
        set(arch["source_family_refs"]) != expected_sources
        or set(claim["source_family_refs"]) != expected_sources
        or set(arch["interface_refs"]) != expected_interfaces
        or set(claim["interface_refs"]) != expected_interfaces
    ):
        unverified = True
        reasons.add("INDEPENDENT_BOUNDARY_DERIVATIONS_DISAGREE_WITH_AUTHORITY_CUT")

    if (
        arch["basis_ref"] == claim["basis_ref"]
        or arch["deriver_ref"] == claim["deriver_ref"]
        or set(arch["failure_domain_refs"]) & set(claim["failure_domain_refs"])
    ):
        unverified = True
        reasons.add("BOUNDARY_DERIVATION_COMMON_CAUSE_OR_NOT_DISTINCT")

    for name, census in (("OWNER", owner), ("OBSERVER", observer)):
        if census is None:
            if name == "OBSERVER" and policy["require_observer"]:
                unverified = True
                reasons.add("INDEPENDENT_OBSERVER_CENSUS_MISSING")
            continue
        if census["manifest_sha256"] != census_commitment(census):
            rejected = True
            reasons.add(name + "_CENSUS_COMMITMENT_MISMATCH")
        if census["privilege_evidence_status"] == "DENIED":
            rejected = True
            reasons.add(name + "_DISCOVERY_PRIVILEGE_DENIED")
        elif census["privilege_evidence_status"] == "UNVERIFIED":
            unverified = True
            reasons.add(name + "_DISCOVERY_PRIVILEGE_UNVERIFIED")
        if census["visibility_state"] == "UNKNOWN":
            unverified = True
            reasons.add(name + "_CATALOGUE_VISIBILITY_UNKNOWN")
        elif census["visibility_state"] == "PARTIAL":
            census_incomplete = True
            reasons.add(name + "_CATALOGUE_VISIBILITY_PARTIAL")
        if not required_classes.issubset(set(census["enumerated_object_classes"])):
            census_incomplete = True
            reasons.add(name + "_REQUIRED_CATALOGUE_OBJECT_CLASS_NOT_ENUMERATED")
        if census["unknown_dependency_count"] > 0:
            census_incomplete = True
            reasons.add(name + "_TRANSITIVE_DEPENDENCY_UNKNOWN")
        if census["first_seen_unix_ms"] > scope["as_known_at_unix_ms"]:
            unverified = True
            reasons.add(name + "_CENSUS_FIRST_SEEN_AFTER_AS_KNOWN_CUTOFF")
        if census["authority_effective_from_unix_ms"] > scope["as_known_at_unix_ms"]:
            unverified = True
            reasons.add(name + "_DISCOVERY_AUTHORITY_NOT_YET_EFFECTIVE")
        if (
            census["authority_effective_until_unix_ms"] is not None
            and census["authority_effective_until_unix_ms"] <= scope["as_known_at_unix_ms"]
        ):
            unverified = True
            reasons.add(name + "_DISCOVERY_AUTHORITY_EXPIRED_AT_CUTOFF")

    if observer is not None:
        if (
            owner["source_owner_ref"] != observer["source_owner_ref"]
            or owner["catalogue_snapshot_ref"] != observer["catalogue_snapshot_ref"]
        ):
            unverified = True
            reasons.add("OWNER_OBSERVER_SOURCE_CUT_MISMATCH")
        if (
            set(owner["source_family_refs"]) != set(observer["source_family_refs"])
            or set(owner["interface_refs"]) != set(observer["interface_refs"])
            or set(owner["enumerated_object_classes"]) != set(observer["enumerated_object_classes"])
        ):
            unverified = True
            reasons.add("OWNER_OBSERVER_CENSUS_DISAGREEMENT")
        if policy["require_distinct_discovery_tool"] and owner["discovery_tool_ref"] == observer["discovery_tool_ref"]:
            unverified = True
            reasons.add("OWNER_OBSERVER_DISCOVERY_TOOL_NOT_DISTINCT")
        if policy["require_distinct_principal"] and owner["principal_ref"] == observer["principal_ref"]:
            unverified = True
            reasons.add("OWNER_OBSERVER_DISCOVERY_PRINCIPAL_NOT_DISTINCT")
        shared_domains = set(owner["failure_domain_refs"]) & set(observer["failure_domain_refs"])
        critical_shared = shared_domains & set(policy["critical_failure_domains"])
        if critical_shared:
            unverified = True
            reasons.add("OWNER_OBSERVER_SHARE_CRITICAL_FAILURE_DOMAIN")

    for exclusion in case["approved_exclusions"]:
        if exclusion["verification_status"] == "DENIED":
            rejected = True
            reasons.add("EXCLUSION_AUTHORITY_DENIED")
        elif exclusion["verification_status"] == "UNVERIFIED":
            unverified = True
            reasons.add("EXCLUSION_AUTHORITY_UNVERIFIED")
        if exclusion["effective_from_unix_ms"] > scope["as_known_at_unix_ms"]:
            rejected = True
            reasons.add("EXCLUSION_NOT_YET_EFFECTIVE_AT_SELECTED_CUTOFF")
        if (
            exclusion["effective_until_unix_ms"] is not None
            and exclusion["effective_until_unix_ms"] <= scope["as_known_at_unix_ms"]
        ):
            rejected = True
            reasons.add("EXCLUSION_NOT_EFFECTIVE_AT_SELECTED_CUTOFF")
        if exclusion["target_ref"] in expected_sources:
            rejected = True
            reasons.add("REQUIRED_SOURCE_FAMILY_CANNOT_BE_EXCLUDED")

    if owner["visibility_state"] == "COMPLETE" and observer is not None and observer["visibility_state"] == "COMPLETE":
        for source_ref in expected_sources:
            owner_missing = source_ref not in owner["source_family_refs"]
            observer_missing = source_ref not in observer["source_family_refs"]
            if owner_missing and observer_missing:
                boundary_gap = True
                reasons.add("REQUIRED_SOURCE_FAMILY_MISSING_FROM_BOTH_CENSUSES:" + source_ref)
        for interface_ref in expected_interfaces:
            owner_missing = interface_ref not in owner["interface_refs"]
            observer_missing = interface_ref not in observer["interface_refs"]
            if owner_missing and observer_missing:
                boundary_gap = True
                reasons.add("REQUIRED_INTERFACE_MISSING_FROM_BOTH_CENSUSES:" + interface_ref)

    if rejected:
        return "REJECTED", sorted(reasons)
    if boundary_gap:
        return "BOUNDARY_GAP", sorted(reasons)
    if census_incomplete:
        return "CATALOGUE_CENSUS_INCOMPLETE", sorted(reasons)
    if unverified:
        return "UNVERIFIED", sorted(reasons)
    return "CLOSED_FOR_AUTHORIZED_CLAIM_BOUNDARY", sorted(reasons)


def main() -> int:
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    errors = sorted(
        Draft202012Validator(schema, format_checker=FormatChecker()).iter_errors(fixture),
        key=lambda error: list(error.absolute_path),
    )
    if errors:
        for error in errors:
            print(f"SCHEMA FAIL: {list(error.absolute_path)}: {error.message}", file=sys.stderr)
        return 1

    expected = boundary_commitment(fixture["authority_boundary"])
    print("COMPUTED_EXPECTED_BOUNDARY_SHA256=" + expected)
    print("COMPUTED_ARCHITECTURE_DERIVATION_SHA256=" + derivation_commitment(fixture["boundary_derivations"]["architecture"]))
    print("COMPUTED_CLAIM_DERIVATION_SHA256=" + derivation_commitment(fixture["boundary_derivations"]["claim_obligations"]))
    print("COMPUTED_OWNER_CENSUS_SHA256=" + census_commitment(fixture["owner_census"]))
    print("COMPUTED_OBSERVER_CENSUS_SHA256=" + census_commitment(fixture["observer_census"]))
    if fixture["authority_boundary"]["expected_boundary_sha256"] != expected:
        raise SystemExit(
            "FAIL: expected-boundary digest is stale: "
            f"actual={expected} expected={fixture['authority_boundary']['expected_boundary_sha256']}"
        )
    if fixture["authority_boundary"]["receipt_boundary_sha256"] != expected:
        raise SystemExit("FAIL: authority receipt does not bind expected-boundary digest")
    for name, derivation in fixture["boundary_derivations"].items():
        actual = derivation_commitment(derivation)
        if derivation["manifest_sha256"] != actual:
            raise SystemExit(
                f"FAIL: {name} derivation digest is stale: actual={actual} "
                f"expected={derivation['manifest_sha256']}"
            )
    for name in ("owner_census", "observer_census"):
        actual = census_commitment(fixture[name])
        if fixture[name]["manifest_sha256"] != actual:
            raise SystemExit(
                f"FAIL: {name} census digest is stale: actual={actual} "
                f"expected={fixture[name]['manifest_sha256']}"
            )

    baseline, reasons = evaluate(fixture)
    if baseline != "CLOSED_FOR_AUTHORIZED_CLAIM_BOUNDARY":
        raise SystemExit(f"FAIL: baseline expected CLOSED; got {baseline}: {reasons}")

    mutations: list[tuple[str, dict[str, Any], str]] = []

    case = copy.deepcopy(fixture)
    case["owner_census"]["source_family_refs"].remove("system:qms")
    case["observer_census"]["source_family_refs"].remove("system:qms")
    recompute_commitments(case)
    mutations.append(("whole required source omitted from both agreeing censuses", case, "BOUNDARY_GAP"))

    case = copy.deepcopy(fixture)
    case["owner_census"]["interface_refs"].remove("interface:qms-metrology")
    case["observer_census"]["interface_refs"].remove("interface:qms-metrology")
    recompute_commitments(case)
    mutations.append(("required interface omitted from both agreeing censuses", case, "BOUNDARY_GAP"))

    case = copy.deepcopy(fixture)
    case["observer_census"]["source_family_refs"].remove("system:qms")
    recompute_commitments(case)
    mutations.append(("owner observer source census disagreement", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["owner_census"]["visibility_state"] = "PARTIAL"
    recompute_commitments(case)
    mutations.append(("partial catalogue visibility", case, "CATALOGUE_CENSUS_INCOMPLETE"))

    case = copy.deepcopy(fixture)
    case["owner_census"]["privilege_evidence_status"] = "UNVERIFIED"
    recompute_commitments(case)
    mutations.append(("discovery privilege unverified", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["observer_census"]["discovery_tool_ref"] = case["owner_census"]["discovery_tool_ref"]
    recompute_commitments(case)
    mutations.append(("same owner and observer discovery tool", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    shared = "domain:shared-metadata-cache"
    case["owner_census"]["failure_domain_refs"].append(shared)
    case["observer_census"]["failure_domain_refs"].append(shared)
    case["independence_policy"]["critical_failure_domains"].append(shared)
    recompute_commitments(case)
    mutations.append(("shared critical metadata failure domain", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["observer_census"]["enumerated_object_classes"].remove("RLS_POLICY")
    recompute_commitments(case)
    mutations.append(("required RLS policy catalogue class not enumerated", case, "CATALOGUE_CENSUS_INCOMPLETE"))

    case = copy.deepcopy(fixture)
    case["observer_census"]["first_seen_unix_ms"] = case["scope"]["as_known_at_unix_ms"] + 1
    recompute_commitments(case)
    mutations.append(("observer receipt first seen after historical cutoff", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["approved_exclusions"].append({
        "target_ref": "system:qms",
        "reason_ref": "reason:convenience",
        "authority_receipt_ref": "receipt:missing-authority",
        "verification_status": "DENIED",
        "effective_from_unix_ms": 900,
        "effective_until_unix_ms": None,
    })
    mutations.append(("explicitly denied source-boundary exclusion", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["authority_boundary"]["receipt_boundary_sha256"] = "f" * 64
    mutations.append(("authority receipt does not bind expected boundary", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["boundary_derivations"]["claim_obligations"]["basis_ref"] = case["boundary_derivations"]["architecture"]["basis_ref"]
    recompute_commitments(case)
    mutations.append(("same expected-boundary derivation basis", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["boundary_derivations"]["claim_obligations"]["source_family_refs"].remove("system:qms")
    recompute_commitments(case)
    mutations.append(("independent claim derivation omits a source family", case, "UNVERIFIED"))

    for name, case, expected_status in mutations:
        actual, reasons = evaluate(case)
        if actual != expected_status:
            raise SystemExit(f"FAIL: {name} expected {expected_status}, got {actual}: {reasons}")

    permuted = copy.deepcopy(fixture)
    permuted["authority_boundary"]["expected_source_families"].reverse()
    permuted["authority_boundary"]["expected_interfaces"].reverse()
    permuted["authority_boundary"]["required_catalogue_object_classes"].reverse()
    for derivation in permuted["boundary_derivations"].values():
        derivation["source_family_refs"].reverse()
        derivation["interface_refs"].reverse()
        derivation["failure_domain_refs"].reverse()
    for name in ("owner_census", "observer_census"):
        permuted[name]["source_family_refs"].reverse()
        permuted[name]["interface_refs"].reverse()
        permuted[name]["enumerated_object_classes"].reverse()
        permuted[name]["failure_domain_refs"].reverse()
    recompute_commitments(permuted)
    if evaluate(permuted)[0] != baseline:
        raise SystemExit("FAIL: boundary disposition changed under set-order permutation")

    print("PASS: Draft 2020-12 source-boundary adequacy schema and deterministic commitments")
    print(f"PASS: {len(mutations)} omission, authority, visibility, independence and temporal controls")
    print("PASS: source/interface and catalogue-object closure are distinct dispositions")
    print("PASS: boundary outcome invariant to set-order permutation")
    print("LIMIT: trusts upstream authority/architecture/claim derivation assertions; does not authenticate them or prove global/physical truth")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
