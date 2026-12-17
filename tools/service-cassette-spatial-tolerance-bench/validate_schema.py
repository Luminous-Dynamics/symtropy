#!/usr/bin/env python3
# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
from __future__ import annotations
import copy
import json
from pathlib import Path
from jsonschema import Draft202012Validator

HERE = Path(__file__).resolve().parent
schema = json.loads((HERE / "schema" / "service-cassette-tolerance-chain-v0.1.schema.json").read_text())
payload = json.loads((HERE / "fixtures" / "service-cassette-chain-v0.1.json").read_text())
Draft202012Validator.check_schema(schema)
validator = Draft202012Validator(schema)
errors = sorted(validator.iter_errors(payload["manifest"]), key=lambda e: list(e.path))
if errors:
    for error in errors:
        print(f"SCHEMA_ERROR at {list(error.path)}: {error.message}")
    raise SystemExit(1)
for mutate in (
    lambda value: value.update({"unreviewed": True}),
    lambda value: value["interfaces"][0]["contributors"].pop(),
    lambda value: value["interfaces"][0].update({"tolerance_override": 0.1}),
):
    bad = copy.deepcopy(payload["manifest"])
    mutate(bad)
    if validator.is_valid(bad):
        raise SystemExit("NEGATIVE_CONTROL_FALSE_ACCEPT")
print("SCHEMA_VALID=1 NEGATIVE_CONTROLS=3")
