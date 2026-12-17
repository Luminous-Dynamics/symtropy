#!/usr/bin/env python3
"""Validate CAP-Q JSON Schema examples and measured-evidence negative controls."""
from __future__ import annotations
import copy
import json
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
schema = json.loads((ROOT / "schemas/cofire_trial.schema.json").read_text(encoding="utf-8"))
fixture = json.loads((ROOT / "data/synthetic_cofire_pair.json").read_text(encoding="utf-8"))
Draft202012Validator.check_schema(schema)
validator = Draft202012Validator(schema, format_checker=FormatChecker())

for trial in (fixture["reference_pt"], fixture["candidate_bme"]):
    validator.validate(trial)

# Relabelling synthetic data as MEASURED without traceability must fail.
for name in ("reference_pt", "candidate_bme"):
    trial = copy.deepcopy(fixture[name])
    trial["evidence_class"] = "MEASURED"
    for record in trial["measurements"].values():
        record["calibration_status"] = "VALID"
        record["timestamp_utc"] = None
        record["raw_data_sha256"] = None
    errors = list(validator.iter_errors(trial))
    assert errors, f"untraceable MEASURED negative control unexpectedly passed: {name}"

print("CAP-Q JSON Schema: PASS (synthetic fixtures accepted; untraceable MEASURED controls rejected)")
