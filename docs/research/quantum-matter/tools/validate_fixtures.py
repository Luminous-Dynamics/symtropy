#!/usr/bin/env python3
"""Validate QMA v0.1 evidence-envelope schema and semantic invariants.

This validates fixtures and claim wiring only. It does not validate the underlying
physics, solver correctness, or truth of an experimental claim.
"""
from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "schemas" / "qma_run_evidence.schema.json"
FIXTURES = ROOT / "fixtures"


def load_json(path: Path) -> Any:
    with path.open("r", encoding="utf-8") as handle:
        return json.load(handle)


def semantic_errors(record: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    observations = record["observations"]
    obs_by_id: dict[str, dict[str, Any]] = {}
    for observation in observations:
        oid = observation["observation_id"]
        if oid in obs_by_id:
            errors.append(f"duplicate observation_id: {oid}")
        obs_by_id[oid] = observation
        uncertainty = observation.get("uncertainty", {})
        if "lower" in uncertainty and "upper" in uncertainty:
            if uncertainty["lower"] > uncertainty["upper"]:
                errors.append(f"{oid}: uncertainty lower exceeds upper")
            value = observation["value"]
            if isinstance(value, (int, float)) and not (uncertainty["lower"] <= value <= uncertainty["upper"]):
                errors.append(f"{oid}: value lies outside declared uncertainty interval")

    blindness = record["blindness"]
    if blindness["ground_truth_hidden_during_search"] and blindness["oracle_labels_used_for_selection"]:
        errors.append("blind run declares oracle labels used for selection")
    if blindness["oracle_labels_used_for_selection"]:
        errors.append("oracle labels must not steer discovery or selection")

    for claim in record["claims"]:
        cid = claim["claim_id"]
        required_ids = claim["required_observation_ids"]
        missing = sorted(set(required_ids) - set(obs_by_id))
        if missing:
            errors.append(f"{cid}: unknown required observation IDs: {missing}")
            continue

        missing_groups = sorted(
            set(claim["required_independence_groups"])
            - {obs_by_id[oid]["independence_group"] for oid in required_ids}
        )
        if missing_groups:
            errors.append(f"{cid}: required independence groups not represented: {missing_groups}")

        if claim["decision"] == "QUALIFIED_FOR_REVIEW":
            failed = [
                oid for oid in required_ids
                if obs_by_id[oid]["status"] != "PASS"
            ]
            if failed:
                errors.append(f"{cid}: required observations not PASS: {failed}")
            if record["record_kind"] == "synthetic_fixture":
                errors.append(f"{cid}: synthetic fixture cannot be promoted to QUALIFIED_FOR_REVIEW")
            if not blindness["ground_truth_hidden_during_search"]:
                errors.append(f"{cid}: qualification requires ground truth hidden during search")

    return errors


def main() -> int:
    schema = load_json(SCHEMA_PATH)
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())

    valid = load_json(FIXTURES / "valid_synthetic_qwz.json")
    schema_errors = sorted(validator.iter_errors(valid), key=lambda e: list(e.path))
    if schema_errors:
        raise SystemExit("valid fixture failed schema: " + "; ".join(e.message for e in schema_errors))
    semantic = semantic_errors(valid)
    if semantic:
        raise SystemExit("valid fixture failed semantics: " + "; ".join(semantic))

    invalid_schema = load_json(FIXTURES / "invalid_missing_units.json")
    invalid_schema_errors = list(validator.iter_errors(invalid_schema))
    if not invalid_schema_errors:
        raise SystemExit("negative schema fixture unexpectedly passed")

    invalid_semantic = load_json(FIXTURES / "invalid_synthetic_review.json")
    semantic_schema_errors = list(validator.iter_errors(invalid_semantic))
    if semantic_schema_errors:
        raise SystemExit("semantic negative fixture must be schema-valid: " +
                         "; ".join(e.message for e in semantic_schema_errors))
    semantic_negative_errors = semantic_errors(invalid_semantic)
    if not semantic_negative_errors:
        raise SystemExit("synthetic-promotion negative fixture unexpectedly passed semantics")

    print("QMA evidence contract: PASS")
    print("  schema: Draft 2020-12 valid")
    print("  valid known-answer fixture: PASS")
    print("  missing-units schema negative: REJECTED as expected")
    print("  synthetic-promotion semantic negative: REJECTED as expected")
    print("  claim references, independence groups, blindness and interval order: checked")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
