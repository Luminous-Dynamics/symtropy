# Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
# SPDX-License-Identifier: AGPL-3.0-or-later

import copy
import json
import os
import pathlib
import unittest

from jsonschema import Draft202012Validator, ValidationError

ROOT = pathlib.Path(__file__).parents[1]
RUN_SCHEMA_PATH = ROOT / "schema" / "maritime-run-evidence-v1.schema.json"
RECEIPT_SCHEMA_PATH = ROOT / "schema" / "validation-receipt-v1.schema.json"
FIXTURE_PATH = ROOT / "fixtures" / "positive.json"


class Draft202012SchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.run_schema = json.loads(RUN_SCHEMA_PATH.read_text(encoding="utf-8"))
        cls.receipt_schema = json.loads(RECEIPT_SCHEMA_PATH.read_text(encoding="utf-8"))
        cls.fixture = json.loads(FIXTURE_PATH.read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(cls.run_schema)
        Draft202012Validator.check_schema(cls.receipt_schema)
        cls.run_validator = Draft202012Validator(cls.run_schema)
        cls.receipt_validator = Draft202012Validator(cls.receipt_schema)
        receipt_path = os.environ.get("RUN_EVIDENCE_RECEIPT")
        cls.receipt = (
            json.loads(pathlib.Path(receipt_path).read_text(encoding="utf-8"))
            if receipt_path
            else None
        )

    def assert_run_invalid(self, value):
        with self.assertRaises(ValidationError):
            self.run_validator.validate(value)

    def test_positive_fixture_satisfies_run_schema(self):
        self.run_validator.validate(self.fixture)

    def test_root_unknown_field_is_rejected(self):
        value = copy.deepcopy(self.fixture)
        value["physical_truth"] = True
        self.assert_run_invalid(value)

    def test_nested_unknown_field_is_rejected(self):
        value = copy.deepcopy(self.fixture)
        value["scenario_ref"]["signature_verified"] = True
        self.assert_run_invalid(value)

    def test_dot_segment_owner_is_rejected(self):
        value = copy.deepcopy(self.fixture)
        value["scenario_ref"]["owner"] = ".."
        self.assert_run_invalid(value)

    def test_path_traversal_is_rejected(self):
        value = copy.deepcopy(self.fixture)
        value["scenario_ref"]["path"] = "fixtures/../private.json"
        self.assert_run_invalid(value)

    def test_path_with_repeated_separator_is_rejected(self):
        value = copy.deepcopy(self.fixture)
        value["scenario_ref"]["path"] = "fixtures//run-001/scenario.json"
        self.assert_run_invalid(value)

    def test_integer_outside_safe_range_is_rejected(self):
        value = copy.deepcopy(self.fixture)
        value["parameters"]["seed"] = 9_007_199_254_740_992
        self.assert_run_invalid(value)

    def test_oversized_source_reference_list_is_rejected(self):
        value = copy.deepcopy(self.fixture)
        value["source_artifacts"] = value["source_artifacts"] * 2049
        self.assertGreater(len(value["source_artifacts"]), 4096)
        self.assert_run_invalid(value)

    def test_receipt_schema_is_valid_draft_2020_12(self):
        self.assertEqual(
            self.receipt_schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema",
        )

    def test_cli_receipt_satisfies_receipt_schema(self):
        if self.receipt is None:
            self.skipTest("CLI receipt not supplied by the exact-head workflow")
        self.receipt_validator.validate(self.receipt)

    def test_receipt_claim_ceiling_cannot_be_strengthened(self):
        if self.receipt is None:
            self.skipTest("CLI receipt not supplied by the exact-head workflow")
        value = copy.deepcopy(self.receipt)
        value["claim_ceiling"] = "PHYSICALLY_SAFE_AND_AUTHORIZED"
        with self.assertRaises(ValidationError):
            self.receipt_validator.validate(value)


if __name__ == "__main__":
    unittest.main()
