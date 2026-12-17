# Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
# SPDX-License-Identifier: AGPL-3.0-or-later

import copy
import json
import pathlib
import unittest

FIXTURE = pathlib.Path(__file__).parents[1] / "fixtures" / "positive.json"


def derive_disposition(run):
    """Small test-only oracle, intentionally independent of the Rust reducer."""
    applicability = run["applicability"]
    if applicability == "outside_declared_envelope":
        return "outside_declared_envelope"
    if applicability != "within_declared_envelope":
        return "incomplete"

    required = [item for item in run["constraints"] if item["required"]]
    if not required:
        return "invalid"
    if any(item["outcome"] == "violated_within_model" for item in required):
        return "model_infeasible_within_declared_envelope"
    if all(item["outcome"] == "satisfied_within_model" for item in required):
        return "model_feasible_within_declared_envelope"
    return "incomplete"


class RunDispositionOracleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))

    def test_positive_control(self):
        self.assertEqual(
            derive_disposition(self.fixture),
            "model_feasible_within_declared_envelope",
        )

    def test_required_violation_is_not_feasible(self):
        value = copy.deepcopy(self.fixture)
        value["constraints"][1]["outcome"] = "violated_within_model"
        self.assertEqual(
            derive_disposition(value),
            "model_infeasible_within_declared_envelope",
        )

    def test_unknown_required_result_remains_incomplete(self):
        value = copy.deepcopy(self.fixture)
        value["constraints"][1]["outcome"] = "unknown"
        self.assertEqual(derive_disposition(value), "incomplete")

    def test_outside_envelope_is_not_feasible(self):
        value = copy.deepcopy(self.fixture)
        value["applicability"] = "outside_declared_envelope"
        self.assertEqual(
            derive_disposition(value),
            "outside_declared_envelope",
        )

    def test_unknown_applicability_is_not_feasible(self):
        value = copy.deepcopy(self.fixture)
        value["applicability"] = "unknown"
        self.assertEqual(derive_disposition(value), "incomplete")


if __name__ == "__main__":
    unittest.main()
