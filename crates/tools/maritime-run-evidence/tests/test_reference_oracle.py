# Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
# SPDX-License-Identifier: AGPL-3.0-or-later

import copy
import hashlib
import json
import os
import pathlib
import unittest

ROOT = pathlib.Path(__file__).parents[1]
FIXTURE = ROOT / "fixtures" / "positive.json"
RECEIPT_SCHEMA = ROOT / "schema" / "validation-receipt-v1.schema.json"
MAX_SAFE_INTEGER = 9_007_199_254_740_991


def canonical_jcs(value):
    """Independent RFC 8785 encoder for the schema's integer/string/array/object subset."""
    if value is None:
        return "null"
    if value is True:
        return "true"
    if value is False:
        return "false"
    if isinstance(value, int):
        if value < 0 or value > MAX_SAFE_INTEGER:
            raise ValueError("integer outside the admitted JCS safe-integer subset")
        return str(value)
    if isinstance(value, float):
        raise ValueError("floating-point values are excluded from this JCS profile")
    if isinstance(value, str):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    if isinstance(value, list):
        return "[" + ",".join(canonical_jcs(item) for item in value) + "]"
    if isinstance(value, dict):
        if not all(isinstance(key, str) for key in value):
            raise ValueError("object keys must be strings")
        ordered_keys = sorted(value, key=lambda key: key.encode("utf-16-be"))
        members = (
            canonical_jcs(key) + ":" + canonical_jcs(value[key])
            for key in ordered_keys
        )
        return "{" + ",".join(members) + "}"
    raise ValueError(f"unsupported JCS value type: {type(value).__name__}")


def derive_disposition(run):
    """Small test-only oracle, intentionally independent of the Rust reducer."""
    if run.get("schema_id") != "urn:luminous:symtropy:maritime-run-evidence:1":
        return "invalid_input"
    if run.get("schema_version") != 1:
        return "invalid_input"
    if run.get("canonicalization_profile") != "rfc8785-jcs-safe-integer-subset-v1":
        return "invalid_input"
    if run.get("claim_ceiling") != "MODEL_RESULT_ONLY_NO_ACTION_AUTHORITY":
        return "invalid_input"

    required = [item for item in run["constraints"] if item["required"]]
    if not required:
        return "invalid_input"
    for item in run["constraints"]:
        if item["outcome"] in ("satisfied_within_model", "violated_within_model"):
            if item["result_artifact_ref"] is None:
                return "invalid_input"
        elif not item["reason_code"]:
            return "invalid_input"

    applicability = run["applicability"]
    if applicability == "outside_declared_envelope":
        return "outside_declared_envelope"
    if applicability != "within_declared_envelope":
        return "incomplete"
    if any(item["outcome"] == "violated_within_model" for item in required):
        return "model_infeasible_within_declared_envelope"
    if all(item["outcome"] == "satisfied_within_model" for item in required):
        return "model_feasible_within_declared_envelope"
    return "incomplete"


class RunDispositionOracleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
        cls.receipt_schema = json.loads(RECEIPT_SCHEMA.read_text(encoding="utf-8"))
        receipt_path = os.environ.get("RUN_EVIDENCE_RECEIPT")
        cls.receipt = (
            json.loads(pathlib.Path(receipt_path).read_text(encoding="utf-8"))
            if receipt_path
            else None
        )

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
        value["constraints"][1]["reason_code"] = "missing-energy-evidence"
        self.assertEqual(derive_disposition(value), "incomplete")

    def test_unsupported_required_result_remains_incomplete(self):
        value = copy.deepcopy(self.fixture)
        value["constraints"][1]["outcome"] = "unsupported"
        value["constraints"][1]["reason_code"] = "model-effect-unsupported"
        self.assertEqual(derive_disposition(value), "incomplete")

    def test_not_evaluated_required_result_remains_incomplete(self):
        value = copy.deepcopy(self.fixture)
        value["constraints"][1]["outcome"] = "not_evaluated"
        value["constraints"][1]["reason_code"] = "not-run"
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

    def test_unsupported_applicability_is_not_feasible(self):
        value = copy.deepcopy(self.fixture)
        value["applicability"] = "unsupported"
        self.assertEqual(derive_disposition(value), "incomplete")

    def test_missing_required_constraint_is_invalid_input(self):
        value = copy.deepcopy(self.fixture)
        for constraint in value["constraints"]:
            constraint["required"] = False
        self.assertEqual(derive_disposition(value), "invalid_input")

    def test_optional_violation_does_not_override_required_results(self):
        value = copy.deepcopy(self.fixture)
        value["constraints"][1]["required"] = False
        value["constraints"][1]["outcome"] = "violated_within_model"
        self.assertEqual(
            derive_disposition(value),
            "model_feasible_within_declared_envelope",
        )

    def test_cli_receipt_matches_independent_disposition(self):
        if self.receipt is None:
            self.skipTest("CLI receipt not supplied by the exact-head workflow")
        self.assertEqual(
            self.receipt["receipt_schema_id"],
            "urn:luminous:symtropy:maritime-run-evidence-validation-receipt:1",
        )
        self.assertEqual(self.receipt["receipt_schema_version"], 1)
        self.assertEqual(
            self.receipt["run_evidence_schema_id"],
            self.fixture["schema_id"],
        )
        self.assertEqual(
            self.receipt["run_evidence_schema_version"],
            self.fixture["schema_version"],
        )
        self.assertEqual(
            self.receipt["canonicalization_profile"],
            self.fixture["canonicalization_profile"],
        )
        self.assertEqual(
            set(self.receipt),
            set(self.receipt_schema["required"]),
        )
        self.assertEqual(self.receipt["run_id"], self.fixture["run_id"])
        self.assertEqual(
            self.receipt["disposition"],
            derive_disposition(self.fixture),
        )
        self.assertEqual(
            self.receipt["claim_ceiling"],
            "MODEL_RESULT_ONLY_NO_ACTION_AUTHORITY",
        )
        self.assertRegex(self.receipt["run_evidence_sha256"], r"^[0-9a-f]{64}$")

    def test_receipt_schema_is_strict_and_declares_all_receipt_fields(self):
        self.assertEqual(
            self.receipt_schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema",
        )
        self.assertIs(self.receipt_schema["additionalProperties"], False)
        self.assertEqual(
            set(self.receipt_schema["required"]),
            {
                "receipt_schema_id",
                "receipt_schema_version",
                "run_evidence_schema_id",
                "run_evidence_schema_version",
                "canonicalization_profile",
                "run_id",
                "disposition",
                "run_evidence_sha256",
                "claim_ceiling",
            },
        )

    def test_python_jcs_orders_nested_objects_and_arrays_by_utf16_keys(self):
        value = {
            "\\ue000": 1,
            "😀": 2,
            "items": [{"b": 2, "a": 1}, False],
        }
        self.assertEqual(
            canonical_jcs(value),
            "{\"😀\":2,\"items\":[{\"a\":1,\"b\":2},false],\"\":1}",
        )

    def test_python_jcs_rejects_negative_fractional_and_unsafe_numbers(self):
        for value in (-1, 1.5, 9_007_199_254_740_992):
            with self.subTest(value=value):
                with self.assertRaises(ValueError):
                    canonical_jcs(value)

    def test_cli_digest_matches_independent_compact_json_encoding(self):
        if self.receipt is None:
            self.skipTest("CLI receipt not supplied by the exact-head workflow")
        encoded = canonical_jcs(self.fixture).encode("utf-8")
        self.assertEqual(
            self.receipt["run_evidence_sha256"],
            hashlib.sha256(encoded).hexdigest(),
        )


if __name__ == "__main__":
    unittest.main()
