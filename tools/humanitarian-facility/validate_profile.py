#!/usr/bin/env python3
"""Fail-closed T0 validator for the FieldWorks humanitarian facility profile.

This validates profile structure and claim boundaries only. It does not run
power, water, sanitation, cold-chain, cascade, or operational-control models.
"""
# SPDX-License-Identifier: AGPL-3.0-or-later

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[2]
SCHEMA = ROOT / "docs/research/schemas/humanitarian_facility_service_profile_v0.1.schema.json"


class DuplicateKeyError(ValueError):
    pass


def _unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    out: dict[str, Any] = {}
    for key, value in pairs:
        if key in out:
            raise DuplicateKeyError(f"duplicate JSON key: {key}")
        out[key] = value
    return out


def load_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=_unique_object)


def _dependency_cycles(services: list[dict[str, Any]]) -> list[list[str]]:
    graph = {s["service_id"]: list(s["depends_on_service_ids"]) for s in services}
    visiting: set[str] = set()
    visited: set[str] = set()
    cycles: list[list[str]] = []
    stack: list[str] = []

    def visit(node: str) -> None:
        if node in visiting:
            start = stack.index(node)
            cycles.append(stack[start:] + [node])
            return
        if node in visited:
            return
        visiting.add(node)
        stack.append(node)
        for parent in graph.get(node, []):
            if parent in graph:
                visit(parent)
        stack.pop()
        visiting.remove(node)
        visited.add(node)

    for node in graph:
        visit(node)
    return cycles


