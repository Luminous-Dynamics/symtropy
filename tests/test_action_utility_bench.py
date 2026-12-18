from __future__ import annotations

import importlib.util
import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
EVALUATOR = ROOT / "tools" / "action-utility-bench" / "evaluate.py"
CASES_PATH = ROOT / "benchmarks" / "action-utility" / "analytic-oracle-v0.1" / "cases.json"
ORACLE_PATH = ROOT / "benchmarks" / "action-utility" / "analytic-oracle-v0.1" / "examples" / "oracle-predictions.json"
SPEC = importlib.util.spec_from_file_location("action_utility_evaluator", EVALUATOR)
assert SPEC is not None and SPEC.loader is not None
evaluator = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(evaluator)


class ActionUtilityEvaluatorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.corpus = evaluator.read_json(CASES_PATH)
        cls.oracle_submission = evaluator.read_json(ORACLE_PATH)

    def mutate_submission(self) -> dict:
        return json.loads(json.dumps(self.oracle_submission))

    def test_oracle_submission_has_zero_regret_and_exact_separate_metrics(self) -> None:
        report = evaluator.evaluate(self.corpus, self.oracle_submission)
        metrics = report["metrics"]
        self.assertEqual(metrics["mean_top1_regret"], 0.0)
        self.assertEqual(metrics["top1_optimal_rate"], 1.0)
        self.assertEqual(metrics["oracle_best_in_predicted_top2_rate"], 1.0)
        self.assertEqual(metrics["pairwise_ranking_accuracy"], 1.0)
        self.assertEqual(metrics["action_utility_mae"], 0.0)
        self.assertEqual(metrics["utility_interval_coverage"], 1.0)
        self.assertEqual(metrics["collision_probability_brier"], 0.0)
        self.assertNotIn("overall_score", metrics)

    def test_reversing_action_scores_increases_regret(self) -> None:
        submission = self.mutate_submission()
        decision = submission["decisions"][0]
        values = {row["action_id"]: row["predicted_utility"] for row in decision["actions"]}
        for row in decision["actions"]:
            row["predicted_utility"] = 1.0 - values[row["action_id"]]
        report = evaluator.evaluate(self.corpus, submission)
        self.assertGreater(report["metrics"]["mean_top1_regret"], 0.0)
        self.assertLess(report["metrics"]["top1_optimal_rate"], 1.0)

    def test_additive_score_shift_changes_utility_error_not_action_ranking(self) -> None:
        submission = self.mutate_submission()
        for decision in submission["decisions"]:
            for action in decision["actions"]:
                action["predicted_utility"] = min(1.0, action["predicted_utility"] + 0.05)
        report = evaluator.evaluate(self.corpus, submission)
        self.assertEqual(report["metrics"]["mean_top1_regret"], 0.0)
        self.assertEqual(report["metrics"]["top1_optimal_rate"], 1.0)
        self.assertGreater(report["metrics"]["action_utility_mae"], 0.0)

    def test_candidate_and_prediction_order_permutations_do_not_change_result(self) -> None:
        original = evaluator.evaluate(self.corpus, self.oracle_submission)
        corpus = json.loads(json.dumps(self.corpus))
        submission = self.mutate_submission()
        for case in corpus["cases"]:
            case["candidate_actions"].reverse()
        for decision in submission["decisions"]:
            decision["actions"].reverse()
        permuted = evaluator.evaluate(corpus, submission)
        self.assertEqual(original["metrics"]["mean_top1_regret"], permuted["metrics"]["mean_top1_regret"])
        self.assertEqual(original["metrics"]["pairwise_ranking_accuracy"], permuted["metrics"]["pairwise_ranking_accuracy"])

    def test_submission_rejects_missing_decision(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"].pop()
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_duplicate_decision(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"].append(dict(submission["decisions"][0]))
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_unknown_decision(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["decision_id"] = "unknown-decision"
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_mismatched_observation_prefix(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["observation_prefix_digest"] = "0" * 64
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_candidate_set_digest_mismatch(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["candidate_set_digest"] = "0" * 64
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_missing_action(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["actions"].pop()
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_duplicate_action(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["actions"].append(dict(submission["decisions"][0]["actions"][0]))
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_non_finite_and_out_of_scale_utility(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["actions"][0]["predicted_utility"] = float("nan")
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)
        submission = self.mutate_submission()
        submission["decisions"][0]["actions"][0]["predicted_utility"] = 1.2
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_invalid_utility_intervals(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["actions"][0]["utility_interval"] = [0.8, 0.2]
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_invalid_collision_probability(self) -> None:
        submission = self.mutate_submission()
        submission["decisions"][0]["actions"][0]["predicted_outcomes"][0]["predicted_value"] = 1.5
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_submission_rejects_extra_fields_and_outcome_ids(self) -> None:
        submission = self.mutate_submission()
        submission["oracle_truth"] = True
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)
        submission = self.mutate_submission()
        submission["decisions"][0]["actions"][0]["predicted_outcomes"][0]["outcome_id"] = "oracle_collision_label"
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_report_binds_exact_corpus_and_submission_bytes(self) -> None:
        report = evaluator.evaluate(self.corpus, self.oracle_submission)
        self.assertEqual(report["corpus_digest"], evaluator.digest(self.corpus))
        self.assertEqual(report["submission_digest"], evaluator.digest(self.oracle_submission))

    def test_tie_aware_ranking_gives_half_credit_to_predicted_tie(self) -> None:
        oracle = {
            "a": {"oracle_utility": 0.9},
            "b": {"oracle_utility": 0.5},
        }
        predicted = {
            "a": {"predicted_utility": 0.7},
            "b": {"predicted_utility": 0.7},
        }
        accuracy, count = evaluator.pairwise_ranking_accuracy(oracle, predicted, 1e-12)
        self.assertEqual(count, 1)
        self.assertEqual(accuracy, 0.5)

    def test_worst_family_regret_is_reported_not_hidden(self) -> None:
        report = evaluator.evaluate(self.corpus, self.oracle_submission)
        family_regrets = [value["mean_top1_regret"] for value in report["per_family"].values()]
        self.assertEqual(report["metrics"]["worst_family_mean_top1_regret"], max(family_regrets))


if __name__ == "__main__":
    unittest.main()
