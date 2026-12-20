#!/usr/bin/env python3
"""Independent oracle for AERO claim-to-source-relation obligation compilation v0.1.

The oracle re-derives the closed claim obligation profile and checks a
policy-bound relation mapping. It is not a signature verifier, authority
registry, universal ontology, or proof of real-world dependency completeness.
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
SCHEMA = AVIATION / "schemas" / "aero_claim_relation_obligation_compiler_v0_1.schema.json"
FIXTURE = AVIATION / "examples" / "aero_claim_relation_obligation_compiler_v0_1.json"
CLAIM_SCHEMA = AVIATION / "schemas" / "aero_claim_specification_v0_1.schema.json"
CANON = "rust-serde-json-struct-order-v1"
PROFILE_ID = "aero-scalar-engineering-claim-v0.1"

REQUIRED_RULES = [
    ["claim_identity", "CLAIM_IDENTITY", True, True],
    ["semantic_validity", "SEMANTIC_VALIDITY", True, True],
    ["producer_authority", "PRODUCER_AUTHORITY", True, True],
    ["model_applicability", "MODEL_APPLICABILITY", True, True],
    ["temporal_knowledge", "TEMPORAL_KNOWLEDGE", True, True],
    ["dependency_observation", "DEPENDENCY_OBSERVATION", True, True],
]


def sha_bytes(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def sha_json(value: Any) -> str:
    return sha_bytes(json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


def claim_semantic_sha(spec: dict[str, Any]) -> str:
    return sha_json({
        "schema": "AeroClaimSpecificationSemanticCommitmentV1",
        "canonicalization_profile": CANON,
        "specification": spec,
    })


def profile_sha() -> str:
    return sha_json({
        "schema": "AeroClaimRequirementProfileCommitmentV1",
        "canonicalization_profile": CANON,
        "profile_id": PROFILE_ID,
        "required_rules": REQUIRED_RULES,
        "strata_rule": ["MODEL_CREDIBILITY_PER_REQUIRED_STRATUM", True, True],
        "evidence_class_rule": ["EVIDENCE_INTEGRITY_PER_REQUIRED_CLASS", True, True],
        "uncertainty_rule": ["MODEL_CREDIBILITY_FOR_DECLARED_UNCERTAINTY", True, True],
        "defeater_rule": ["DEFEATER_RESOLUTION_FOR_ASSUMPTIONS_AND_EXCLUSIONS", False, False],
    })


def derive_obligations(spec: dict[str, Any]) -> list[dict[str, Any]]:
    output: list[dict[str, Any]] = []
    for ident, kind, source in [
        ("claim-identity", "CLAIM_IDENTITY", "claim-spec:/claim_id+subject_ref+configuration_ref"),
        ("semantic-validity", "SEMANTIC_VALIDITY", "claim-spec:/measurand+predicate+population+intended_use_ref"),
        ("producer-authority", "PRODUCER_AUTHORITY", "claim-spec:/acceptance_authority_role_ref"),
        ("model-applicability", "MODEL_APPLICABILITY", "claim-spec:/operating_envelope_ref+intended_use_ref"),
        ("temporal-knowledge", "TEMPORAL_KNOWLEDGE", "claim-spec:/validity"),
        ("dependency-observation", "DEPENDENCY_OBSERVATION", "claim-spec:/subject_ref+configuration_ref+validity"),
    ]:
        output.append({
            "obligation_id": ident, "kind": kind, "mandatory": True, "hard_gate": True,
            "requirement_source_ref": source, "scoped_subject_ref": spec["subject_ref"],
        })
    for evidence_class in spec["required_evidence_classes"]:
        output.append({
            "obligation_id": f"evidence-integrity:{evidence_class}",
            "kind": "EVIDENCE_INTEGRITY", "mandatory": True, "hard_gate": True,
            "requirement_source_ref": f"claim-spec:/required_evidence_classes/{evidence_class}",
            "scoped_subject_ref": spec["subject_ref"],
        })
    for stratum in spec["population"]["required_strata"]:
        output.append({
            "obligation_id": f"model-credibility:{stratum['stratum_id']}",
            "kind": "MODEL_CREDIBILITY", "mandatory": True, "hard_gate": True,
            "requirement_source_ref": f"claim-spec:/population/required_strata/{stratum['stratum_id']}",
            "scoped_subject_ref": (
                f"{spec['population']['population_ref']}|{stratum['dimension_ref']}|{stratum['level_ref']}"
            ),
        })
    output.append({
        "obligation_id": "model-uncertainty", "kind": "MODEL_CREDIBILITY", "mandatory": True, "hard_gate": True,
        "requirement_source_ref": (
            f"claim-spec:/uncertainty/treatment+method_ref:{spec['uncertainty']['method_ref']}"
        ),
        "scoped_subject_ref": spec["subject_ref"],
    })
    for assumption in spec["assumptions"]:
        output.append({
            "obligation_id": f"assumption-defeater:{assumption}",
            "kind": "DEFEATER_RESOLUTION", "mandatory": False, "hard_gate": False,
            "requirement_source_ref": f"claim-spec:/assumptions/{assumption}",
            "scoped_subject_ref": spec["subject_ref"],
        })
    for exclusion in spec["exclusions"]:
        output.append({
            "obligation_id": f"exclusion-defeater:{exclusion}",
            "kind": "DEFEATER_RESOLUTION", "mandatory": False, "hard_gate": False,
            "requirement_source_ref": f"claim-spec:/exclusions/{exclusion}",
            "scoped_subject_ref": spec["subject_ref"],
        })
    output.sort(key=lambda item: item["obligation_id"])
    return output


def obligation_manifest_sha(spec: dict[str, Any], semantic_sha: str,
                            profile_digest: str, obligations: list[dict[str, Any]]) -> str:
    return sha_json({
        "schema": "AeroDerivedClaimObligationManifestV0_1",
        "canonicalization_profile": CANON,
        "claim_id": spec["claim_id"],
        "claim_specification_semantic_sha256": semantic_sha,
        "profile_sha256": profile_digest,
        "obligations": obligations,
    })


def decision_context_sha(context: dict[str, Any]) -> str:
    ordered = {
        "schema": "AeroDecisionContextV0_1",
        "canonicalization_profile": CANON,
        "claim_id": context["claim_id"],
        "subject_ref": context["subject_ref"],
        "configuration_ref": context["configuration_ref"],
        "operating_envelope_ref": context["operating_envelope_ref"],
        "acquisition_time_earliest_unix_ms": context["acquisition_time_earliest_unix_ms"],
        "acquisition_time_latest_unix_ms": context["acquisition_time_latest_unix_ms"],
        "as_known_at_unix_ms": context["as_known_at_unix_ms"],
        "source_scope_manifest_sha256": context["source_scope_manifest_sha256"],
        "evidence_knowledge_cut_sha256": context["evidence_knowledge_cut_sha256"],
        "trust_policy_sha256": context["trust_policy_sha256"],
        "claim_specification_sha256": context["claim_specification_sha256"],
        "required_evidence_manifest_sha256": context["required_evidence_manifest_sha256"],
        "risk_classification_sha256": context["risk_classification_sha256"],
        "model_applicability_profile_sha256": context["model_applicability_profile_sha256"],
    }
    return sha_json(ordered)


def catalogue_sha(catalogue: dict[str, Any]) -> str:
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


def policy_sha(policy: dict[str, Any]) -> str:
    rules = copy.deepcopy(policy["rules"])
    for rule in rules:
        rule["additional_required_projection_field_refs"].sort()
        rule["allowed_exclusion_rule_refs"].sort()
    rules.sort(key=lambda item: (item["obligation_id"], item["relation_family_ref"]))
    return sha_json({
        "schema": "AeroClaimRelationBindingPolicyCommitmentV0_1",
        "canonicalization_profile": CANON,
        "policy_ref": policy["policy_ref"],
        "owner_namespace": policy["owner_namespace"],
        "authority_role_ref": policy["authority_role_ref"],
        "claim_id": policy["claim_id"],
        "source_system_ref": policy["source_system_ref"],
        "decision_context_sha256": policy["decision_context_sha256"],
        "trust_policy_sha256": policy["trust_policy_sha256"],
        "catalogue_sha256": policy["catalogue_sha256"],
        "requirement_profile_id": policy["requirement_profile_id"],
        "requirement_profile_sha256": policy["requirement_profile_sha256"],
        "obligation_manifest_sha256": policy["obligation_manifest_sha256"],
        "verification_status": policy["verification_status"],
        "receiver_first_seen_at_unix_ms": policy["receiver_first_seen_at_unix_ms"],
        "authority_effective_from_unix_ms": policy["authority_effective_from_unix_ms"],
        "authority_effective_until_unix_ms": policy["authority_effective_until_unix_ms"],
        "allowed_exclusion_rule_refs": sorted(policy["allowed_exclusion_rule_refs"]),
        "rules": rules,
    })


def evaluate(fixture: dict[str, Any], spec: dict[str, Any]) -> tuple[str, set[str], dict[str, Any] | None, list[str]]:
    reasons: set[str] = set()
    context = fixture["decision_context"]
    catalogue = fixture["source_catalogue"]
    policy = fixture["binding_policy"]
    semantic = claim_semantic_sha(spec)
    expected_evidence_manifest = sha_json({
        "schema": "AeroRequiredEvidenceManifestV1",
        "canonicalization_profile": CANON,
        "evidence_refs": sorted(spec["required_evidence_classes"]),
    })
    if context["required_evidence_manifest_sha256"] != expected_evidence_manifest:
        return "REJECTED", {"RELATION_COMPILER_REQUIRED_EVIDENCE_MANIFEST_MISMATCH"}, None, []
    profile_digest = profile_sha()
    obligations = derive_obligations(spec)
    manifest_digest = obligation_manifest_sha(spec, semantic, profile_digest, obligations)
    context_digest = decision_context_sha(context)
    computed_catalogue = catalogue_sha(catalogue)
    computed_policy = policy_sha(policy)

    if (context["claim_id"] != spec["claim_id"]
            or context["subject_ref"] != spec["subject_ref"]
            or context["configuration_ref"] != spec["configuration_ref"]
            or context["operating_envelope_ref"] != spec["operating_envelope_ref"]
            or context["claim_specification_sha256"] != semantic
            or context["acquisition_time_earliest_unix_ms"] < spec["validity"]["effective_from_unix_ms"]
            or context["acquisition_time_latest_unix_ms"] >= spec["validity"]["effective_until_unix_ms"]
            or context["acquisition_time_earliest_unix_ms"] >= context["acquisition_time_latest_unix_ms"]):
        reasons.add("RELATION_COMPILER_DECISION_CONTEXT_SCOPE_MISMATCH")

    if (computed_catalogue != catalogue["catalogue_sha256"]
            or not catalogue["relation_definitions"]
            or len({x["relation_family_ref"] for x in catalogue["relation_definitions"]})
               != len(catalogue["relation_definitions"])):
        reasons.add("RELATION_COMPILER_SOURCE_CATALOGUE_MISMATCH")

    if (computed_policy != policy["policy_sha256"]
            or policy["schema"] != "AeroClaimRelationBindingPolicyV0_1"
            or policy["claim_id"] != spec["claim_id"]
            or policy["source_system_ref"] != catalogue["source_system_ref"]
            or policy["decision_context_sha256"] != context_digest
            or policy["trust_policy_sha256"] != context["trust_policy_sha256"]
            or policy["catalogue_sha256"] != computed_catalogue
            or policy["requirement_profile_id"] != PROFILE_ID
            or policy["requirement_profile_sha256"] != profile_digest
            or policy["obligation_manifest_sha256"] != manifest_digest):
        reasons.add("RELATION_COMPILER_POLICY_SCOPE_OR_COMMITMENT_MISMATCH")

    if policy["verification_status"] == "FAILED":
        reasons.add("RELATION_COMPILER_POLICY_RECEIPT_FAILED")
    if policy["verification_status"] == "UNVERIFIED":
        reasons.add("RELATION_COMPILER_POLICY_RECEIPT_UNVERIFIED")
    cutoff = context["as_known_at_unix_ms"]
    if (policy["receiver_first_seen_at_unix_ms"] > cutoff
            or not (policy["authority_effective_from_unix_ms"] <= cutoff
                    < policy["authority_effective_until_unix_ms"])):
        reasons.add("RELATION_COMPILER_POLICY_NOT_VALID_AT_CUTOFF")

    known_obligations = {item["obligation_id"]: item for item in obligations}
    known_relations = {item["relation_family_ref"]: item for item in catalogue["relation_definitions"]}
    allowed_exclusions = set(policy["allowed_exclusion_rule_refs"])
    pairs: set[tuple[str, str]] = set()
    counts: dict[str, int] = {}
    output_rows: list[dict[str, Any]] = []

    for rule in policy["rules"]:
        oid = rule["obligation_id"]
        family = rule["relation_family_ref"]
        obligation = known_obligations.get(oid)
        relation = known_relations.get(family)
        if obligation is None:
            reasons.add("RELATION_COMPILER_RULE_REFERENCES_UNKNOWN_OBLIGATION")
            continue
        if relation is None:
            reasons.add("RELATION_COMPILER_RULE_REFERENCES_UNKNOWN_RELATION")
            continue
        if (oid, family) in pairs:
            reasons.add("RELATION_COMPILER_DUPLICATE_BINDING_RULE")
        pairs.add((oid, family))
        if relation["source_system_ref"] != catalogue["source_system_ref"]:
            reasons.add("RELATION_COMPILER_RELATION_SOURCE_SYSTEM_MISMATCH")
        if any(x not in allowed_exclusions for x in rule["allowed_exclusion_rule_refs"]):
            reasons.add("RELATION_COMPILER_RULE_EXCLUSION_NOT_AUTHORIZED")
        projected = sorted(set(relation["required_projection_field_refs"])
                           | set(rule["additional_required_projection_field_refs"]))
        output_rows.append({
            "obligation_id": oid,
            "obligation_kind": obligation["kind"],
            "mandatory": obligation["mandatory"],
            "hard_gate": obligation["hard_gate"],
            "requirement_source_ref": obligation["requirement_source_ref"],
            "relation_family_ref": family,
            "required_projection_field_refs": projected,
            "allowed_exclusion_rule_refs": sorted(rule["allowed_exclusion_rule_refs"]),
        })
        counts[oid] = counts.get(oid, 0) + 1

    missing = sorted(item["obligation_id"] for item in obligations
                     if item["mandatory"] and counts.get(item["obligation_id"], 0) == 0)
    if missing:
        reasons.add("RELATION_COMPILER_MANDATORY_OBLIGATION_UNMAPPED")

    reject_markers = ("MISMATCH", "UNKNOWN_", "DUPLICATE", "INVALID", "FAILED", "SERIALIZATION", "NOT_AUTHORIZED")
    rejected = any(any(marker in reason for marker in reject_markers) for reason in reasons)
    unverified = (
        policy["verification_status"] == "UNVERIFIED"
        or "RELATION_COMPILER_POLICY_NOT_VALID_AT_CUTOFF" in reasons
    )
    incomplete = bool(missing)

    if rejected:
        disposition = "REJECTED"
    elif unverified:
        disposition = "UNVERIFIED"
    elif incomplete:
        disposition = "INCOMPLETE"
    else:
        disposition = "COMPILED"

    manifest = None
    if disposition in ("COMPILED", "UNVERIFIED"):
        output_rows.sort(key=lambda item: (item["obligation_id"], item["relation_family_ref"]))
        status = "UNVERIFIED" if unverified else policy["verification_status"]
        manifest = {
            "manifest_ref": f"manifest:relations:{spec['claim_id']}",
            "claim_id": spec["claim_id"],
            "subject_ref": spec["subject_ref"],
            "configuration_ref": spec["configuration_ref"],
            "window_start_unix_ms": context["acquisition_time_earliest_unix_ms"],
            "window_end_unix_ms": context["acquisition_time_latest_unix_ms"],
            "source_system_ref": catalogue["source_system_ref"],
            "decision_context_sha256": context_digest,
            "catalogue_sha256": computed_catalogue,
            "derived_from_obligation_manifest_sha256": manifest_digest,
            "derivation_profile_sha256": computed_policy,
            "verification_status": status,
            "receiver_first_seen_at_unix_ms": policy["receiver_first_seen_at_unix_ms"],
            "authority_effective_from_unix_ms": policy["authority_effective_from_unix_ms"],
            "authority_effective_until_unix_ms": policy["authority_effective_until_unix_ms"],
            "obligations": output_rows,
        }
        manifest_commitment = {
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
            "obligations": manifest["obligations"],
        }
        manifest["manifest_sha256"] = sha_json(manifest_commitment)
    return disposition, reasons, manifest, missing


def main() -> int:
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    claim_schema = json.loads(CLAIM_SCHEMA.read_text(encoding="utf-8"))
    claim_path = ROOT / fixture["claim_specification_ref"]
    spec = json.loads(claim_path.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    Draft202012Validator.check_schema(claim_schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    errors = sorted(validator.iter_errors(fixture), key=lambda e: (list(map(str, e.absolute_path)), e.message))
    claim_errors = list(Draft202012Validator(claim_schema, format_checker=FormatChecker()).iter_errors(spec))
    if errors or claim_errors:
        for error in errors + claim_errors:
            print(f"SCHEMA FAIL /{'/'.join(map(str, error.absolute_path))}: {error.message}")
        return 1

    disposition, reasons, manifest, missing = evaluate(fixture, spec)
    if disposition != "COMPILED" or reasons or missing or manifest is None:
        raise SystemExit(f"FAIL: baseline compiler result {disposition}: {sorted(reasons)} {missing}")
    if profile_sha() != fixture["expected_profile_sha256"]:
        raise SystemExit("FAIL: independent claim requirement profile commitment mismatch")
    if manifest["derived_from_obligation_manifest_sha256"] != fixture["expected_obligation_manifest_sha256"]:
        raise SystemExit("FAIL: independent claim obligation manifest commitment mismatch")
    if manifest["manifest_sha256"] != fixture["expected_relation_manifest_sha256"]:
        raise SystemExit(
            "FAIL: compiled relation manifest differs from frozen output: "
            f"actual={manifest['manifest_sha256']} "
            f"expected={fixture['expected_relation_manifest_sha256']}"
        )
    if len(derive_obligations(spec)) != fixture["expected_obligation_count"]:
        raise SystemExit("FAIL: derived obligation count differs")
    if sum(1 for item in derive_obligations(spec) if item["mandatory"]) != fixture["expected_mandatory_obligation_count"]:
        raise SystemExit("FAIL: mandatory obligation count differs")
    if len(fixture["binding_policy"]["rules"]) != fixture["expected_relation_rule_count"]:
        raise SystemExit("FAIL: relation binding rule count differs")
    if not all(item["hard_gate"] for item in manifest["obligations"] if item["mandatory"]):
        raise SystemExit("FAIL: mandatory obligation was not preserved as a hard gate")

    mutations: list[tuple[str, dict[str, Any], str]] = []

    case = copy.deepcopy(fixture)
    case["binding_policy"]["rules"] = [
        x for x in case["binding_policy"]["rules"] if x["obligation_id"] != "producer-authority"
    ]
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("missing mandatory mapping after owner recommit", case, "INCOMPLETE"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["rules"][0]["obligation_id"] = "obligation:not-derived"
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("unknown obligation mapping", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["rules"][0]["relation_family_ref"] = "relation:not-in-catalogue"
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("unknown source relation", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["rules"].append(copy.deepcopy(case["binding_policy"]["rules"][0]))
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("duplicate obligation relation binding", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["receiver_first_seen_at_unix_ms"] = case["decision_context"]["as_known_at_unix_ms"] + 1
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("late policy receipt", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["authority_effective_until_unix_ms"] = case["decision_context"]["as_known_at_unix_ms"]
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("policy expired at historical cutoff", case, "UNVERIFIED"))

    case = copy.deepcopy(fixture)
    case["decision_context"]["required_evidence_manifest_sha256"] = "0" * 64
    case["binding_policy"]["decision_context_sha256"] = decision_context_sha(case["decision_context"])
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("required-evidence manifest not derived from claim", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["catalogue_sha256"] = "f" * 64
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("wrong catalogue binding", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["trust_policy_sha256"] = "e" * 64
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("wrong trust policy snapshot", case, "REJECTED"))

    case = copy.deepcopy(fixture)
    case["binding_policy"]["rules"][0]["allowed_exclusion_rule_refs"] = ["rule:unapproved"]
    case["binding_policy"]["policy_sha256"] = policy_sha(case["binding_policy"])
    mutations.append(("unapproved exclusion mapping", case, "REJECTED"))

    for name, mutant, expected in mutations:
        actual, reasons, _, _ = evaluate(mutant, spec)
        if actual != expected or not reasons:
            raise SystemExit(f"FAIL: {name} expected {expected}; got {actual}: {sorted(reasons)}")

    # A caller cannot inject a mandatory/hard-gate downgrade into a mapping rule.
    downgrade = copy.deepcopy(fixture)
    downgrade["binding_policy"]["rules"][0]["mandatory"] = False
    downgrade["binding_policy"]["rules"][0]["hard_gate"] = False
    downgrade_errors = list(validator.iter_errors(downgrade))
    if not downgrade_errors:
        raise SystemExit("FAIL: schema accepted caller-controlled mandatory/hard-gate flags")

    # Set-like catalogue and policy ordering must not change the commitments.
    permuted = copy.deepcopy(fixture)
    permuted["source_catalogue"]["relation_definitions"].reverse()
    for relation in permuted["source_catalogue"]["relation_definitions"]:
        relation["required_projection_field_refs"].reverse()
    permuted["source_catalogue"]["catalogue_sha256"] = catalogue_sha(permuted["source_catalogue"])
    permuted["binding_policy"]["catalogue_sha256"] = permuted["source_catalogue"]["catalogue_sha256"]
    permuted["binding_policy"]["rules"].reverse()
    permuted["binding_policy"]["policy_sha256"] = policy_sha(permuted["binding_policy"])
    actual, reasons, permuted_manifest, _ = evaluate(permuted, spec)
    if actual != "COMPILED" or reasons or permuted_manifest is None:
        raise SystemExit(f"FAIL: canonical permutation changed result: {actual} {sorted(reasons)}")
    if permuted_manifest["manifest_sha256"] != manifest["manifest_sha256"]:
        raise SystemExit("FAIL: policy/catalogue permutation changed compiled manifest")

    print("PASS: claim specification schema and independent registered obligation derivation")
    print("PASS: source catalogue, context, policy and required-relation manifest commitments")
    print(f"PASS: {len(mutations)} fail-closed compiler mutations and caller downgrade rejection")
    print("PASS: catalogue and policy ordering invariance")
    print("LIMIT: mapping is bounded to the approved registered profile, source catalogue and verified policy; it does not prove real-world catalogue completeness or physical truth")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
