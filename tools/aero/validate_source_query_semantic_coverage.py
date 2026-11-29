#!/usr/bin/env python3
"""Independent oracle for AERO claim-derived source-query semantic coverage v0.1.

The oracle checks a typed normalized query IR, not arbitrary vendor SQL. It
cannot prove that a database or adapter truthfully implements the IR.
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
SCHEMA = AVIATION / "schemas" / "aero_source_query_semantic_coverage_v0_1.schema.json"
FIXTURE = AVIATION / "examples" / "aero_source_query_semantic_coverage_v0_1.json"
CANON = "rust-serde-json-struct-order-v1"
KIND_ORDER = {
    "SUBJECT_SCOPE": 0,
    "CONFIGURATION_SCOPE": 1,
    "EFFECTIVE_START_BEFORE_WINDOW_END": 2,
    "EFFECTIVE_END_AFTER_WINDOW_START": 3,
    "APPROVED_EXCLUSION": 4,
    "UNREVIEWED_FILTER": 5,
}
OPERATOR_ORDER = {"EQUAL": 0, "LESS_THAN": 1, "GREATER_THAN": 2}
JOIN_ORDER = {
    "PRESERVE_RELATION": 0,
    "PRESERVE_BOTH": 1,
    "INNER": 2,
    "FILTER_RELATION": 3,
    "UNKNOWN": 4,
}
WINDOW_START = "decision-window:start"
WINDOW_END = "decision-window:end"


def sha_bytes(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def sha_json(value: Any) -> str:
    return sha_bytes(json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


def catalogue_commitment(catalogue: dict[str, Any]) -> str:
    definitions = copy.deepcopy(catalogue["relation_definitions"])
    for definition in definitions:
        definition["required_projection_field_refs"].sort()
    definitions.sort(key=lambda item: item["relation_family_ref"])
    return sha_json({
        "schema": "AeroSourceRelationCatalogueCommitmentV0_1",
        "canonicalization_profile": CANON,
        "catalogue_ref": catalogue["catalogue_ref"],
        "source_system_ref": catalogue["source_system_ref"],
        "version_ref": catalogue["version_ref"],
        "relation_definitions": definitions,
    })


def relation_manifest_commitment(manifest: dict[str, Any]) -> str:
    obligations = copy.deepcopy(manifest["obligations"])
    for item in obligations:
        item["required_projection_field_refs"].sort()
        item["allowed_exclusion_rule_refs"].sort()
    obligations.sort(key=lambda item: (item["obligation_id"], item["relation_family_ref"]))
    return sha_json({
        "schema": "AeroRequiredSourceRelationManifestCommitmentV0_1",
        "canonicalization_profile": CANON,
        "manifest_ref": manifest["manifest_ref"],
        "claim_id": manifest["claim_id"],
        "subject_ref": manifest["subject_ref"],
        "configuration_ref": manifest["configuration_ref"],
        "window_start_unix_ms": manifest["window_start_unix_ms"],
        "window_end_unix_ms": manifest["window_end_unix_ms"],
        "source_system_ref": manifest["source_system_ref"],
        "decision_context_sha256": manifest["decision_context_sha256"],
        "catalogue_sha256": manifest["catalogue_sha256"],
        "derived_from_obligation_manifest_sha256": manifest["derived_from_obligation_manifest_sha256"],
        "derivation_profile_sha256": manifest["derivation_profile_sha256"],
        "obligations": obligations,
    })


def query_semantic_commitment(query: dict[str, Any]) -> str:
    scans = copy.deepcopy(query["scans"])
    for scan in scans:
        scan["projected_field_refs"].sort()
        scan["predicates"].sort(key=lambda item: (
            KIND_ORDER[item["kind"]],
            item["field_ref"],
            OPERATOR_ORDER[item["operator"]],
            item["operand_ref"],
            item["approved_rule_ref"] or "",
        ))
    scans.sort(key=lambda item: item["relation_family_ref"])
    joins = copy.deepcopy(query["joins"])
    joins.sort(key=lambda item: (
        item["parent_relation_family_ref"],
        item["relation_family_ref"],
        item["parent_field_ref"],
        item["relation_field_ref"],
        JOIN_ORDER[item["preservation"]],
    ))
    return sha_json({
        "schema": "AeroNormalizedQuerySemanticsV0_1",
        "canonicalization_profile": CANON,
        "scans": scans,
        "joins": joins,
    })


def valid_id(value: str) -> bool:
    return bool(value) and value == value.strip() and all(33 <= ord(ch) <= 126 for ch in value)


def valid_sha(value: str) -> bool:
    return len(value) == 64 and all(ch in "0123456789abcdef" for ch in value)


def verify_provenance(provenance: dict[str, Any], scope: dict[str, Any], label: str) -> tuple[set[str], set[str]]:
    rejected: set[str] = set()
    unverified: set[str] = set()
    if provenance["verification_status"] == "FAILED":
        rejected.add(f"{label}_EXECUTION_RECEIPT_FAILED")
    elif provenance["verification_status"] == "UNVERIFIED":
        unverified.add(f"{label}_EXECUTION_RECEIPT_UNVERIFIED")
    for field in ("authority_namespace", "execution_domain_ref", "control_plane_ref", "access_policy_ref"):
        if not valid_id(provenance[field]):
            rejected.add(f"{label}_EXECUTION_PROVENANCE_INVALID")
    for field in ("adapter_build_sha256", "query_compiler_sha256"):
        if not valid_sha(provenance[field]):
            rejected.add(f"{label}_EXECUTION_PROVENANCE_INVALID")
    if (provenance["receiver_first_seen_at_unix_ms"] > scope["as_known_at_unix_ms"]
            or not (provenance["authority_effective_from_unix_ms"] <= scope["as_known_at_unix_ms"]
                    < provenance["authority_effective_until_unix_ms"])):
        unverified.add(f"{label}_EXECUTION_PROVENANCE_NOT_VALID_AT_CUTOFF")
    for field in ("etl_pipeline_ref", "database_view_ref", "replica_ref"):
        if provenance[field] is not None and not valid_id(provenance[field]):
            rejected.add(f"{label}_EXECUTION_LINEAGE_INVALID")
    if any(not valid_id(item) for item in provenance["lineage_dependency_refs"]):
        rejected.add(f"{label}_DEPENDENCY_REFERENCE_INVALID")
    return rejected, unverified


def verify_path(path: dict[str, Any], scope: dict[str, Any], catalogue: dict[str, Any],
                manifest: dict[str, Any], label: str) -> dict[str, set[str]]:
    result = {"gaps": set(), "rejected": set(), "unverified": set(), "covered": set()}
    if query_semantic_commitment(path["query_semantics"]) != path["semantic_commitment_sha256"]:
        result["rejected"].add(f"{label}_SEMANTIC_COMMITMENT_MISMATCH")
    rejected, unverified = verify_provenance(path["provenance"], scope, label)
    result["rejected"].update(rejected)
    result["unverified"].update(unverified)

    definitions: dict[str, dict[str, Any]] = {}
    for definition in catalogue["relation_definitions"]:
        family = definition["relation_family_ref"]
        if family in definitions:
            result["rejected"].add("DUPLICATE_CATALOGUE_RELATION_FAMILY")
        definitions[family] = definition

    scans: dict[str, dict[str, Any]] = {}
    aliases: set[str] = set()
    for scan in path["query_semantics"]["scans"]:
        if not valid_id(scan["alias"]) or scan["alias"] in aliases:
            result["rejected"].add(f"{label}_DUPLICATE_OR_INVALID_SCAN_ALIAS")
        aliases.add(scan["alias"])
        family = scan["relation_family_ref"]
        if family in scans:
            result["rejected"].add(f"{label}_DUPLICATE_RELATION_SCAN")
        scans[family] = scan
        if family not in definitions:
            result["rejected"].add(f"{label}_UNKNOWN_RELATION_FAMILY")

    joins: dict[tuple[str, str], dict[str, Any]] = {}
    for join in path["query_semantics"]["joins"]:
        if (join["parent_relation_family_ref"] not in definitions
                or join["relation_family_ref"] not in definitions
                or join["parent_relation_family_ref"] not in scans
                or join["relation_family_ref"] not in scans):
            result["rejected"].add(f"{label}_JOIN_REFERENCES_UNKNOWN_OR_UNSCANNED_RELATION")
        key = (join["parent_relation_family_ref"], join["relation_family_ref"])
        if key in joins:
            result["rejected"].add(f"{label}_DUPLICATE_RELATION_JOIN")
        joins[key] = join

    for obligation in manifest["obligations"]:
        obligation_id = obligation["obligation_id"]
        family = obligation["relation_family_ref"]
        definition = definitions.get(family)
        scan = scans.get(family)
        if definition is None or scan is None:
            if obligation["mandatory"]:
                result["gaps"].add(obligation_id)
            continue

        covered = True
        if (scan["source_object_ref"] != definition["source_object_ref"]
                or definition["source_system_ref"] != scope["source_system_ref"]):
            result["rejected"].add(f"{label}_SOURCE_OBJECT_OR_SYSTEM_MISMATCH")
            covered = False

        projection = set(scan["projected_field_refs"])
        if len(projection) != len(scan["projected_field_refs"]):
            result["rejected"].add(f"{label}_DUPLICATE_PROJECTED_FIELD")
            covered = False
        required_fields = (set(definition["required_projection_field_refs"])
                           | set(obligation["required_projection_field_refs"]))
        if not required_fields.issubset(projection):
            covered = False
            result["gaps"].add(obligation_id)

        seen: set[str] = set()
        subject_ok = config_ok = start_ok = end_ok = False
        for predicate in scan["predicates"]:
            kind = predicate["kind"]
            if kind in seen:
                result["rejected"].add(f"{label}_DUPLICATE_QUERY_PREDICATE")
                covered = False
                continue
            seen.add(kind)
            if kind == "SUBJECT_SCOPE":
                subject_ok = (predicate["field_ref"] == definition["subject_field_ref"]
                              and predicate["operator"] == "EQUAL"
                              and predicate["operand_ref"] == scope["subject_ref"])
            elif kind == "CONFIGURATION_SCOPE":
                config_ok = (predicate["field_ref"] == definition["configuration_field_ref"]
                             and predicate["operator"] == "EQUAL"
                             and predicate["operand_ref"] == scope["configuration_ref"])
            elif kind == "EFFECTIVE_START_BEFORE_WINDOW_END":
                start_ok = (predicate["field_ref"] == definition["effective_from_field_ref"]
                            and predicate["operator"] == "LESS_THAN"
                            and predicate["operand_ref"] == WINDOW_END)
            elif kind == "EFFECTIVE_END_AFTER_WINDOW_START":
                end_ok = (predicate["field_ref"] == definition["effective_until_field_ref"]
                          and predicate["operator"] == "GREATER_THAN"
                          and predicate["operand_ref"] == WINDOW_START)
            elif kind == "APPROVED_EXCLUSION":
                allowed = predicate["approved_rule_ref"] in obligation["allowed_exclusion_rule_refs"]
                if not allowed:
                    covered = False
                    result["gaps"].add(obligation_id)
            elif kind == "UNREVIEWED_FILTER":
                covered = False
                result["gaps"].add(obligation_id)
        if not (subject_ok and config_ok and start_ok and end_ok):
            covered = False
            result["gaps"].add(obligation_id)

        parent = definition["parent_relation_family_ref"]
        parent_field = definition["parent_join_field_ref"]
        relation_field = definition["relation_join_field_ref"]
        if parent is None and parent_field is None and relation_field is None:
            pass
        elif parent is not None and parent_field is not None and relation_field is not None:
            join = joins.get((parent, family))
            if (join is None or join["parent_field_ref"] != parent_field
                    or join["relation_field_ref"] != relation_field
                    or join["preservation"] not in ("PRESERVE_RELATION", "PRESERVE_BOTH")
                    or parent not in scans):
                covered = False
                result["gaps"].add(obligation_id)
        else:
            result["rejected"].add("CATALOGUE_JOIN_DEFINITION_INCOMPLETE")
            covered = False

        if covered:
            result["covered"].add(family)
    return result


def verify_independence(owner: dict[str, Any], observer: dict[str, Any],
                        policy: dict[str, Any]) -> set[str]:
    reasons: set[str] = set()
    if owner["authority_namespace"] == observer["authority_namespace"]:
        reasons.add("OBSERVER_AUTHORITY_NAMESPACE_NOT_DISTINCT")
    checks = [
        ("require_distinct_adapter_build", "adapter_build_sha256", "OBSERVER_SHARES_ADAPTER_BUILD"),
        ("require_distinct_query_compiler", "query_compiler_sha256", "OBSERVER_SHARES_QUERY_COMPILER"),
        ("require_distinct_execution_domain", "execution_domain_ref", "OBSERVER_SHARES_EXECUTION_DOMAIN"),
        ("require_distinct_control_plane", "control_plane_ref", "OBSERVER_SHARES_CONTROL_PLANE"),
        ("require_distinct_access_policy", "access_policy_ref", "OBSERVER_SHARES_ACCESS_POLICY"),
    ]
    for enabled, field, reason in checks:
        if policy[enabled] and owner[field] == observer[field]:
            reasons.add(reason)
    optional_checks = [
        ("require_distinct_etl_pipeline", "etl_pipeline_ref",
         "OBSERVER_SHARES_ETL_PIPELINE", "OBSERVER_ETL_PIPELINE_IDENTITY_UNVERIFIED"),
        ("require_distinct_database_view", "database_view_ref",
         "OBSERVER_SHARES_DATABASE_VIEW", "OBSERVER_DATABASE_VIEW_IDENTITY_UNVERIFIED"),
        ("require_distinct_replica", "replica_ref",
         "OBSERVER_SHARES_REPLICA", "OBSERVER_REPLICA_IDENTITY_UNVERIFIED"),
    ]
    for enabled, field, shared_reason, unknown_reason in optional_checks:
        if not policy[enabled]:
            continue
        owner_ref = owner[field]
        observer_ref = observer[field]
        if owner_ref is None or observer_ref is None:
            reasons.add(unknown_reason)
        elif owner_ref == observer_ref:
            reasons.add(shared_reason)
    allowed = set(policy["allowed_shared_dependency_refs"])
    shared = (set(owner["lineage_dependency_refs"]) & set(observer["lineage_dependency_refs"])) - allowed
    if shared:
        reasons.add("OBSERVER_HAS_UNDECLARED_SHARED_DEPENDENCY")
    return reasons


def evaluate(source: dict[str, Any]) -> tuple[str, set[str], set[str]]:
    reasons: set[str] = set()
    rejected = unverified = incomplete = semantic_gap = independence_unverified = False
    scope = source["scope"]
    catalogue = source["catalogue"]
    manifest = source["required_relations"]

    if source["schema"] != "AeroSourceQuerySemanticCoverageV0_1":
        rejected = True
        reasons.add("SCHEMA_MISMATCH")
    if (scope["window_start_unix_ms"] >= scope["window_end_unix_ms"]
            or any(not valid_id(scope[field]) for field in
                   ("claim_id", "subject_ref", "configuration_ref", "source_system_ref"))):
        rejected = True
        reasons.add("INVALID_CLAIM_SCOPE")

    if (catalogue_commitment(catalogue) != catalogue["catalogue_sha256"]
            or catalogue["source_system_ref"] != scope["source_system_ref"]):
        rejected = True
        reasons.add("SOURCE_CATALOGUE_COMMITMENT_MISMATCH")
    if (relation_manifest_commitment(manifest) != manifest["manifest_sha256"]
            or manifest["decision_context_sha256"] != scope["decision_context_sha256"]
            or manifest["catalogue_sha256"] != catalogue["catalogue_sha256"]
            or manifest["claim_id"] != scope["claim_id"]
            or manifest["subject_ref"] != scope["subject_ref"]
            or manifest["configuration_ref"] != scope["configuration_ref"]
            or manifest["source_system_ref"] != scope["source_system_ref"]
            or manifest["window_start_unix_ms"] != scope["window_start_unix_ms"]
            or manifest["window_end_unix_ms"] != scope["window_end_unix_ms"]):
        rejected = True
        reasons.add("REQUIRED_RELATION_MANIFEST_SCOPE_OR_COMMITMENT_MISMATCH")
    if not valid_sha(manifest["derived_from_obligation_manifest_sha256"]) or not valid_sha(manifest["derivation_profile_sha256"]):
        rejected = True
        reasons.add("OBLIGATION_DERIVATION_COMMITMENT_INVALID")
    if any(item["mandatory"] != item["hard_gate"] for item in manifest["obligations"]):
        rejected = True
        reasons.add("REQUIRED_RELATION_OBLIGATION_HARD_GATE_SEVERITY_MISMATCH")
    if any(not valid_id(item["obligation_id"]) or not valid_id(item["requirement_source_ref"])
           or not valid_id(item["relation_family_ref"]) for item in manifest["obligations"]):
        rejected = True
        reasons.add("REQUIRED_RELATION_OBLIGATION_PROVENANCE_INVALID")
    if manifest["verification_status"] == "FAILED":
        rejected = True
        reasons.add("REQUIRED_RELATION_MANIFEST_FAILED")
    elif manifest["verification_status"] == "UNVERIFIED":
        unverified = True
        reasons.add("REQUIRED_RELATION_MANIFEST_UNVERIFIED")
    if (manifest["receiver_first_seen_at_unix_ms"] > scope["as_known_at_unix_ms"]
            or not (manifest["authority_effective_from_unix_ms"] <= scope["as_known_at_unix_ms"]
                    < manifest["authority_effective_until_unix_ms"])):
        unverified = True
        reasons.add("REQUIRED_RELATION_MANIFEST_NOT_VALID_AT_CUTOFF")

    owner_result = verify_path(source["owner_query"], scope, catalogue, manifest, "OWNER")
    observer_result = None
    reasons.update(owner_result["rejected"])
    reasons.update(owner_result["unverified"])
    if owner_result["gaps"]:
        semantic_gap = True
        reasons.add("OWNER_QUERY_SEMANTIC_COVERAGE_GAP")
    rejected |= bool(owner_result["rejected"])
    unverified |= bool(owner_result["unverified"])

    if source["observer_query"] is not None:
        observer_result = verify_path(source["observer_query"], scope, catalogue, manifest, "OBSERVER")
        reasons.update(observer_result["rejected"])
        reasons.update(observer_result["unverified"])
        if observer_result["gaps"]:
            semantic_gap = True
            reasons.add("OBSERVER_QUERY_SEMANTIC_COVERAGE_GAP")
        rejected |= bool(observer_result["rejected"])
        unverified |= bool(observer_result["unverified"])
        independence_reasons = verify_independence(
            source["owner_query"]["provenance"], source["observer_query"]["provenance"],
            source["independence_policy"])
        reasons.update(independence_reasons)
        independence_unverified = bool(independence_reasons)
    elif source["independence_policy"]["require_observer"]:
        incomplete = True
        reasons.add("REQUIRED_INDEPENDENT_OBSERVER_MISSING")

    if source["independence_policy"]["require_observer"] and observer_result is not None:
        required = {item["relation_family_ref"] for item in manifest["obligations"] if item["mandatory"]}
        if not required.issubset(owner_result["covered"]) or not required.issubset(observer_result["covered"]):
            semantic_gap = True
            reasons.add("OWNER_OBSERVER_RELATION_COVERAGE_NOT_PAIRED")

    if rejected:
        disposition = "REJECTED"
    elif independence_unverified:
        disposition = "INDEPENDENCE_UNVERIFIED"
    elif unverified:
        disposition = "UNVERIFIED"
    elif incomplete:
        disposition = "INCOMPLETE"
    elif semantic_gap:
        disposition = "SEMANTIC_COVERAGE_GAP"
    else:
        disposition = "SEMANTICALLY_COVERED"
    uncovered = set(owner_result["gaps"])
    if observer_result is not None:
        uncovered.update(observer_result["gaps"])
    return disposition, reasons, uncovered


def main() -> int:
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    schema_errors = sorted(validator.iter_errors(fixture),
                           key=lambda error: (list(map(str, error.absolute_path)), error.message))
    if schema_errors:
        for error in schema_errors:
            print(f"SCHEMA FAIL /{'/'.join(map(str, error.absolute_path))}: {error.message}")
        return 1

    baseline, baseline_reasons, baseline_gaps = evaluate(fixture)
    if baseline != "SEMANTICALLY_COVERED" or baseline_reasons or baseline_gaps:
        raise SystemExit(f"FAIL: baseline expected SEMANTICALLY_COVERED; got {baseline}: {baseline_reasons} {baseline_gaps}")

    mutations: list[tuple[str, dict[str, Any], str]] = []
    case = copy.deepcopy(fixture)
    case["owner_query"]["query_semantics"]["scans"].pop()
    case["owner_query"]["semantic_commitment_sha256"] = query_semantic_commitment(case["owner_query"]["query_semantics"])
    mutations.append(("omitted required relation", case, "SEMANTIC_COVERAGE_GAP"))

    case = copy.deepcopy(fixture)
    case["owner_query"]["query_semantics"]["joins"][0]["preservation"] = "INNER"
    case["owner_query"]["semantic_commitment_sha256"] = query_semantic_commitment(case["owner_query"]["query_semantics"])
    mutations.append(("inner join drops relation rows", case, "SEMANTIC_COVERAGE_GAP"))

    case = copy.deepcopy(fixture)
    case["owner_query"]["query_semantics"]["scans"][1]["projected_field_refs"].remove("field:lot:grade")
    case["owner_query"]["semantic_commitment_sha256"] = query_semantic_commitment(case["owner_query"]["query_semantics"])
    mutations.append(("missing required projection", case, "SEMANTIC_COVERAGE_GAP"))

    case = copy.deepcopy(fixture)
    case["owner_query"]["query_semantics"]["scans"][1]["predicates"][2]["operand_ref"] = "decision-window:start"
    case["owner_query"]["semantic_commitment_sha256"] = query_semantic_commitment(case["owner_query"]["query_semantics"])
    mutations.append(("incorrect temporal boundary", case, "SEMANTIC_COVERAGE_GAP"))

    case = copy.deepcopy(fixture)
    case["owner_query"]["query_semantics"]["scans"][1]["predicates"].append({
        "kind":"UNREVIEWED_FILTER","field_ref":"field:lot:hazard","operator":"EQUAL",
        "operand_ref":"low-only","approved_rule_ref":None})
    case["owner_query"]["semantic_commitment_sha256"] = query_semantic_commitment(case["owner_query"]["query_semantics"])
    mutations.append(("unreviewed hidden filter", case, "SEMANTIC_COVERAGE_GAP"))

    case = copy.deepcopy(fixture)
    owner = case["owner_query"]["provenance"]
    observer = case["observer_query"]["provenance"]
    observer["query_compiler_sha256"] = owner["query_compiler_sha256"]
    observer["etl_pipeline_ref"] = owner["etl_pipeline_ref"]
    mutations.append(("shared compiler and ETL", case, "INDEPENDENCE_UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["observer_query"]["provenance"]["replica_ref"] = case["owner_query"]["provenance"]["replica_ref"]
    mutations.append(("shared replica", case, "INDEPENDENCE_UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["observer_query"]["provenance"]["etl_pipeline_ref"] = None
    mutations.append(("missing observer ETL identity", case, "INDEPENDENCE_UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["owner_query"]["provenance"]["database_view_ref"] = None
    mutations.append(("missing owner database view identity", case, "INDEPENDENCE_UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["owner_query"]["provenance"]["replica_ref"] = None
    case["observer_query"]["provenance"]["replica_ref"] = None
    mutations.append(("missing both replica identities", case, "INDEPENDENCE_UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["observer_query"]["provenance"]["receiver_first_seen_at_unix_ms"] = 101
    mutations.append(("late observer receipt", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["catalogue"]["catalogue_sha256"] = "f" * 64
    mutations.append(("catalogue commitment mismatch", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["observer_query"]["provenance"]["authority_namespace"] = case["owner_query"]["provenance"]["authority_namespace"]
    mutations.append(("same authority namespace", case, "INDEPENDENCE_UNVERIFIED"))

    for name, mutant, expected in mutations:
        actual, errors, _ = evaluate(mutant)
        if actual != expected or not errors:
            raise SystemExit(f"FAIL: {name} expected {expected}, got {actual}: {errors}")

    # Set-like query components are order invariant under the normalized IR.
    permuted = copy.deepcopy(fixture)
    for path_name in ("owner_query", "observer_query"):
        query = permuted[path_name]["query_semantics"]
        query["scans"].reverse()
        for scan in query["scans"]:
            scan["projected_field_refs"].reverse()
            scan["predicates"].reverse()
        permuted[path_name]["semantic_commitment_sha256"] = query_semantic_commitment(query)
    if query_semantic_commitment(permuted["owner_query"]["query_semantics"]) != fixture["owner_query"]["semantic_commitment_sha256"]:
        raise SystemExit("FAIL: semantic commitment changed under set-order permutation")
    if evaluate(permuted)[0] != "SEMANTICALLY_COVERED":
        raise SystemExit("FAIL: result changed under set-order permutation")

    print("PASS: Draft 2020-12 schema and independent catalogue/obligation/query commitments")
    print(f"PASS: {len(mutations)} adversarial semantic/independence mutations")
    print("PASS: normalized query commitment and disposition are invariant to set ordering")
    print("LIMIT: validates the typed query IR and trusted lineage receipts; does not parse SQL or prove database/physical truth")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
