#!/usr/bin/env python3
# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
from __future__ import annotations
import copy
import json
from pathlib import Path
from jsonschema import Draft202012Validator

HERE = Path(__file__).resolve().parent
schema = json.loads((HERE / "schema" / "measurement-uncertainty-decision-v0.1.schema.json").read_text())
fixture = json.loads((HERE / "fixtures" / "uncertainty-decision-cases-v0.1.json").read_text())
Draft202012Validator.check_schema(schema)
validator = Draft202012Validator(schema)
for case in fixture["cases"]:
    errors = sorted(validator.iter_errors(case), key=lambda e: list(map(str,e.absolute_path)))
    if errors:
        for error in errors:
            print(f"SCHEMA_ERROR {case.get('case_id')}: {list(error.absolute_path)}: {error.message}")
        raise SystemExit(1)
negative = []
case = copy.deepcopy(fixture["cases"][0]); case["unknown"] = True; negative.append(case)
case = copy.deepcopy(fixture["cases"][0]); case["decision_profile"]["coverage_probability"] = 0.95; negative.append(case)
case = copy.deepcopy(fixture["cases"][1]); case["axes"][0]["correlation_model"].pop("evidence_ref"); negative.append(case)
case = copy.deepcopy(fixture["cases"][0]); case["axes"][0]["correlation_model"]["matrix"] = [[1,0,0],[0,1,0],[0,0,1]]; negative.append(case)
for index, case in enumerate(negative):
    if validator.is_valid(case):
        raise SystemExit(f"NEGATIVE_CONTROL_FALSE_ACCEPT_{index}")
print(f"SCHEMA_VALID_CASES={len(fixture['cases'])} NEGATIVE_CONTROLS={len(negative)}")
