#!/usr/bin/env python3
"""CI-only contract oracle for the AERO claim-obligation census v0.1.

The fixture is synthetic and is not captured output from a Rust run. This
validator independently derives the registered obligation universe and
checks census coverage semantics and the strict authority ceiling.
"""
from __future__ import annotations

import copy
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker
import validate_claim_obligation_evidence_binding as evidence_oracle

ROOT = Path(__file__).resolve().parents[2]
AVIATION = ROOT / "docs" / "research" / "aviation"
SCHEMA_PATH = AVIATION / "schemas" / "aero_claim_obligation_census_v0_1.schema.json"
EXAMPLE_PATH = AVIATION / "examples" / "aero_claim_obligation_census_v0_1.json"
UPSTREAM_PATH = AVIATION / "examples" / "aero_claim_obligation_evidence_binding_v0_1.json"


def expected_adapter(obligation: dict[str, Any]) -> str:
    obligation_id = obligation["obligation_id"]
    kind = obligation["kind"]
    if kind == "EVIDENCE_INTEGRITY":
        return "claim_obligation_evidence_binding"
    if kind == "MODEL_APPLICABILITY":
        return "claim_model_applicability"
    if kind == "MODEL_CREDIBILITY":
        return (
            "claim_model_uncertainty"
            if obligation_id == "model-uncertainty"
            else "claim_model_metric_strata"
        )
    if kind in {
        "CLAIM_IDENTITY", "SEMANTIC_VALIDITY", "PRODUCER_AUTHORITY",
        "DEPENDENCY_OBSERVATION", "TEMPORAL_KNOWLEDGE",
    }:
        return "claim_authority_observer_temporal"
    if kind == "DEFEATER_RESOLUTION":
        return "claim_defeater_resolution"
    return "unassigned"


def validate_census(
    census: dict[str, Any],
    specification: dict[str, Any],
    context: dict[str, Any],
) -> list[str]:
    errors: list[str] = []
    semantic_sha = evidence_oracle.semantic_sha256(specification)
    context_sha = evidence_oracle.decision_context_sha256(context)
    profile_sha = evidence_oracle.requirement_profile_sha256()
    obligations = evidence_oracle.derive_obligations(specification)
    obligation_sha = evidence_oracle.obligation_manifest_sha256(
        specification, semantic_sha, profile_sha, obligations
    )

    expected_by_id = {item["obligation_id"]: item for item in obligations}
    actual_rows = census["rows"]
    actual_ids = [item["obligation_id"] for item in actual_rows]
    if len(actual_ids) != len(set(actual_ids)):
        errors.append("duplicate obligation coverage row")
    if set(actual_ids) != set(expected_by_id):
        errors.append("census does not contain the exact derived obligation universe")

    if (
        census["claim_id"] != specification["claim_id"]
        or census["subject_ref"] != specification["subject_ref"]
        or census["configuration_ref"] != specification["configuration_ref"]
        or census["decision_context_sha256"] != context_sha
        or census["claim_specification_semantic_sha256"] != semantic_sha
        or census["obligation_profile_sha256"] != profile_sha
        or census["obligation_manifest_sha256"] != obligation_sha
    ):
        errors.append("census claim/context/profile commitment mismatch")

    for row in actual_rows:
        expected = expected_by_id.get(row["obligation_id"])
        if expected is None:
            continue
        if (
            row["kind"] != expected["kind"]
            or row["mandatory"] != expected["mandatory"]
            or row["hard_gate"] != expected["hard_gate"]
            or row["requirement_source_ref"] != expected["requirement_source_ref"]
            or row["scoped_subject_ref"] != expected["scoped_subject_ref"]
        ):
            errors.append(f"derived obligation semantics changed: {row['obligation_id']}")
        if row["contributing_adapters"] != [expected_adapter(expected)]:
            errors.append(f"wrong adapter contribution for {row['obligation_id']}")
        if row["contribution_count"] != len(row["contributing_adapters"]):
            errors.append(f"contribution count mismatch for {row['obligation_id']}")
        if expected["kind"] == "DEFEATER_RESOLUTION":
            if expected["mandatory"] or expected["hard_gate"]:
                errors.append(f"registered defeater severity changed: {row['obligation_id']}")
            if row["disposition"] != "ADVISORY_ONLY":
                errors.append(f"advisory defeater entered mandatory aggregation: {row['obligation_id']}")
            if row["advisory_defeater_disposition"] != "ALL_REVIEWED":
                errors.append(f"synthetic defeater fixture is not all-reviewed: {row['obligation_id']}")
        elif row["disposition"] != "BOUND":
            errors.append(f"mandatory synthetic fixture row is not BOUND: {row['obligation_id']}")

    mandatory = [item for item in obligations if item["mandatory"]]
    if any(expected_by_id[item["obligation_id"]]["mandatory"] is False for item in mandatory):
        errors.append("mandatory obligation derivation inconsistent")
    if census["unassessed_mandatory_obligation_ids"]:
        errors.append("synthetic positive fixture has unassessed mandatory obligations")
    if census["open_advisory_defeater_ids"]:
        errors.append("synthetic positive fixture has open advisory defeaters")
    if census["disposition"] != "MANDATORY_OBLIGATIONS_BOUND":
        errors.append("synthetic positive fixture does not report mandatory coverage")
    if not census["all_derived_obligations_accounted_for"]:
        errors.append("synthetic positive fixture does not account for the whole profile")
    if not census["mandatory_obligation_coverage_complete"]:
        errors.append("mandatory coverage flag is false")
    if (
        census["evidence_adapter_disposition"] != "BOUND"
        or census["model_adapter_disposition"] != "BOUND"
        or census["advisory_adapter_disposition"] != "ALL_REVIEWED"
    ):
        errors.append("adapter-level dispositions differ from fixture rows")

    hard_ceiling = [
        "claim_gate_parity_verified",
        "complete_claim_assurance_state",
        "assurance_state_mutated",
        "physical_truth_established",
        "engineering_acceptance_granted",
        "physical_work_authorized",
    ]
    if any(census[field] for field in hard_ceiling):
        errors.append("census exceeded its read-only/no-authority ceiling")
    return errors