def validate_profile(profile: Any, schema: dict[str, Any]) -> dict[str, Any]:
    """Validate T0 profile input without allowing malformed JSON shapes to crash evaluation."""
    errors: list[str] = []
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    for err in sorted(validator.iter_errors(profile), key=lambda e: list(e.absolute_path)):
        path = "/" + "/".join(str(p) for p in err.absolute_path)
        errors.append(f"schema{path}: {err.message}")

    if not isinstance(profile, dict):
        errors.append("semantic: profile root must be an object")
        return {
            "profile_id": None,
            "schema_valid": not any(e.startswith("schema") for e in errors),
            "semantic_valid": False,
            "valid": False,
            "errors": errors,
            "owner_output_references_present": False,
            "composition_disposition": "INCOMPLETE_NEEDS_OWNER_OUTPUTS_OR_CORRECTION",
            "service_dispositions": {},
            "deployment_authorized": False,
            "physical_work_authorized": False,
            "claim_ceiling": "SYNTHETIC_PROFILE_STRUCTURE_ONLY",
        }

    raw_services = profile.get("services", [])
    if not isinstance(raw_services, list):
        errors.append("semantic: services must be an array")
        raw_services = []
    services = [item for item in raw_services if isinstance(item, dict)]

    raw_bindings = profile.get("owner_bindings", [])
    if not isinstance(raw_bindings, list):
        errors.append("semantic: owner_bindings must be an array")
        raw_bindings = []
    owner_bindings = [item for item in raw_bindings if isinstance(item, dict)]

    ids = [s.get("service_id") for s in services if isinstance(s.get("service_id"), str)]
    if len(ids) != len(set(ids)):
        errors.append("semantic: service_id values must be unique")
    service_ids = set(ids)

    owner_binding_ids = [
        item.get("owner_id")
        for item in owner_bindings
        if isinstance(item.get("owner_id"), str)
    ]
    owner_ids = set(owner_binding_ids)
    if len(owner_binding_ids) != len(owner_ids):
        errors.append("semantic: owner_id values must be unique")

    for binding in owner_bindings:
        state = binding.get("binding_state")
        receipt = binding.get("output_receipt_ref")
        owner_id = binding.get("owner_id", "<unknown>")
        if state == "OUTPUT_RECEIPT_ATTACHED" and not receipt:
            errors.append(f"semantic: owner {owner_id} claims output receipt without a reference")
        if state != "OUTPUT_RECEIPT_ATTACHED" and receipt:
            errors.append(f"semantic: owner {owner_id} supplies an output receipt while binding_state is {state}")
        if profile.get("evidence_class") == "SYNTHETIC_FIXTURE":
            if state != "REFERENCE_ONLY":
                errors.append(f"semantic: T0 synthetic profile owner {owner_id} must remain REFERENCE_ONLY")
            if binding.get("output_contract_revision") or receipt:
                errors.append(f"semantic: T0 synthetic profile cannot pin or attach owner outputs for {owner_id}")

    for service in services:
        raw_sid = service.get("service_id", "<unknown>")
        sid = raw_sid if isinstance(raw_sid, str) else "<unknown>"
        owner_id = service.get("owner_id")
        if not isinstance(owner_id, str) or owner_id not in owner_ids:
            errors.append(f"semantic: service {sid} references an undeclared owner_id")

        dependencies = service.get("depends_on_service_ids", [])
        if isinstance(dependencies, list):
            for dep in dependencies:
                if isinstance(dep, str) and dep not in service_ids:
                    errors.append(f"semantic: service {sid} references missing dependency {dep}")

        floor = service.get("service_floor", {})
        if isinstance(floor, dict):
            source = floor.get("threshold_source")
            target = floor.get("target_value")
            if source == "NOT_SET" and target is not None:
                errors.append(f"semantic: service {sid} supplies a target while threshold_source is NOT_SET")
            if source != "NOT_SET" and target is None:
                errors.append(f"semantic: service {sid} omits target_value for a declared threshold source")

        service_type = service.get("service_type")
        if isinstance(service_type, str) and service_type in {"POTABLE_WATER", "NONPOTABLE_WATER"}:
            qa = service.get("quality_admission")
            quality_owner_id = service.get("quality_owner_id")
            if not isinstance(quality_owner_id, str) or quality_owner_id not in owner_ids:
                errors.append(f"semantic: water service {sid} references an undeclared quality_owner_id")
            if not isinstance(qa, dict):
                errors.append(f"semantic: water service {sid} must declare use-specific quality_admission")
            else:
                declared_use_ref = service.get("intended_use_ref")
                if not declared_use_ref or qa.get("intended_use_ref") != declared_use_ref:
                    errors.append(f"semantic: water service {sid} quality assessment intended-use reference must exactly match the service intended_use_ref")
                intended_uses = service.get("intended_use", [])
                if service_type == "POTABLE_WATER" and (
                    not isinstance(intended_uses, list) or "drinking" not in intended_uses
                ):
                    errors.append(f"semantic: potable service {sid} must explicitly include intended_use=drinking")
                if qa.get("disposition") == "ADMITTED_FOR_DECLARED_USE":
                    required = (qa.get("assessment_ref"), qa.get("standard_profile_ref"), qa.get("intended_use_ref"))
                    if not all(required):
                        errors.append(f"semantic: water service {sid} claims admitted quality without all exact references")
                    binding = next(
                        (b for b in owner_bindings if b.get("owner_id") == quality_owner_id),
                        None,
                    )
                    if not binding or binding.get("binding_state") != "OUTPUT_RECEIPT_ATTACHED":
                        errors.append(f"semantic: water service {sid} cannot claim admitted quality without an attached owner receipt")
                    elif (
                        binding.get("output_receipt_ref") != qa.get("assessment_ref")
                        or not binding.get("output_contract_revision")
                    ):
                        errors.append(f"semantic: water service {sid} quality assessment is not bound to the exact owner receipt and contract revision")
                    if service.get("evidence_state") not in ("OBSERVED", "INDEPENDENTLY_VERIFIED"):
                        errors.append(f"semantic: water service {sid} cannot claim admitted quality from non-observed evidence")

    cycle_services = [
        s for s in services
        if isinstance(s.get("service_id"), str)
        and isinstance(s.get("depends_on_service_ids", []), list)
        and all(isinstance(dep, str) for dep in s.get("depends_on_service_ids", []))
    ]
    cycles = _dependency_cycles(cycle_services) if cycle_services else []
    for cycle in cycles:
        errors.append("semantic: service dependency cycle: " + " -> ".join(cycle))

    if profile.get("evidence_class") != "SYNTHETIC_FIXTURE":
        errors.append("semantic: T0 schema accepts SYNTHETIC_FIXTURE evidence_class only")
    if profile.get("evidence_class") == "SYNTHETIC_FIXTURE":
        for service in services:
            evidence_state = service.get("evidence_state")
            if isinstance(evidence_state, str) and evidence_state in {"OBSERVED", "INDEPENDENTLY_VERIFIED"}:
                errors.append(
                    f"semantic: synthetic profile cannot promote service {service.get('service_id')} to measured/independently verified"
                )
            service_type = service.get("service_type")
            if isinstance(service_type, str) and service_type in {"POTABLE_WATER", "NONPOTABLE_WATER"}:
                qa = service.get("quality_admission")
                if isinstance(qa, dict) and qa.get("disposition") == "ADMITTED_FOR_DECLARED_USE":
                    errors.append(f"semantic: T0 synthetic profile cannot assert use-quality admission for service {service.get('service_id')}")

    if profile.get("deployment_authorized") is not False:
        errors.append("semantic: T0 profile must never authorize deployment or physical work")
    if profile.get("claim_ceiling") != "SYNTHETIC_PROFILE_STRUCTURE_ONLY":
        errors.append("semantic: T0 fixture claim ceiling must remain SYNTHETIC_PROFILE_STRUCTURE_ONLY")

    service_dispositions: dict[str, str] = {}
    for service in services:
        raw_sid = service.get("service_id", "<unknown>")
        sid = raw_sid if isinstance(raw_sid, str) else "<unknown>"
        service_type = service.get("service_type")
        if isinstance(service_type, str) and service_type in {"POTABLE_WATER", "NONPOTABLE_WATER"}:
            qa = service.get("quality_admission")
            if not isinstance(qa, dict) or qa.get("disposition") != "ADMITTED_FOR_DECLARED_USE":
                service_dispositions[sid] = "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN"
                continue
        if service_type == "COLD_CHAIN" and not service.get("qualified_envelope_ref"):
            service_dispositions[sid] = "NOT_ASSESSED_QUALIFIED_ENVELOPE_MISSING"
        elif service.get("evidence_state") == "UNKNOWN":
            service_dispositions[sid] = "UNKNOWN_NO_CREDIT"
        elif service.get("evidence_state") == "DECLARED":
            service_dispositions[sid] = "DECLARED_NOT_MEASURED"
        elif service.get("evidence_state") == "SIMULATED":
            service_dispositions[sid] = "SIMULATED_NOT_PHYSICAL"
        elif service.get("evidence_state") == "OBSERVED":
            service_dispositions[sid] = "OBSERVED_NOT_INDEPENDENTLY_VERIFIED"
        elif service.get("evidence_state") == "INDEPENDENTLY_VERIFIED":
            service_dispositions[sid] = "INDEPENDENTLY_VERIFIED_REQUIRES_OWNER_REVIEW"
        else:
            service_dispositions[sid] = "INVALID_OR_UNKNOWN_NO_CREDIT"

    output_references_present = bool(owner_bindings) and all(
        b.get("binding_state") == "OUTPUT_RECEIPT_ATTACHED" and b.get("output_receipt_ref")
        for b in owner_bindings
    )
    return {
        "profile_id": profile.get("profile_id"),
        "schema_valid": not any(e.startswith("schema") for e in errors),
        "semantic_valid": not any(e.startswith("semantic") for e in errors),
        "valid": not errors,
        "errors": errors,
        "owner_output_references_present": bool(output_references_present),
        "composition_disposition": "OWNER_OUTPUT_REFERENCES_PRESENT_REQUIRES_VERIFICATION" if (not errors and output_references_present) else "INCOMPLETE_NEEDS_OWNER_OUTPUTS_OR_CORRECTION",
        "service_dispositions": service_dispositions,
        "deployment_authorized": False,
        "physical_work_authorized": False,
        "claim_ceiling": "SYNTHETIC_PROFILE_STRUCTURE_ONLY",
    }

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", type=Path, help="facility service profile JSON")
    parser.add_argument("--schema", type=Path, default=SCHEMA)
    args = parser.parse_args()
    try:
        profile = load_json(args.profile)
        schema = load_json(args.schema)
        result = validate_profile(profile, schema)
    except (OSError, json.JSONDecodeError, DuplicateKeyError, ValueError) as exc:
        print(json.dumps({"valid": False, "errors": [str(exc)], "deployment_authorized": False}, indent=2))
        return 2
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if result["valid"] else 1


if __name__ == "__main__":
    sys.exit(main())
