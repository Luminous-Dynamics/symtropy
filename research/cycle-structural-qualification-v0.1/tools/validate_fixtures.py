#!/usr/bin/env python3
"""Standard-library semantic checks for structural qualification example records."""
from __future__ import annotations

import json
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "schema" / "structural-qualification-record.schema.json"
EXAMPLE = ROOT / "fixtures" / "synthetic-case.example.json"
PAPER = ROOT / "fixtures" / "2026-fem-paper-anchor.example.json"


def load(path: Path):
    with path.open(encoding="utf-8") as stream:
        return json.load(stream)


def validate_example(record: dict) -> None:
    assert record["schema_version"] == "0.1"
    assert record["evidence_class"] == "synthetic"
    assert record["analysis"]["status"] == "not_run"
    assert record["analysis"]["analysis_type"] == "not_run"
    assert record["analysis"]["raw_output_sha256"] is None
    assert record["results"] == []
    assert record["configuration"]["cad_sha256"] is None
    assert record["model"]["weld_model"] == "unknown"
    assert record["model"]["material_model"] == "unknown"
    assert record["load_case"]["load_evidence_class"] == "analyst_assumption"
    assert "no CAD" in record["claim_ceiling"]


def validate_paper_anchor(anchor: dict) -> None:
    assert anchor["source"]["evidence_class"] == "publicly_reported"
    assert anchor["reported_results"]["long_tail_cargo_vertical_fatigue_predicted_cycles"] == 52_200
    assert anchor["reported_results"]["cargo_vertical_fatigue_reference_cycles"] == 200_000
    assert anchor["method_boundary"]["weld_toe_root_geometry_modelled"] is False
    assert anchor["method_boundary"]["heat_affected_zone_modelled"] is False
    assert anchor["method_boundary"]["residual_stress_modelled"] is False
    assert "not physical validation" in anchor["method_boundary"]["claim_ceiling"]


def main() -> int:
    schema = load(SCHEMA)
    example = load(EXAMPLE)
    paper = load(PAPER)
    Draft202012Validator.check_schema(schema)
    errors = sorted(
        Draft202012Validator(schema).iter_errors(example),
        key=lambda error: (list(error.absolute_path), error.message),
    )
    if errors:
        details = "\\n".join(
            f"{list(error.absolute_path)}: {error.message}" for error in errors
        )
        raise AssertionError(f"synthetic example violates schema:\\n{details}")
    assert schema["$schema"] == "https://json-schema.org/draft/2020-12/schema"
    assert schema["properties"]["evidence_class"]["enum"] == [
        "synthetic", "analyst_assumption", "publicly_reported", "measured", "independent_test"
    ]
    validate_example(example)
    validate_paper_anchor(paper)
    print("PASS: schema and synthetic/public-evidence fixtures satisfy semantic guards.")
    print("Claim ceiling: evidence-contract integrity only; no structural solver or product validation.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
