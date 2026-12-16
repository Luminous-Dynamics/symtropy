#!/usr/bin/env python3
"""Validate conductor evidence structure and conservative claim semantics."""
from __future__ import annotations
import json
import math
from pathlib import Path
from typing import Any
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = ROOT / "schemas" / "conductor_evidence.schema.json"
FIXTURES = ROOT / "fixtures"


def load(path: Path) -> Any:
    with path.open("r", encoding="utf-8") as handle:
        return json.load(handle)


def close(a: float, b: float, rel: float = 1e-3) -> bool:
    return math.isfinite(a) and math.isfinite(b) and math.isclose(a, b, rel_tol=rel, abs_tol=1e-9)


def semantic_errors(record: dict[str, Any]) -> list[str]:
    errors: list[str] = []
    kind = record["record_kind"]
    provenance = record["provenance"]
    specimen = record["specimen"]
    claim = record["claim"]
    if kind in {"physical_measurement", "production_record"}:
        for key in ("instrument_id", "calibration_record_id", "raw_data_uri", "raw_data_sha256", "uncertainty_record_id"):
            if not provenance.get(key):
                errors.append(f"physical evidence requires provenance.{key}")
        if not specimen["independent_batch_id"] or not specimen["wire_lot_id"]:
            errors.append("physical evidence requires independent batch and wire-lot identities")
    if claim["disposition"] == "QUALIFIED_FOR_REVIEW" and kind not in {"physical_measurement", "production_record"}:
        errors.append("synthetic, simulated or literature-extraction record cannot qualify a new physical claim")
    geometry = record["geometry"]
    if geometry["engineering_area_mm2"] < geometry["superconducting_area_mm2"]:
        errors.append("engineering area must be >= superconducting area")
    fill = geometry["superconducting_area_mm2"] / geometry["engineering_area_mm2"]
    if not close(fill, geometry["fill_fraction"], 5e-4):
        errors.append("fill_fraction does not agree with declared areas")
    transport = record["transport"]
    if transport:
        for i, density in enumerate(transport["current_density_reports"]):
            metric = density["metric"]
            bases = {"Jc": "superconducting_cross_section", "Je": "engineering_cross_section"}
            if metric in bases and density["basis"] != bases[metric]:
                errors.append(f"density[{i}]: wrong denominator basis for {metric}")
            if metric == "Jet" and not density.get("source_definition_ref"):
                errors.append(f"density[{i}]: Jet requires a source definition")
            if not close(density["current_a"] / density["area_mm2"], density["reported_a_per_mm2"]):
                errors.append(f"density[{i}]: reported density does not match I/area")
            if metric in {"Jc", "Je"} and not close(density["current_a"], transport["critical_current_a"], 1e-6):
                errors.append(f"density[{i}]: current does not match critical_current_a")
            if metric == "Jc" and not close(density["area_mm2"], geometry["superconducting_area_mm2"]):
                errors.append(f"density[{i}]: Jc area does not match superconducting area")
            if metric == "Je" and not close(density["area_mm2"], geometry["engineering_area_mm2"]):
                errors.append(f"density[{i}]: Je area does not match engineering area")
    ac = record["ac_loss"]
    if ac and ac["claimed_total_cable_loss"]:
        if ac["scope"] != "cable" or ac["method"] != "total_calorimetry" or ac["measurement_boundary"] != "whole_cable":
            errors.append("total-cable loss requires cable scope, total calorimetry and whole-cable boundary")
        if kind != "physical_measurement":
            errors.append("total-cable calorimetry requires physical_measurement evidence")
    if kind == "simulation" and ac and ac["method"] == "total_calorimetry":
        errors.append("simulation cannot claim a calorimetric measurement")
    return errors


def validate(record: dict[str, Any], validator: Draft202012Validator) -> list[str]:
    failures = [f"schema {list(e.absolute_path)}: {e.message}" for e in validator.iter_errors(record)]
    return failures or semantic_errors(record)


def main() -> int:
    schema = load(SCHEMA)
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    good = load(FIXTURES / "valid_synthetic_transport.json")
    if failures := validate(good, validator):
        raise SystemExit("valid fixture rejected: " + "; ".join(failures))
    for filename in ("invalid_physical_missing_calibration.json", "invalid_synthetic_qualified.json"):
        record = load(FIXTURES / filename)
        if not validate(record, validator):
            raise SystemExit(f"negative fixture unexpectedly passed: {filename}")
    print("Superconducting conductor evidence contract: PASS")
    print("  Draft 2020-12 schema: valid")
    print("  synthetic Jc/Je known-answer fixture: PASS")
    print("  missing-calibration and synthetic-qualification negatives: REJECTED")
    print("  denominator, fill-fraction and evidence-class semantics: checked")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
