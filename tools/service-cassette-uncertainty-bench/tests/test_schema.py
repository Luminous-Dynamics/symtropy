# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
import copy
import json
from pathlib import Path
import unittest
from jsonschema import Draft202012Validator

HERE = Path(__file__).resolve().parents[1]


class SchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schema = json.loads((HERE / "schema" / "measurement-uncertainty-decision-v0.1.schema.json").read_text())
        cls.fixture = json.loads((HERE / "fixtures" / "uncertainty-decision-cases-v0.1.json").read_text())
        Draft202012Validator.check_schema(cls.schema)
        cls.validator = Draft202012Validator(cls.schema)

    def test_schema_meta_validates(self):
        Draft202012Validator.check_schema(self.schema)

    def test_all_frozen_cases_validate(self):
        for case in self.fixture["cases"]:
            with self.subTest(case=case["case_id"]):
                self.assertTrue(self.validator.is_valid(case), list(self.validator.iter_errors(case)))

    def test_unknown_fields_rejected(self):
        case = copy.deepcopy(self.fixture["cases"][0])
        case["unreviewed"] = True
        self.assertFalse(self.validator.is_valid(case))

    def test_wrong_stage_order_rejected(self):
        case = copy.deepcopy(self.fixture["cases"][0])
        case["axes"][0]["stages"].reverse()
        self.assertFalse(self.validator.is_valid(case))

    def test_bad_axis_order_rejected(self):
        case = copy.deepcopy(self.fixture["cases"][0])
        case["axes"].reverse()
        self.assertFalse(self.validator.is_valid(case))

    def test_reference_basis_cannot_claim_coverage_probability(self):
        case = copy.deepcopy(self.fixture["cases"][0])
        case["decision_profile"]["coverage_probability"] = 0.95
        self.assertFalse(self.validator.is_valid(case))

    def test_owner_coverage_requires_evidence_refs(self):
        case = copy.deepcopy(self.fixture["cases"][0])
        case["decision_profile"] = {
            "rule":"SYMMETRIC_INTERVAL_GUARDBAND_V0_1",
            "expansion_factor":2.0,
            "basis":"OWNER_DECLARED_COVERAGE",
            "coverage_probability":0.95
        }
        self.assertFalse(self.validator.is_valid(case))

    def test_declared_correlation_requires_matrix_and_evidence(self):
        case = copy.deepcopy(self.fixture["cases"][1])
        case["axes"][0]["correlation_model"].pop("evidence_ref")
        self.assertFalse(self.validator.is_valid(case))

    def test_unknown_correlation_cannot_include_matrix(self):
        case = copy.deepcopy(self.fixture["cases"][0])
        case["axes"][0]["correlation_model"]["matrix"] = [[1,0,0],[0,1,0],[0,0,1]]
        self.assertFalse(self.validator.is_valid(case))


if __name__ == "__main__":
    unittest.main()
