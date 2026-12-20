#!/usr/bin/env python3
"""Fail-closed T0 validator for the health cold-chain service adapter.

This validates a synthetic evidence-binding profile only. It does not evaluate
refrigeration physics, temperature exposure, vaccine usability, or clinical
stock disposition. Exact instrument/sample evidence remains owned by Mycelix.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[2]
SCHEMA = ROOT / "docs/research/schemas/health_cold_chain_service_adapter_v0.1.schema.json"
FIXTURE = ROOT / "docs/research/fixtures/health_cold_chain_adapter_t0_synthetic_v0.1.json"

EXPECTED_OWNERS = {
    "mycelix-instrument-passport": "https://github.com/Luminous-Dynamics/mycelix/issues/6034",
    "mycelix-cold-chain-measurand": "https://github.com/Luminous-Dynamics/mycelix/issues/7126",
    "mycelix-condition-applicability": "https://github.com/Luminous-Dynamics/mycelix/issues/6065",
    "mycelix-stream-timebase": "https://github.com/Luminous-Dynamics/mycelix/issues/6054",
    "mycelix-uncertainty": "https://github.com/Luminous-Dynamics/mycelix/issues/6048",
    "mycelix-metrology-invalidation": "https://github.com/Luminous-Dynamics/mycelix/issues/6042",
    "symtropy-power-system-resilience": "https://github.com/Luminous-Dynamics/symtropy/issues/3418",
    "symtropy-service-cascade": "https://github.com/Luminous-Dynamics/symtropy/issues/3894",
}

EXPECTED_OWNER_SCHEMA_URIS = {
    "mycelix-instrument-passport": "https://github.com/Luminous-Dynamics/mycelix/blob/research/build-metrology-passport-v0.1/docs/metrology/BUILDING_INSTRUMENT_PASSPORT_SCHEMA_V0_1.json",
    "mycelix-cold-chain-measurand": None,
    "mycelix-condition-applicability": None,
    "mycelix-stream-timebase": None,
    "mycelix-uncertainty": None,
    "mycelix-metrology-invalidation": None,
    "symtropy-power-system-resilience": None,
    "symtropy-service-cascade": None,
}
EXPECTED_EXTERNAL_REFERENCES = {
    "WHO-IMD-PQS-E003": "https://extranet.who.int/prequal/immunization-devices/e003-refrigerators-and-freezers",
    "WHO-IMD-PQS-E006": "https://extranet.who.int/prequal/immunization-devices/e006-temperature-monitoring-devices",
}

MISSING_EVIDENCE_DIMENSIONS = [
    "EXACT_PROGRAMME_AND_PRODUCT_USE_PROFILE",
    "COMPETENT_IMMUNIZATION_AUTHORITY_AND_EXCURSION_POLICY",
    "EXACT_INSTALLED_APPLIANCE_IDENTITY_AND_PQS_PRODUCT_RECORD",
    "COMMISSIONING_AND_CONFIGURATION_MATCHED_TEMPERATURE_MAPPING",
    "ADMITTED_COLD_CHAIN_SPECIFIC_MEASURAND",
    "E006_MONITORING_DEVICE_IDENTITY_AND_PROFILE",
    "MYCELIX_INSTRUMENT_CALIBRATION_INSTALLATION_AND_SAMPLE_RECEIPTS",
    "STREAM_TIMEBASE_COVERAGE_AND_SEQUENCE_RECEIPT",
    "SAMPLE_BOUND_CONDITION_APPLICABILITY",
    "PURPOSE_FIT_MEASUREMENT_UNCERTAINTY",
    "APPLIANCE_SPECIFIC_THERMAL_AND_HOLDOVER_ENVELOPE",
    "OWNER_NATIVE_ELECTRICAL_TRACE",
    "CURRENTNESS_AND_TARGETED_INVALIDATION_RECEIPT",
    "COMPETENT_STOCK_DISPOSITION_AUTHORITY",
]


class DuplicateKeyError(ValueError):
    """Raised when a JSON object repeats a member name."""


def _unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise DuplicateKeyError(f"duplicate JSON object member: {key}")
        result[key] = value
    return result


def _reject_constant(value: str) -> None:
    raise ValueError(f"non-finite JSON numeric constant is not permitted: {value}")


def load_json(path: Path) -> Any:
    return json.loads(
        path.read_text(encoding="utf-8"),
        object_pairs_hook=_unique_object,
        parse_constant=_reject_constant,
    )


def _receipt(profile_id: Any, errors: list[str], schema_valid: bool) -> dict[str, Any]:
    return {
        "profile_id": profile_id,
        "schema_valid": schema_valid,
        "semantic_valid": False,
        "valid": False,
        "errors": errors,
        "service_disposition": "NOT_ASSESSABLE_T0_SYNTHETIC_ONLY",
        "service_credit": "NO_CREDIT_NOT_ASSESSABLE",
        "missing_evidence_dimensions": MISSING_EVIDENCE_DIMENSIONS,
        "owner_outputs_attached": False,
        "deployment_authorized": False,
        "physical_work_authorized": False,
        "clinical_decision_authorized": False,
        "stock_release_authorized": False,
        "claim_ceiling": "SYNTHETIC_ADAPTER_CONFORMANCE_ONLY",
    }


def validate_profile(profile: Any, schema: dict[str, Any]) -> dict[str, Any]:
    """Validate T0 structure and exact owner binding without granting service credit."""
    errors: list[str] = []
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    for err in sorted(validator.iter_errors(profile), key=lambda e: list(e.absolute_path)):
        path = "/" + "/".join(str(part) for part in err.absolute_path)
        errors.append(f"schema{path}: {err.message}")

    if not isinstance(profile, dict):
        errors.append("semantic: profile root must be an object")
        return _receipt(None, errors, False)

    raw_bindings = profile.get("evidence_bindings", [])
    if not isinstance(raw_bindings, list):
        errors.append("semantic: evidence_bindings must be an array")
        raw_bindings = []
    bindings = [item for item in raw_bindings if isinstance(item, dict)]
    owner_ids = [
        item.get("owner_id") for item in bindings
        if isinstance(item.get("owner_id"), str)
    ]

    if len(owner_ids) != len(set(owner_ids)):
        errors.append("semantic: duplicate evidence owner_id")
    observed = set(owner_ids)
    expected = set(EXPECTED_OWNERS)
    if observed != expected:
        errors.append(
            "semantic: owner set mismatch; "
            f"missing={sorted(expected - observed)} unknown={sorted(observed - expected)}"
        )

    for binding in bindings:
        owner_id = binding.get("owner_id", "<unknown>")
        if owner_id in EXPECTED_OWNERS and binding.get("work_item_ref") != EXPECTED_OWNERS[owner_id]:
            errors.append(f"semantic: incorrect owner work_item_ref for {owner_id}")
        if owner_id in EXPECTED_OWNER_SCHEMA_URIS and binding.get("schema_uri") != EXPECTED_OWNER_SCHEMA_URIS[owner_id]:
            errors.append(f"semantic: incorrect owner schema_uri for {owner_id}")
        if binding.get("binding_state") != "REFERENCE_ONLY":
            errors.append(f"semantic: T0 owner {owner_id} must remain REFERENCE_ONLY")
        for field in ("contract_revision", "output_receipt_ref", "content_digest"):
            if binding.get(field) is not None:
                errors.append(f"semantic: T0 owner {owner_id} cannot populate {field}")

    if profile.get("evidence_class") != "SYNTHETIC_FIXTURE":
        errors.append("semantic: T0 evidence_class must remain SYNTHETIC_FIXTURE")

    raw_external = profile.get("external_references", [])
    if not isinstance(raw_external, list):
        errors.append("semantic: external_references must be an array")
        raw_external = []
    external = [item for item in raw_external if isinstance(item, dict)]
    external_ids = [
        item.get("reference_id") for item in external
        if isinstance(item.get("reference_id"), str)
    ]
    if len(external_ids) != len(set(external_ids)):
        errors.append("semantic: duplicate external reference_id")
    if set(external_ids) != set(EXPECTED_EXTERNAL_REFERENCES):
        errors.append(
            "semantic: external reference set mismatch; "
            f"expected={sorted(EXPECTED_EXTERNAL_REFERENCES)} observed={sorted(external_ids)}"
        )
    for item in external:
        reference_id = item.get("reference_id")
        if reference_id in EXPECTED_EXTERNAL_REFERENCES and item.get("url") != EXPECTED_EXTERNAL_REFERENCES[reference_id]:
            errors.append(f"semantic: incorrect canonical URL for {reference_id}")
        if item.get("binding_state") != "REFERENCE_ONLY" or item.get("product_or_site_evidence") is not False:
            errors.append(f"semantic: external reference {reference_id} cannot establish product or site evidence")

    monitoring = profile.get("monitoring")
    if isinstance(monitoring, dict):
        channel = monitoring.get("measurement_channel")
        if isinstance(channel, dict):
            if channel.get("owner_id") != "mycelix-cold-chain-measurand":
                errors.append("semantic: cold-chain measurand must remain with Mycelix channel owner")
            if channel.get("channel_profile_id") is not None:
                errors.append("semantic: no cold-chain-specific channel has been admitted yet")
            if channel.get("binding_state") != "PROPOSED_NOT_ADMITTED":
                errors.append("semantic: cold-chain channel proposal cannot be promoted in T0")

    power = profile.get("power_dependency")
    if isinstance(power, dict):
        if power.get("thermal_failure_inferred") is not False:
            errors.append("semantic: power interruption cannot directly imply thermal service failure")
        if power.get("interruption_semantics") != "DEPENDENCY_EVENT_ONLY":
            errors.append("semantic: power interruption must remain a dependency event only")

    service = profile.get("service_claim")
    if isinstance(service, dict):
        if service.get("status") != "NOT_ASSESSABLE":
            errors.append("semantic: T0 adapter cannot promote a cold-chain service claim")
        if service.get("stock_disposition") != "NOT_AUTHORIZED":
            errors.append("semantic: T0 adapter cannot decide stock disposition")

    schema_valid = not any(error.startswith("schema") for error in errors)
    valid = not errors
    return {
        "profile_id": profile.get("profile_id"),
        "schema_valid": schema_valid,
        "semantic_valid": valid,
        "valid": valid,
        "errors": errors,
        "service_disposition": "NOT_ASSESSABLE_T0_SYNTHETIC_ONLY",
        "service_credit": "NO_CREDIT_NOT_ASSESSABLE",
        "missing_evidence_dimensions": MISSING_EVIDENCE_DIMENSIONS,
        "owner_outputs_attached": False,
        "deployment_authorized": False,
        "physical_work_authorized": False,
        "clinical_decision_authorized": False,
        "stock_release_authorized": False,
        "claim_ceiling": "SYNTHETIC_ADAPTER_CONFORMANCE_ONLY",
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", nargs="?", type=Path, default=FIXTURE)
    parser.add_argument("--schema", type=Path, default=SCHEMA)
    args = parser.parse_args()
    try:
        profile = load_json(args.profile)
        schema = load_json(args.schema)
        result = validate_profile(profile, schema)
    except (OSError, json.JSONDecodeError, DuplicateKeyError, ValueError) as exc:
        print(json.dumps(_receipt(None, [str(exc)], False), indent=2, sort_keys=True))
        return 2
    print(json.dumps(result, indent=2, sort_keys=True))
    return 0 if result["valid"] else 1


if __name__ == "__main__":
    sys.exit(main())
