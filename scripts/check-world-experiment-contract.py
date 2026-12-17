#!/usr/bin/env python3
"""Validate WORLD-EXPERIMENT-CONTRACT-001 schemas and frozen fixtures.

This checks JSON Schema shape and deliberate negative mutations only. It does
not implement the semantic pair comparator or verify referenced artifact bytes.
"""
from __future__ import annotations

import copy
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker, ValidationError

ROOT = Path(__file__).resolve().parents[1]
CONTRACT = ROOT / "benchmarks" / "experiment-contracts"


def load_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise RuntimeError(f"cannot load {path.relative_to(ROOT)}: {exc}") from exc


def validator_for(path: Path) -> Draft202012Validator:
    schema = load_json(path)
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema, format_checker=FormatChecker())


def require_valid(validator: Draft202012Validator, value: Any, label: str) -> None:
    errors = sorted(validator.iter_errors(value), key=lambda error: list(map(str, error.absolute_path)))
    if errors:
        details = "; ".join(
            f"{'/'.join(map(str, error.absolute_path)) or '<root>'}: {error.message}"
            for error in errors[:8]
        )
        raise AssertionError(f"{label} should be valid but failed: {details}")


def require_invalid(validator: Draft202012Validator, value: Any, label: str) -> None:
    try:
        validator.validate(value)
    except ValidationError:
        return
    raise AssertionError(f"{label} unexpectedly passed schema validation")


def main() -> int:
    manifest_schema = CONTRACT / "schemas" / "world-experiment-manifest.v0.1.schema.json"
    pair_schema = CONTRACT / "schemas" / "world-experiment-pair-comparison.v0.1.schema.json"
    manifest = load_json(CONTRACT / "fixtures" / "manifest-minimal.v0.1.json")
    pair = load_json(CONTRACT / "fixtures" / "pair-mixed-comparability.v0.1.json")

    manifest_validator = validator_for(manifest_schema)
    pair_validator = validator_for(pair_schema)
    require_valid(manifest_validator, manifest, "minimal manifest fixture")
    require_valid(pair_validator, pair, "mixed-comparability pair fixture")

    bad = copy.deepcopy(manifest)
    bad["schema_version"] = "0.2"
    require_invalid(manifest_validator, bad, "unknown manifest version")

    bad = copy.deepcopy(manifest)
    bad["scenario"]["content_digest"] = "not-a-sha256"
    require_invalid(manifest_validator, bad, "malformed scenario digest")

    bad = copy.deepcopy(manifest)
    bad["intervention"]["kind"] = "action"
    require_invalid(manifest_validator, bad, "action intervention without declaration/digest")

    bad = copy.deepcopy(manifest)
    bad["intervention"]["kind"] = "action"
    bad["intervention"]["declaration_ref"] = {"artifact_id": "i", "kind": "intervention", "uri": "urn:example:i", "sha256": "0" * 64, "media_type": "application/json", "visibility": "owner_internal"}
    bad["intervention"]["changed_input_digest"] = "1" * 64
    bad["intervention"]["causal_contract_ref"] = {"artifact_id": "c", "kind": "causal_contract", "uri": "urn:example:c", "sha256": "2" * 64, "media_type": "application/json", "visibility": "owner_internal"}
    require_invalid(manifest_validator, bad, "action intervention without action-space schema")

    bad = copy.deepcopy(manifest)
    bad["intervention"]["kind"] = "action"
    bad["intervention"]["declaration_ref"] = {
        "artifact_id": "intervention", "kind": "intervention", "uri": "urn:example:intervention",
        "sha256": "0" * 64, "media_type": "application/json", "visibility": "owner_internal"
    }
    bad["intervention"]["changed_input_digest"] = "1" * 64
    require_invalid(manifest_validator, bad, "intervention without source-owned causal contract")

    bad = copy.deepcopy(manifest)
    bad["initial_state"]["qualification_status"] = "qualified"
    require_invalid(manifest_validator, bad, "qualified checkpoint without qualification receipt")

    bad = copy.deepcopy(manifest)
    bad["policy"]["kind"] = "learned"
    require_invalid(manifest_validator, bad, "learned policy without artifact reference")

    bad = copy.deepcopy(manifest)
    bad["randomness"]["coupling_status"] = "qualified_shared"
    require_invalid(manifest_validator, bad, "shared randomness without coupling and draw receipts")

    bad = copy.deepcopy(manifest)
    bad["randomness"]["mode"] = "none"
    bad["randomness"]["coupling_status"] = "qualified_shared"
    bad["randomness"]["coupling_profile_ref"] = {"artifact_id": "coupling", "kind": "randomness_coupling", "uri": "urn:example:coupling", "sha256": "0000000000000000000000000000000000000000000000000000000000000000", "media_type": "application/json", "visibility": "owner_internal"}
    bad["randomness"]["draw_ledger_ref"] = {"artifact_id": "draws", "kind": "randomness_draw_ledger", "uri": "urn:example:draws", "sha256": "0000000000000000000000000000000000000000000000000000000000000000", "media_type": "application/json", "visibility": "owner_internal"}
    require_invalid(manifest_validator, bad, "no-randomness run claiming shared exogenous coupling")

    bad = copy.deepcopy(manifest)
    bad["fidelity"]["status"] = "qualified"
    require_invalid(manifest_validator, bad, "qualified fidelity without profile and validity domain")

    bad = copy.deepcopy(manifest)
    bad["unexpected_authority"] = True
    require_invalid(manifest_validator, bad, "unknown root property")

    bad = copy.deepcopy(manifest)
    bad["observation"]["candidate_input_refs"][0]["visibility"] = "evaluator_only"
    require_invalid(manifest_validator, bad, "evaluator-only artifact declared as candidate input")

    bad = copy.deepcopy(manifest)
    bad["observation"]["evaluator_only_refs"] = [copy.deepcopy(manifest["observation"]["candidate_input_refs"][0])]
    bad["observation"]["evaluator_only_refs"][0]["visibility"] = "candidate_visible"
    require_invalid(manifest_validator, bad, "candidate-visible artifact declared evaluator-only")

    bad = copy.deepcopy(pair)
    bad["metrics"][0]["disposition"] = "PASS"
    require_invalid(pair_validator, bad, "unknown metric disposition")

    bad = copy.deepcopy(pair)
    bad["metrics"] = []
    require_invalid(pair_validator, bad, "empty metric comparison")

    bad = copy.deepcopy(pair)
    del bad["left_manifest_ref"]
    require_invalid(pair_validator, bad, "comparison without exact left manifest reference")

    bad = copy.deepcopy(pair)
    bad["left_manifest_ref"]["visibility"] = "candidate_visible"
    require_invalid(pair_validator, bad, "candidate-visible full run manifest reference")

    # Metric-specific outcomes are intentional: the task-success and pixel
    # metrics must not be collapsed into one pair-level boolean.
    dispositions = {item["metric_id"]: item["disposition"] for item in pair["metrics"]}
    if dispositions.get("task-success") != "COMPARABLE":
        raise AssertionError("task-success fixture must remain COMPARABLE")
    if dispositions.get("raw-pixel-equality") != "NON_COMPARABLE":
        raise AssertionError("raw-pixel-equality fixture must remain NON_COMPARABLE")

    print("WORLD-EXPERIMENT-CONTRACT-001: schemas, positive fixtures, and 17 negative mutations passed.")
    print("Scope: JSON shape only; artifact existence, digest bytes, causal validity and semantic comparability are not tested.")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (AssertionError, RuntimeError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        raise SystemExit(1)
