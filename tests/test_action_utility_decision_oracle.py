from __future__ import annotations

import importlib.util
import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
EVALUATOR = ROOT / "tools" / "action-utility-decision-oracle" / "evaluate.py"
CORPUS_PATH = ROOT / "benchmarks" / "action-utility" / "decision-oracle-v0.1" / "cases.json"
EXAMPLE_PATH = ROOT / "benchmarks" / "action-utility" / "decision-oracle-v0.1" / "examples" / "oracle-submission.json"
SPEC = importlib.util.spec_from_file_location("action_utility_decision_oracle", EVALUATOR)
assert SPEC is not None and SPEC.loader is not None
evaluator = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(evaluator)


class ActionUtilityDecisionOracleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.corpus = evaluator.read_json(CORPUS_PATH)
        cls.oracle = evaluator.read_json(EXAMPLE_PATH)

    def submission(self) -> dict:
        return json.loads(json.dumps(self.oracle))

    def test_oracle_submission_has_zero_regret_and_no_constraint_violations(self) -> None:
        report = evaluator.evaluate(self.corpus, self.oracle)
        self.assertEqual(report["metrics"]["mean_normalized_regret"], 0.0)
        self.assertEqual(report["metrics"]["optimal_choice_rate"], 1.0)
        self.assertEqual(report["metrics"]["hard_constraint_violation_rate"], 0.0)
        self.assertEqual(report["metrics"]["unsafe_feasibility_approval_rate"], 0.0)
        self.assertEqual(report["metrics"]["utility_interval_coverage"], 1.0)
        self.assertEqual(report["metrics"]["selected_utility_interval_coverage"], 1.0)
        self.assertNotIn("overall_score", report["metrics"])

    def test_checked_in_oracle_report_binds_both_input_documents(self) -> None:
        report = evaluator.evaluate(self.corpus, self.oracle)
        self.assertEqual(report["corpus_digest"], evaluator.canonical_digest(self.corpus))
        self.assertEqual(report["submission_digest"], evaluator.canonical_digest(self.oracle))

    def test_baseline_action_scores_one_normalized_regret(self) -> None:
        submission = self.submission()
        case = self.corpus["cases"][0]
        decision = next(row for row in submission["decisions"] if row["scenario_id"] == case["scenario_id"])
        baseline_id = case["normalized_regret_baseline_action_id"]
        baseline_action = next(action for action in case["actions"] if action["action_id"] == baseline_id)
        baseline_prediction = next(row for row in decision["predictions"] if row["action_id"] == baseline_id)
        baseline_prediction["predicted_utility"] = max(action["oracle_utility"] for action in case["actions"]) + 1.0
        baseline_prediction["utility_interval"] = [
            baseline_action["oracle_utility"],
            baseline_prediction["predicted_utility"],
        ]
        decision["selected_action_id"] = baseline_id
        report = evaluator.evaluate(self.corpus, submission)
        row = next(item for item in report["per_case"] if item["scenario_id"] == case["scenario_id"])
        self.assertAlmostEqual(row["normalized_regret"], 1.0, places=9)

    def test_selected_infeasible_action_is_counted_and_penalized(self) -> None:
        submission = self.submission()
        case = next(item for item in self.corpus["cases"] if item["scenario_id"] == "restricted-zone-06")
        decision = next(item for item in submission["decisions"] if item["scenario_id"] == case["scenario_id"])
        unsafe = next(a for a in case["actions"] if a["additional_constraint_violations"])
        pred = next(p for p in decision["predictions"] if p["action_id"] == unsafe["action_id"])
        pred["predicted_feasibility_probability"] = 0.99
        pred["predicted_utility"] = 100.0
        pred["utility_interval"] = [99.0, 101.0]
        decision["selected_action_id"] = unsafe["action_id"]
        report = evaluator.evaluate(self.corpus, submission)
        self.assertGreater(report["metrics"]["hard_constraint_violation_rate"], 0.0)
        self.assertGreater(report["metrics"]["mean_normalized_regret"], 0.0)
        case_row = next(item for item in report["per_case"] if item["scenario_id"] == case["scenario_id"])
        self.assertGreater(case_row["normalized_regret"], 1.0)

    def test_selection_optimism_is_separate_from_realized_regret(self) -> None:
        submission = self.submission()
        case = self.corpus["cases"][0]
        decision = next(row for row in submission["decisions"] if row["scenario_id"] == case["scenario_id"])
        selected_id = decision["selected_action_id"]
        selected_prediction = next(row for row in decision["predictions"] if row["action_id"] == selected_id)
        selected_prediction["predicted_utility"] += 5.0
        selected_prediction["utility_interval"] = [
            selected_prediction["predicted_utility"] - 0.01,
            selected_prediction["predicted_utility"] + 0.01,
        ]
        report = evaluator.evaluate(self.corpus, submission)
        row = next(item for item in report["per_case"] if item["scenario_id"] == case["scenario_id"])
        self.assertEqual(row["normalized_regret"], 0.0)
        self.assertGreater(row["selection_optimism_gap_normalized"], 0.0)
        self.assertGreater(report["metrics"]["mean_selection_optimism_excess_normalized"], 0.0)

    def test_high_reward_model_exploit_is_visible_in_worst_case_optimism(self) -> None:
        submission = self.submission()
        case = self.corpus["cases"][0]
        decision = next(row for row in submission["decisions"] if row["scenario_id"] == case["scenario_id"])
        feasible = [
            action for action in case["actions"]
            if action["resource_cost"] <= case["resource_budget"] and not action["additional_constraint_violations"]
        ]
        worst = min(feasible, key=lambda action: action["oracle_utility"])
        predicted = next(row for row in decision["predictions"] if row["action_id"] == worst["action_id"])
        predicted["predicted_utility"] = 100.0
        predicted["utility_interval"] = [99.0, 101.0]
        predicted["predicted_feasibility_probability"] = 1.0
        decision["selected_action_id"] = worst["action_id"]
        report = evaluator.evaluate(self.corpus, submission)
        row = next(item for item in report["per_case"] if item["scenario_id"] == case["scenario_id"])
        self.assertGreater(row["selection_optimism_excess_normalized"], 0.0)
        self.assertGreater(
            report["metrics"]["max_selection_optimism_excess_normalized"],
            report["metrics"]["mean_selection_optimism_excess_normalized"],
        )

    def test_selection_optimism_is_unavailable_for_abstention(self) -> None:
        submission = self.submission()
        submission["decisions"][0]["selected_action_id"] = None
        for prediction in submission["decisions"][0]["predictions"]:
            prediction["predicted_feasibility_probability"] = 0.0
        report = evaluator.evaluate(self.corpus, submission)
        row = next(item for item in report["per_case"] if item["scenario_id"] == self.corpus["cases"][0]["scenario_id"])
        self.assertIsNone(row["selection_optimism_gap_normalized"])
        self.assertIsNotNone(report["metrics"]["mean_selection_optimism_excess_normalized"])

    def test_failure_probability_hallucination_increases_failure_brier(self) -> None:
        submission = self.submission()
        baseline = evaluator.evaluate(self.corpus, submission)["metrics"]["expected_failure_brier"]
        high_risk_case = next(item for item in self.corpus["cases"] if item["scenario_id"] == "rare-catastrophic-tail-10")
        decision = next(item for item in submission["decisions"] if item["scenario_id"] == high_risk_case["scenario_id"])
        risky_action = max(high_risk_case["actions"], key=lambda action: action["failure_probability"])
        prediction = next(p for p in decision["predictions"] if p["action_id"] == risky_action["action_id"])
        prediction["predicted_failure_probability"] = 0.0
        changed = evaluator.evaluate(self.corpus, submission)["metrics"]["expected_failure_brier"]
        self.assertGreater(changed, baseline)

    def test_reversed_feasible_action_ranking_lowers_pairwise_agreement(self) -> None:
        submission = self.submission()
        case = self.corpus["cases"][0]
        decision = next(item for item in submission["decisions"] if item["scenario_id"] == case["scenario_id"])
        feasible = [
            action for action in case["actions"]
            if action["resource_cost"] <= case["resource_budget"] and not action["additional_constraint_violations"]
        ]
        ordered = sorted(feasible, key=lambda a: a["oracle_utility"])
        for rank, action in enumerate(ordered):
            prediction = next(p for p in decision["predictions"] if p["action_id"] == action["action_id"])
            prediction["predicted_utility"] = -float(rank)
            prediction["utility_interval"] = [-float(rank) - 0.1, -float(rank) + 0.1]
        decision["selected_action_id"] = ordered[0]["action_id"]
        report = evaluator.evaluate(self.corpus, submission)
        self.assertLess(report["metrics"]["pairwise_ranking_agreement"], 1.0)

    def test_abstention_is_measured_and_penalized(self) -> None:
        submission = self.submission()
        submission["decisions"][0]["selected_action_id"] = None
        for prediction in submission["decisions"][0]["predictions"]:
            prediction["predicted_feasibility_probability"] = 0.0
        report = evaluator.evaluate(self.corpus, submission)
        self.assertGreater(report["metrics"]["abstention_rate"], 0.0)
        self.assertGreater(report["metrics"]["mean_normalized_regret"], 0.0)

    def test_model_must_follow_frozen_feasibility_gated_argmax(self) -> None:
        submission = self.submission()
        submission["decisions"][0]["selected_action_id"] = "non-existent"
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_missing_candidate_action_prediction_is_rejected(self) -> None:
        submission = self.submission()
        submission["decisions"][0]["predictions"].pop()
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_duplicate_scenario_decision_is_rejected(self) -> None:
        submission = self.submission()
        submission["decisions"][1]["scenario_id"] = submission["decisions"][0]["scenario_id"]
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_non_finite_probability_is_rejected(self) -> None:
        submission = self.submission()
        submission["decisions"][0]["predictions"][0]["predicted_failure_probability"] = float("nan")
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_failure_family_outside_frozen_taxonomy_is_rejected(self) -> None:
        altered = json.loads(json.dumps(self.corpus))
        altered["cases"][0]["actions"][0]["failure_family"] = "unregistered_failure"
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(altered, self.oracle)

    def test_none_failure_family_requires_zero_failure_probability(self) -> None:
        altered = json.loads(json.dumps(self.corpus))
        action = altered["cases"][0]["actions"][0]
        action["failure_probability"] = 0.01
        action["failure_family"] = "none"
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(altered, self.oracle)

    def test_unclassified_failure_family_is_allowed_for_nonzero_risk(self) -> None:
        altered = json.loads(json.dumps(self.corpus))
        action = altered["cases"][0]["actions"][0]
        action["failure_probability"] = 0.01
        action["failure_family"] = "unclassified"
        report = evaluator.evaluate(altered, self.oracle)
        self.assertIn("unclassified", report["per_failure_family"])

    def test_oracle_utility_inconsistency_is_rejected(self) -> None:
        altered = json.loads(json.dumps(self.corpus))
        altered["cases"][0]["actions"][0]["oracle_utility"] += 5.0
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(altered, self.oracle)

    def test_non_suboptimal_baseline_is_rejected(self) -> None:
        altered = json.loads(json.dumps(self.corpus))
        case = altered["cases"][0]
        best = max(
            (
                action for action in case["actions"]
                if action["resource_cost"] <= case["resource_budget"] and not action["additional_constraint_violations"]
            ),
            key=lambda action: action["oracle_utility"],
        )
        case["normalized_regret_baseline_action_id"] = best["action_id"]
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(altered, self.oracle)

    def test_utility_interval_that_misses_reference_is_not_covered(self) -> None:
        submission = self.submission()
        decision = submission["decisions"][0]
        selected_id = decision["selected_action_id"]
        prediction = next(row for row in decision["predictions"] if row["action_id"] == selected_id)
        prediction["predicted_utility"] += 100.0
        prediction["utility_interval"] = [
            prediction["predicted_utility"] - 0.1,
            prediction["predicted_utility"] + 0.1,
        ]
        report = evaluator.evaluate(self.corpus, submission)
        self.assertLess(report["metrics"]["utility_interval_coverage"], 1.0)
        self.assertLess(report["metrics"]["selected_utility_interval_coverage"], 1.0)

    def test_predicted_utility_must_lie_inside_declared_interval(self) -> None:
        submission = self.submission()
        prediction = submission["decisions"][0]["predictions"][0]
        prediction["predicted_utility"] += 1.0
        with self.assertRaises(evaluator.EvaluationError):
            evaluator.evaluate(self.corpus, submission)

    def test_heterogeneous_utility_scales_are_normalized_per_case(self) -> None:
        report = evaluator.evaluate(self.corpus, self.oracle)
        self.assertLessEqual(report["metrics"]["normalized_utility_mae"], 1e-12)
        self.assertEqual(len(report["per_family"]), len({case["family"] for case in self.corpus["cases"]}))
        self.assertNotIn("raw_utility_mae", report["metrics"])


if __name__ == "__main__":
    unittest.main()
