from __future__ import annotations

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
EVALUATOR = ROOT / "tools" / "mechanism-consistency-bench" / "evaluate.py"
CASES_PATH = ROOT / "benchmarks" / "action-utility" / "mechanism-consistency-v0.1" / "cases.json"
SPEC = importlib.util.spec_from_file_location("mechanism_consistency_evaluator", EVALUATOR)
assert SPEC is not None and SPEC.loader is not None
evaluator = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(evaluator)


class MechanismConsistencyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.cases = evaluator.read_json(CASES_PATH)

    def perfect_submission(self) -> dict:
        predictions = []
        for case in self.cases["cases"]:
            low = case["outcome_low"]
            high = case["outcome_high"]
            delta = case["true_delta"]
            predictions.append({
                "case_id": case["case_id"],
                "predicted_low": low,
                "predicted_high": high,
                "delta_interval": [delta - 1e-6, delta + 1e-6],
            })
        return {"schema_version":"0.1","model_id":"analytic-oracle","predictions":predictions}

    def test_oracle_predictions_score_perfectly_without_composite(self) -> None:
        report = evaluator.evaluate(self.cases, self.perfect_submission())
        self.assertEqual(report["disposition"], "COMPLETE")
        self.assertEqual(report["metrics"]["directional_accuracy"], 1.0)
        self.assertEqual(report["metrics"]["null_false_assertion_rate"], 0.0)
        self.assertNotIn("effect_size_mae", report["metrics"])
        self.assertTrue(all(
            row["effect_size_mae"] <= 1e-12
            for row in report["per_family"].values()
        ))
        self.assertEqual(report["metrics"]["contrast_interval_coverage"], 1.0)
        self.assertNotIn("overall_score", report["metrics"])

    def test_false_effect_on_null_case_is_detected(self) -> None:
        submission = self.perfect_submission()
        row = next(item for item in submission["predictions"] if item["case_id"] == "null-no-action-effect")
        row["predicted_high"] += 0.5
        report = evaluator.evaluate(self.cases, submission)
        self.assertGreater(report["metrics"]["null_false_assertion_rate"], 0.0)

    def test_reversed_action_response_reduces_directional_accuracy(self) -> None:
        submission = self.perfect_submission()
        row = next(item for item in submission["predictions"] if item["case_id"] == "linear-positive-continuous")
        row["predicted_low"], row["predicted_high"] = row["predicted_high"], row["predicted_low"]
        report = evaluator.evaluate(self.cases, submission)
        self.assertLess(report["metrics"]["directional_accuracy"], 1.0)

    def test_missing_prediction_is_rejected(self) -> None:
        submission = self.perfect_submission()
        submission["predictions"].pop()
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.cases, submission)

    def test_duplicate_prediction_is_rejected(self) -> None:
        submission = self.perfect_submission()
        submission["predictions"].append(dict(submission["predictions"][0]))
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.cases, submission)

    def test_non_finite_prediction_is_rejected(self) -> None:
        submission = self.perfect_submission()
        submission["predictions"][0]["predicted_high"] = float("nan")
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.cases, submission)

    def test_invalid_interval_is_rejected(self) -> None:
        submission = self.perfect_submission()
        submission["predictions"][0]["delta_interval"] = [2.0, 1.0]
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.cases, submission)

    def test_effect_size_error_is_not_pooled_across_heterogeneous_scales(self) -> None:
        report = evaluator.evaluate(self.cases, self.perfect_submission())
        self.assertNotIn("effect_size_mae", report["metrics"])
        self.assertIn("effect_size_mae", report["per_family"]["linear_monotone"])

    def test_extra_submission_fields_are_rejected(self) -> None:
        submission = self.perfect_submission()
        submission["unreviewed_score"] = 1.0
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.cases, submission)

    def test_extra_prediction_fields_are_rejected(self) -> None:
        submission = self.perfect_submission()
        submission["predictions"][0]["oracle_hint"] = 1.0
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.cases, submission)

    def test_corpus_rejects_declared_delta_that_disagrees_with_oracle(self) -> None:
        altered = json.loads(json.dumps(self.cases))
        altered["cases"][0]["true_delta"] += 1.0
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(altered, self.perfect_submission())

    def test_corpus_rejects_sign_that_disagrees_with_oracle(self) -> None:
        altered = json.loads(json.dumps(self.cases))
        altered["cases"][0]["expected_sign"] *= -1
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(altered, self.perfect_submission())

    def test_checked_in_oracle_submission_runs_end_to_end(self) -> None:
        submission_path = (
            ROOT / "benchmarks" / "action-utility" / "mechanism-consistency-v0.1"
            / "examples" / "oracle-predictions.json"
        )
        submission = evaluator.read_json(submission_path)
        report = evaluator.evaluate(self.cases, submission)
        self.assertEqual(report["model_id"], "analytic-reference-oracle")
        self.assertEqual(report["metrics"]["directional_accuracy"], 1.0)
        self.assertEqual(report["metrics"]["null_false_assertion_rate"], 0.0)
        self.assertTrue(all(
            row["effect_size_mae"] <= 1e-12
            for row in report["per_family"].values()
        ))
        self.assertEqual(report["metrics"]["contrast_interval_coverage"], 1.0)

    def test_report_binds_exact_corpus_and_submission(self) -> None:
        submission = self.perfect_submission()
        report = evaluator.evaluate(self.cases, submission)
        self.assertEqual(report["corpus_digest"], evaluator.canonical_digest(self.cases))
        self.assertEqual(report["submission_digest"], evaluator.canonical_digest(submission))
        changed = json.loads(json.dumps(submission))
        changed["model_id"] = "another-model"
        self.assertNotEqual(report["submission_digest"], evaluator.canonical_digest(changed))

    def test_public_case_ids_are_unique(self) -> None:
        case_ids = [row["case_id"] for row in self.cases["cases"]]
        self.assertEqual(len(case_ids), len(set(case_ids)))


if __name__ == "__main__":
    unittest.main()
