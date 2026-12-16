#!/usr/bin/env python3
"""Validate blind device metadata manifests for QMA rhombohedral graphene."""
from __future__ import annotations
import json
from pathlib import Path
from typing import Any
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "schemas" / "rhombohedral_device_manifest.schema.json"
FIXTURES = ROOT / "fixtures"


def load(path: Path) -> Any:
    with path.open("r", encoding="utf-8") as handle:
        return json.load(handle)


def semantic_errors(record: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    stacking = record["stacking_map"]
    fractions = [
        stacking.get("abc_fraction"),
        stacking.get("aba_fraction"),
        stacking.get("sr_abc_fraction"),
        stacking.get("other_fraction"),
        stacking.get("unresolved_fraction"),
    ]
    if all(value is not None for value in fractions):
        total = sum(fractions)
        if abs(total - 1.0) > 1e-6:
            errors.append(f"stacking fractions must sum to 1.0; got {total:.9f}")
    active = record["device"]["active_area_overlap"]
    active_fractions = [
        active["abc_fraction"],
        active["aba_fraction"],
        active["sr_abc_fraction"],
        active["unresolved_fraction"],
    ]
    if abs(sum(active_fractions) - 1.0) > 1e-6:
        errors.append(
            f"active-area stacking fractions must sum to 1.0; got {sum(active_fractions):.9f}"
        )
    if stacking["method"] == "not_available":
        if stacking["raw_map_uri"] is not None or stacking["raw_map_sha256"] is not None:
            errors.append("not_available stacking map cannot claim a raw map URI or digest")
    if stacking["method"] != "not_available" and stacking["raw_map_uri"] and not stacking["raw_map_sha256"]:
        errors.append("stacking map URI requires a SHA-256 digest")
    if record["record_kind"] == "synthetic_fixture":
        if record["dataset"]["record_status"] == "local_archive_hashed":
            errors.append("synthetic fixture cannot claim a locally hashed source archive")
    for item in record["measurements"]:
        if item["raw_data_uri"] and not item["raw_data_sha256"]:
            errors.append(f"{item['measurement_id']}: raw-data URI requires SHA-256 digest")
    return errors


def validate(record: dict[str, Any], validator: Draft202012Validator) -> list[str]:
    schema_errors = [
        f"schema {list(e.absolute_path)}: {e.message}"
        for e in validator.iter_errors(record)
    ]
    if schema_errors:
        return schema_errors
    return semantic_errors(record)


def main() -> int:
    schema = load(SCHEMA)
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    valid = load(FIXTURES / "valid_synthetic_rhombohedral_device.json")
    failures = validate(valid, validator)
    if failures:
        raise SystemExit("valid fixture rejected: " + "; ".join(failures))
    for filename in (
        "invalid_stacking_fractions.json",
        "invalid_phase_label_leakage.json",
    ):
        record = load(FIXTURES / filename)
        if not validate(record, validator):
            raise SystemExit(f"negative fixture unexpectedly passed: {filename}")
    print("QMA rhombohedral device manifest: PASS")
    print("  Draft 2020-12 schema: valid")
    print("  synthetic known-answer manifest: PASS")
    print("  invalid stacking fractions: REJECTED")
    print("  evaluator phase-label leakage: REJECTED")
    print("  active-area and whole-flake stacking fractions: checked")
    print("  raw-data URI / SHA-256 and dataset status semantics: checked")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
