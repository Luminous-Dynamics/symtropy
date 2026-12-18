#!/usr/bin/env python3
# Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Draft 2020-12 structural validation for Symtropy water exchange receipts."""

from __future__ import annotations

import copy
import json
import sys
from pathlib import Path
from typing import Callable

from jsonschema import Draft202012Validator, FormatChecker
from jsonschema.exceptions import FormatError


ROOT = Path(__file__).resolve().parents[1]
RESEARCH = ROOT / "docs" / "research" / "oceans"
SCHEMA_PATH = RESEARCH / "WATER_DOMAIN_EXCHANGE_SCHEMA_V0_1.json"
TEMPLATE_PATH = RESEARCH / "WATER_DOMAIN_EXCHANGE_TEMPLATE_V0_1.json"
CHALLENGE_PATH = RESEARCH / "WATER_DOMAIN_EXCHANGE_CHALLENGES_V0_1.json"


def load_json(path: Path) -> object:
    try:
        with path.open("r", encoding="utf-8") as handle:
            return json.load(handle)
    except (OSError, json.JSONDecodeError) as exc:
        raise RuntimeError(f"cannot load {path}: {exc}") from exc


def first_error(validator: Draft202012Validator, instance: object) -> str | None:
    errors = sorted(
        validator.iter_errors(instance),
        key=lambda error: (list(map(str, error.absolute_path)), error.message),
    )
    if not errors:
        return None
    error = errors[0]
    location = ".".join(map(str, error.absolute_path)) or "<root>"
    return f"{location}: {error.message}"


def expect_invalid(
    validator: Draft202012Validator,
    label: str,
    mutate: Callable[[dict], None],
    template: dict,
) -> None:
    instance = copy.deepcopy(template)
    mutate(instance)
    error = first_error(validator, instance)
    if error is None:
        raise AssertionError(f"{label}: invalid structural fixture was accepted")
    print(f"PASS {label}: rejected ({error})")


def main() -> int:
    schema = load_json(SCHEMA_PATH)
    template = load_json(TEMPLATE_PATH)
    challenge = load_json(CHALLENGE_PATH)

    Draft202012Validator.check_schema(schema)
    format_checker = FormatChecker()
    # jsonschema treats formats as annotations unless a checker is installed.
    # Fail closed if the optional RFC3339 implementation is unavailable.
    try:
        format_checker.check("2026-13-40T00:00:00Z", "date-time")
    except FormatError:
        pass
    else:
        raise AssertionError(
            "RFC3339 date-time format checker is unavailable; install jsonschema[format]"
        )
    validator = Draft202012Validator(schema, format_checker=format_checker)

    error = first_error(validator, template)
    if error is not None:
        raise AssertionError(f"known-answer template failed structural validation: {error}")
    print("PASS known-answer template validates against Draft 2020-12 schema")

    if not isinstance(template, dict):
        raise AssertionError("template root must be an object")

    expect_invalid(
        validator,
        "missing producer temporal-support window",
        lambda value: value["time_window"].pop("producer_support"),
        template,
    )
    expect_invalid(
        validator,
        "WEX-008 potable class without profile and release",
        lambda value: value["medium"].update(
            {
                "consumer_class": "potable_water",
                "quality_profile_id": None,
                "quality_release_ref": None,
            }
        ),
        template,
    )
    expect_invalid(
        validator,
        "partial completeness cannot claim assessable",
        lambda value: value.update({"completeness": "partial"}),
        template,
    )
    expect_invalid(
        validator,
        "integrated water mass without density and basis",
        lambda value: value["water_transfer"].update(
            {"density_kg_per_m3": None, "mass_conversion_basis": None}
        ),
        template,
    )
    expect_invalid(
        validator,
        "invalid RFC3339 date-time",
        lambda value: value["time_window"].update(
            {"start": "2026-13-40T00:00:00Z"}
        ),
        template,
    )
    expect_invalid(
        validator,
        "unexpected water-transfer property",
        lambda value: value["water_transfer"].update({"gallons": 100}),
        template,
    )

    cases = challenge.get("cases") if isinstance(challenge, dict) else None
    if not isinstance(cases, list) or len(cases) != 12:
        raise AssertionError("frozen challenge catalogue must contain exactly 12 cases")
    ids = [case.get("case_id") for case in cases if isinstance(case, dict)]
    if len(ids) != 12 or len(set(ids)) != 12 or any(not isinstance(value, str) for value in ids):
        raise AssertionError("frozen challenge case IDs must be 12 unique strings")
    expected_cases = {
        "WEX-001": ("rust_receipt", "assessable_synthetic", False),
        "WEX-002": ("rust_receipt", "invalid", True),
        "WEX-003": ("rust_receipt", "invalid", True),
        "WEX-004": ("rust_receipt", "invalid", True),
        "WEX-005": ("rust_receipt", "not_assessable", True),
        "WEX-006": ("rust_receipt", "not_assessable", True),
        "WEX-007": ("rust_receipt", "invalid", True),
        "WEX-008": ("schema_and_rust", "invalid", True),
        "WEX-009": ("rust_bundle", "invalid", True),
        "WEX-010": ("rust_receipt", "invalid", True),
        "WEX-011": ("rust_receipt", "assessable_synthetic", False),
        "WEX-012": ("deferred", "deferred_v0_2", False),
    }
    if set(ids) != set(expected_cases):
        raise AssertionError("challenge IDs differ from the frozen v0.1 ID set")

    for case in cases:
        if not isinstance(case, dict):
            raise AssertionError("every challenge entry must be an object")
        case_id = case["case_id"]
        actual = (
            case.get("validation_stage"),
            case.get("expected_outcome"),
            case.get("negative_control"),
        )
        if actual != expected_cases[case_id]:
            raise AssertionError(
                f"{case_id}: stage/outcome/negative-control tuple {actual!r} "
                f"does not match the frozen contract {expected_cases[case_id]!r}"
            )
        if case["validation_stage"] == "deferred":
            if case.get("owner_issue") != "Luminous-Dynamics/symtropy#8048":
                raise AssertionError(f"{case_id}: deferred geometry case must name #8048")
            if not isinstance(case.get("defer_reason"), str) or not case["defer_reason"].strip():
                raise AssertionError(f"{case_id}: deferred challenge must explain the missing representation")
        elif "owner_issue" in case or "defer_reason" in case:
            raise AssertionError(f"{case_id}: an executable v0.1 case cannot be silently marked deferred")
    print("PASS frozen challenge catalogue matches all 12 stage/outcome/control contracts")

    print("PASS Water Domain Exchange Draft 2020-12 structural checks")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:  # CI should fail closed with a concise diagnostic.
        print(f"FAIL water exchange schema validation: {exc}", file=sys.stderr)
        raise SystemExit(1)
