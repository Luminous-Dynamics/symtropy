# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
import copy
import math
import pathlib
import random
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE))

from uncertainty_decision import (
    aggregate_standard_uncertainty,
    conformity_interval_decision,
    evaluate_case,
    make_synthetic_case,
    validate_correlation_matrix,
)

SIGMAS = [0.0001, 0.0002, 0.0003]
IDENTITY = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]
ONES = [[1.0,1.0,1.0],[1.0,1.0,1.0],[1.0,1.0,1.0]]
PARTIAL = [[1.0,0.5,0.0],[0.5,1.0,0.0],[0.0,0.0,1.0]]


def declared(matrix):
    return {
        "policy": "DECLARED_CORRELATION_MATRIX",
        "matrix": matrix,
        "evidence_ref": "metrology-model://tolerance-lab/correlation-v1",
        "model_revision": "corr-v1",
    }


class CorrelationAggregationTests(unittest.TestCase):
    def test_unknown_correlation_uses_cauchy_schwarz_upper_bound(self):
        result = aggregate_standard_uncertainty(
            SIGMAS, {"policy": "UNKNOWN_USE_CAUCHY_UPPER_BOUND"}
        )
        self.assertAlmostEqual(result["standard_uncertainty"], 0.0006)
        self.assertEqual(result["aggregation"], "CAUCHY_SCHWARZ_UPPER_BOUND")

    def test_independent_declared_correlation_uses_rss(self):
        result = aggregate_standard_uncertainty(SIGMAS, declared(IDENTITY))
        self.assertAlmostEqual(result["standard_uncertainty"], math.sqrt(0.00000014))
        self.assertEqual(result["aggregation"], "DECLARED_CORRELATION_COVARIANCE")

    def test_perfect_positive_correlation_matches_cauchy_upper_bound(self):
        result = aggregate_standard_uncertainty(SIGMAS, declared(ONES))
        self.assertAlmostEqual(result["standard_uncertainty"], sum(SIGMAS))

    def test_partial_correlation_uses_cross_terms(self):
        result = aggregate_standard_uncertainty(SIGMAS, declared(PARTIAL))
        self.assertAlmostEqual(result["standard_uncertainty"], 0.0004)

    def test_seeded_psd_matrices_match_direct_quadratic_form(self):
        rng = random.Random(20261217)
        for case_index in range(100):
            a = [[rng.uniform(-1.0, 1.0) for _ in range(3)] for _ in range(3)]
            covariance = [
                [sum(a[i][k] * a[j][k] for k in range(3)) for j in range(3)]
                for i in range(3)
            ]
            scales = [math.sqrt(covariance[i][i]) for i in range(3)]
            matrix = [
                [covariance[i][j] / (scales[i] * scales[j]) for j in range(3)]
                for i in range(3)
            ]
            expected_variance = sum(
                SIGMAS[i] * matrix[i][j] * SIGMAS[j]
                for i in range(3) for j in range(3)
            )
            actual = aggregate_standard_uncertainty(SIGMAS, declared(matrix))
            with self.subTest(case=case_index):
                self.assertAlmostEqual(
                    actual["standard_uncertainty"],
                    math.sqrt(expected_variance),
                    places=12,
                )

    def test_matrix_must_be_symmetric(self):
        bad = [[1.0,0.5,0.0],[0.2,1.0,0.0],[0.0,0.0,1.0]]
        with self.assertRaisesRegex(ValueError, "NOT_SYMMETRIC"):
            validate_correlation_matrix(bad)

    def test_matrix_diagonal_must_be_one(self):
        bad = [[0.9,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]
        with self.assertRaisesRegex(ValueError, "DIAGONAL_NOT_ONE"):
            validate_correlation_matrix(bad)

    def test_non_psd_correlation_matrix_rejected(self):
        bad = [[1.0,1.0,1.0],[1.0,1.0,-1.0],[1.0,-1.0,1.0]]
        with self.assertRaisesRegex(ValueError, "NOT_PSD"):
            validate_correlation_matrix(bad)

    def test_out_of_range_correlation_rejected(self):
        bad = [[1.0,1.01,0.0],[1.01,1.0,0.0],[0.0,0.0,1.0]]
        with self.assertRaisesRegex(ValueError, "OUT_OF_RANGE|NOT_PSD"):
            validate_correlation_matrix(bad)

    def test_nonfinite_correlation_rejected(self):
        bad = [[1.0,float("nan"),0.0],[float("nan"),1.0,0.0],[0.0,0.0,1.0]]
        with self.assertRaisesRegex(ValueError, "NONFINITE"):
            validate_correlation_matrix(bad)

    def test_unknown_policy_cannot_smuggle_a_matrix(self):
        with self.assertRaisesRegex(ValueError, "HAS_DECLARED_FIELDS"):
            aggregate_standard_uncertainty(SIGMAS, {
                "policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND", "matrix":IDENTITY
            })

    def test_declared_matrix_requires_evidence_reference(self):
        model = declared(IDENTITY); model["evidence_ref"] = ""
        with self.assertRaisesRegex(ValueError, "EVIDENCE_REF_MISSING"):
            aggregate_standard_uncertainty(SIGMAS, model)

    def test_declared_matrix_requires_revision(self):
        model = declared(IDENTITY); model["model_revision"] = ""
        with self.assertRaisesRegex(ValueError, "MODEL_REVISION_MISSING"):
            aggregate_standard_uncertainty(SIGMAS, model)

    def test_unsupported_policy_rejected(self):
        with self.assertRaisesRegex(ValueError, "POLICY_UNSUPPORTED"):
            aggregate_standard_uncertainty(SIGMAS, {"policy":"ASSUME_INDEPENDENT"})

    def test_negative_or_boolean_sigma_rejected(self):
        with self.assertRaisesRegex(ValueError, "UNCERTAINTY_INVALID"):
            aggregate_standard_uncertainty([0.1, True, 0.2], {"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"})

    def test_aggregated_uncertainty_overflow_rejected(self):
        with self.assertRaisesRegex(ValueError, "AGGREGATED_UNCERTAINTY_NONFINITE"):
            aggregate_standard_uncertainty([1e308, 1e308, 1e308], {"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"})

    def test_expanded_interval_overflow_rejected(self):
        with self.assertRaisesRegex(ValueError, "DECISION_INTERVAL_NONFINITE"):
            conformity_interval_decision(1e308, 1e308, 1e308)


class ConformityIntervalTests(unittest.TestCase):
    def test_confirmed_conforming_with_guard_band(self):
        result = conformity_interval_decision(0.0002,0.0013,0.0007)
        self.assertEqual(result["decision"],"CONFIRMED_CONFORMING")

    def test_indeterminate_when_interval_crosses_limit(self):
        result = conformity_interval_decision(0.0002,0.0013,0.0012)
        self.assertEqual(result["decision"],"INDETERMINATE")

    def test_confirmed_nonconforming_when_interval_is_outside(self):
        result = conformity_interval_decision(0.0026,0.0013,0.0012)
        self.assertEqual(result["decision"],"CONFIRMED_NONCONFORMING")

    def test_upper_interval_equal_to_limit_is_conforming(self):
        result = conformity_interval_decision(0.0008,0.0010,0.0002)
        self.assertEqual(result["decision"],"CONFIRMED_CONFORMING")

    def test_lower_interval_equal_to_limit_remains_indeterminate(self):
        result = conformity_interval_decision(0.0012,0.0010,0.0002)
        self.assertEqual(result["decision"],"INDETERMINATE")

    def test_zero_uncertainty_reduces_to_nominal_comparison(self):
        self.assertEqual(conformity_interval_decision(0.0009,0.001,0.0)["decision"],"CONFIRMED_CONFORMING")
        self.assertEqual(conformity_interval_decision(0.0011,0.001,0.0)["decision"],"CONFIRMED_NONCONFORMING")

    def test_invalid_interval_inputs_rejected(self):
        for args in ((float("nan"),0.1,0.1),(0.0,0.0,0.1),(0.0,0.1,-0.1)):
            with self.subTest(args=args), self.assertRaises(ValueError):
                conformity_interval_decision(*args)

    def test_oversized_integer_input_is_rejected_without_exception_escape(self):
        with self.assertRaises(ValueError):
            conformity_interval_decision(10**10000, 0.1, 0.1)


class IntegratedCaseTests(unittest.TestCase):
    def test_unknown_correlation_defers_instead_of_assuming_rss(self):
        case=make_synthetic_case(
            "UNKNOWN-CORR",deviation_x=0.0002,tolerance=0.0013,
            correlation_model={"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"}
        )
        result=evaluate_case(case)
        self.assertEqual(result.overall_decision,"INDETERMINATE")

    def test_evidenced_independent_correlation_can_confirm_conformity(self):
        case=make_synthetic_case(
            "DECLARED-INDEPENDENT",deviation_x=0.0002,tolerance=0.0013,
            correlation_model=declared(IDENTITY)
        )
        result=evaluate_case(case)
        self.assertEqual(result.overall_decision,"CONFIRMED_CONFORMING")

    def test_perfectly_correlated_case_remains_indeterminate(self):
        case=make_synthetic_case(
            "DECLARED-CORRELATED",deviation_x=0.0002,tolerance=0.0013,
            correlation_model=declared(ONES)
        )
        result=evaluate_case(case)
        self.assertEqual(result.overall_decision,"INDETERMINATE")

    def test_nonconforming_axis_dominates_overall_decision(self):
        case=make_synthetic_case(
            "ONE-AXIS-FAIL",deviation_x=0.0026,tolerance=0.0013,
            correlation_model=declared(IDENTITY)
        )
        result=evaluate_case(case)
        self.assertEqual(result.overall_decision,"CONFIRMED_NONCONFORMING")

    def test_reference_multiplier_must_not_claim_probability(self):
        case=make_synthetic_case(
            "BAD-PROBABILITY",deviation_x=0.0,tolerance=0.01,
            correlation_model={"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"}
        )
        case["decision_profile"]["coverage_probability"]=0.95
        self.assertEqual(evaluate_case(case).overall_decision,"INVALID")

    def test_owner_declared_coverage_requires_probability_and_refs(self):
        case=make_synthetic_case(
            "OWNER-COVERAGE",deviation_x=0.0,tolerance=0.01,
            correlation_model={"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"}
        )
        case["decision_profile"].update({
            "basis":"OWNER_DECLARED_COVERAGE","coverage_probability":0.95,
            "uncertainty_model_ref":"model://v1","coverage_evidence_ref":"evidence://v1"
        })
        result=evaluate_case(case)
        self.assertEqual(result.overall_decision,"CONFIRMED_CONFORMING")
        self.assertTrue(result.to_dict()["decision_support_only"])
        self.assertFalse(result.to_dict()["physical_conformity_established"])

    def test_missing_owner_coverage_evidence_invalid(self):
        case=make_synthetic_case(
            "OWNER-COVERAGE-MISSING",deviation_x=0.0,tolerance=0.01,
            correlation_model={"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"}
        )
        case["decision_profile"].update({"basis":"OWNER_DECLARED_COVERAGE","coverage_probability":0.95})
        self.assertEqual(evaluate_case(case).overall_decision,"INVALID")

    def test_bad_axis_order_invalid(self):
        case=make_synthetic_case(
            "BAD-AXIS",deviation_x=0.0,tolerance=0.01,
            correlation_model={"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"}
        )
        case["axes"].reverse()
        self.assertEqual(evaluate_case(case).overall_decision,"INVALID")

    def test_bad_stage_order_invalid(self):
        case=make_synthetic_case(
            "BAD-STAGE",deviation_x=0.0,tolerance=0.01,
            correlation_model={"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"}
        )
        case["axes"][0]["stages"].reverse()
        self.assertEqual(evaluate_case(case).overall_decision,"INVALID")

    def test_axis_decisions_are_noncompensatory(self):
        case=make_synthetic_case(
            "NON-COMPENSATORY",deviation_x=0.0,tolerance=0.0013,
            correlation_model=declared(IDENTITY)
        )
        case["axes"][1]["stages"][0]["deviation"]=0.0026
        result=evaluate_case(case)
        self.assertEqual(result.overall_decision,"CONFIRMED_NONCONFORMING")

    def test_expansion_factor_is_monotone_conservative(self):
        low=make_synthetic_case("LOW",deviation_x=0.0002,tolerance=0.0013,
            correlation_model=declared(IDENTITY),expansion_factor=1.0)
        high=copy.deepcopy(low); high["case_id"]="HIGH"; high["decision_profile"]["expansion_factor"]=4.0
        order={"CONFIRMED_CONFORMING":0,"INDETERMINATE":1,"CONFIRMED_NONCONFORMING":2}
        self.assertGreaterEqual(order[evaluate_case(high).axis_decisions[0]["decision"]],
                                order[evaluate_case(low).axis_decisions[0]["decision"]])

    def test_all_outputs_deny_action_authority(self):
        case=make_synthetic_case("NO-AUTHORITY",deviation_x=0.0,tolerance=0.01,
            correlation_model={"policy":"UNKNOWN_USE_CAUCHY_UPPER_BOUND"})
        result=evaluate_case(case).to_dict()
        self.assertTrue(result["decision_support_only"])
        self.assertFalse(result["action_authorized"])
        self.assertFalse(result["physical_conformity_established"])


if __name__ == "__main__":
    unittest.main()