def main() -> int:
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    census = json.loads(EXAMPLE_PATH.read_text(encoding="utf-8"))
    upstream = json.loads(UPSTREAM_PATH.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    schema_errors = sorted(
        validator.iter_errors(census),
        key=lambda error: (list(map(str, error.absolute_path)), error.message),
    )
    if schema_errors:
        for error in schema_errors:
            print(f"SCHEMA FAIL /{'/'.join(map(str, error.absolute_path))}: {error.message}")
        return 1

    errors = validate_census(census, upstream["claim_specification"], upstream["decision_context"])
    if errors:
        for error in errors:
            print(f"CONTRACT FAIL: {error}")
        return 1

    missing = copy.deepcopy(census)
    missing["rows"].pop()
    if not validate_census(missing, upstream["claim_specification"], upstream["decision_context"]):
        raise SystemExit("FAIL: an omitted derived obligation escaped census validation")

    wrong_scope = copy.deepcopy(census)
    wrong_scope["rows"][0]["scoped_subject_ref"] = "subject:unrelated"
    if not validate_census(wrong_scope, upstream["claim_specification"], upstream["decision_context"]):
        raise SystemExit("FAIL: altered obligation scope escaped census validation")

    wrong_adapter = copy.deepcopy(census)
    wrong_adapter["rows"][0]["contributing_adapters"] = ["unapproved_adapter"]
    if not validate_census(wrong_adapter, upstream["claim_specification"], upstream["decision_context"]):
        raise SystemExit("FAIL: substituted source adapter escaped census validation")

    promoted_defeater = copy.deepcopy(census)
    defeater = next(row for row in promoted_defeater["rows"] if row["kind"] == "DEFEATER_RESOLUTION")
    defeater["disposition"] = "BOUND"
    if not validate_census(promoted_defeater, upstream["claim_specification"], upstream["decision_context"]):
        raise SystemExit("FAIL: advisory defeater was allowed into mandatory BOUND rows")

    false_authority = copy.deepcopy(census)
    false_authority["complete_claim_assurance_state"] = True
    if not validate_census(false_authority, upstream["claim_specification"], upstream["decision_context"]):
        raise SystemExit("FAIL: census authority ceiling mutation escaped validation")

    false_parity = copy.deepcopy(census)
    false_parity["claim_gate_parity_verified"] = True
    if not validate_census(false_parity, upstream["claim_specification"], upstream["decision_context"]):
        raise SystemExit("FAIL: census claimed ClaimGate parity without differential evidence")

    print(
        "PASS: AERO census schema, exact derived obligation universe, adapter provenance, "
        "advisory-defeater separation and 6 omission/scope/authority mutation controls."
    )
    print(
        "NOTE: synthetic contract fixture, not captured Rust output. The census is read-only, "
        "does not replace ClaimGate and provides no physical or engineering authority."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
