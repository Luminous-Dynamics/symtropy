import copy
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from flowfield_reference import ContractError, context_digest, score_case


def base_case():
    context = {
        "case_id": "synthetic.single-rotor.roof-edge.v0",
        "aircraft_config_sha256": "1" * 64,
        "site_geometry_sha256": "2" * 64,
        "environment_sha256": "3" * 64,
        "measurement_profile_sha256": "4" * 64,
        "model_sha256": "5" * 64,
        "coordinate_frame": "site_local_ENU_v1",
        "vertical_datum": "synthetic_site_zero_v1",
        "time_basis": "monotonic_seconds_from_case_start",
        "velocity_unit": "m/s",
    }
    digest = context_digest(context)
    measurements = [
        {"sample_id": "p1-t0", "x_m": 1.0, "y_m": 0.0, "z_m": 1.5, "time_s": 0.0,
         "velocity_mps": [18.0, 0.0, 0.0], "uncertainty_mps": 0.2,
         "sensor_id": "synthetic-anemometer-01", "context_digest": digest},
        {"sample_id": "p2-t0", "x_m": 2.0, "y_m": 0.0, "z_m": 1.5, "time_s": 0.0,
         "velocity_mps": [10.0, 1.0, 0.0], "uncertainty_mps": 0.1,
         "sensor_id": "synthetic-anemometer-02", "context_digest": digest},
    ]
    predictions = [
        {"sample_id": "p1-t0", "x_m": 1.0, "y_m": 0.0, "z_m": 1.5, "time_s": 0.0,
         "velocity_mps": [18.0, 0.0, 0.0], "uncertainty_mps": 0.2,
         "model_output_id": "synthetic-output-01", "context_digest": digest},
        {"sample_id": "p2-t0", "x_m": 2.0, "y_m": 0.0, "z_m": 1.5, "time_s": 0.0,
         "velocity_mps": [10.0, 1.0, 0.0], "uncertainty_mps": 0.1,
         "model_output_id": "synthetic-output-02", "context_digest": digest},
    ]
    return {
        "context": context,
        "criterion": {"name": "example_design_caution_trigger", "threshold_mps": 15.42288,
                      "source": "FAA-derived example threshold; synthetic test only"},
        "measurements": measurements,
        "predictions": predictions,
    }


class FlowfieldReferenceTests(unittest.TestCase):
    def test_exact_match_has_zero_error_and_passes_synthetic_gate(self):
        result = score_case(base_case())
        self.assertTrue(result["hard_gate_pass"])
        self.assertEqual(result["prediction_coverage"], 1.0)
        self.assertEqual(result["vector_component_rmse_mps"], 0.0)
        self.assertEqual(result["criterion"]["false_safe_count"], 0)

    def test_definite_observed_exceedance_underpredicted_below_threshold_is_false_safe(self):
        case = base_case()
        case["predictions"][0]["velocity_mps"] = [14.0, 0.0, 0.0]
        case["predictions"][0]["uncertainty_mps"] = 0.2
        result = score_case(case)
        self.assertEqual(result["criterion"]["false_safe_count"], 1)
        self.assertFalse(result["hard_gate_pass"])

    def test_missing_prediction_is_unassessed_not_safe(self):
        case = base_case()
        case["predictions"] = case["predictions"][1:]
        result = score_case(case)
        self.assertEqual(result["missing_prediction_count"], 1)
        self.assertEqual(result["criterion"]["unassessed_observed_exceedance_count"], 1)
        self.assertEqual(result["criterion"]["false_safe_count"], 0)
        self.assertFalse(result["hard_gate_pass"])

    def test_prediction_interval_straddling_threshold_is_ambiguous_not_safe(self):
        case = base_case()
        case["predictions"][0]["velocity_mps"] = [15.4, 0.0, 0.0]
        case["predictions"][0]["uncertainty_mps"] = 0.2
        result = score_case(case)
        self.assertEqual(result["criterion"]["prediction_ambiguous_count"], 1)
        self.assertEqual(result["criterion"]["false_safe_count"], 0)
        self.assertFalse(result["hard_gate_pass"])

    def test_measurement_interval_straddling_threshold_fails_hard_gate(self):
        case = base_case()
        case["measurements"][0]["velocity_mps"] = [15.4, 0.0, 0.0]
        case["measurements"][0]["uncertainty_mps"] = 0.2
        result = score_case(case)
        self.assertEqual(result["criterion"]["measurement_ambiguous_count"], 1)
        self.assertFalse(result["hard_gate_pass"])

    def test_mismatched_context_digest_is_rejected(self):
        case = base_case()
        case["predictions"][0]["context_digest"] = "f" * 64
        with self.assertRaisesRegex(ContractError, "context_digest mismatch"):
            score_case(case)

    def test_mismatched_position_or_time_is_rejected_no_interpolation(self):
        case = base_case()
        case["predictions"][0]["z_m"] = 1.500001
        with self.assertRaisesRegex(ContractError, "mismatched z_m"):
            score_case(case)

    def test_duplicate_sample_id_is_rejected(self):
        case = base_case()
        case["measurements"].append(copy.deepcopy(case["measurements"][0]))
        with self.assertRaisesRegex(ContractError, "duplicate measurements sample_id"):
            score_case(case)

    def test_orphan_prediction_is_rejected(self):
        case = base_case()
        orphan = copy.deepcopy(case["predictions"][0])
        orphan["sample_id"] = "not-measured"
        case["predictions"].append(orphan)
        with self.assertRaisesRegex(ContractError, "orphan predictions"):
            score_case(case)

    def test_unknown_vertical_datum_is_rejected(self):
        case = base_case()
        case["context"]["vertical_datum"] = ""
        with self.assertRaisesRegex(ContractError, "vertical_datum must be named"):
            score_case(case)

    def test_non_finite_velocity_is_rejected(self):
        case = base_case()
        case["measurements"][0]["velocity_mps"][0] = float("nan")
        with self.assertRaisesRegex(ContractError, "must be finite"):
            score_case(case)

    def test_noncanonical_velocity_unit_is_rejected(self):
        case = base_case()
        case["context"]["velocity_unit"] = "mph"
        with self.assertRaisesRegex(ContractError, "canonical SI"):
            score_case(case)

    def test_result_is_invariant_to_input_order(self):
        case_a = base_case()
        case_b = base_case()
        case_b["measurements"].reverse()
        case_b["predictions"].reverse()
        self.assertEqual(score_case(case_a), score_case(case_b))


if __name__ == "__main__":
    unittest.main()
