import copy
import json
import pathlib
import unittest

from tools.cofire_evidence_gate import evaluate_trial, audit_pair, GateInputError

ROOT = pathlib.Path(__file__).resolve().parents[1]
FIXTURE = json.loads((ROOT / "data/synthetic_cofire_pair.json").read_text())


def make_traceable_measured(trial):
    trial["evidence_class"] = "MEASURED"
    for i, record in enumerate(trial["measurements"].values(), start=1):
        record["calibration_status"] = "VALID"
        record["timestamp_utc"] = "2026-12-17T10:00:00Z"
        record["calibration_valid_until_utc"] = "2027-01-01T00:00:00Z"
        record["raw_data_sha256"] = f"{i:064x}"
    return trial


class CofireGateTests(unittest.TestCase):
    def test_synthetic_trial_never_claims_physical_pass(self):
        self.assertEqual(evaluate_trial(FIXTURE["candidate_bme"], FIXTURE["limits"])["gate"], "NON_PHYSICAL_EVIDENCE_ONLY")

    def test_missing_measurement_is_unresolved(self):
        trial = copy.deepcopy(FIXTURE["candidate_bme"])
        del trial["measurements"]["wrec_j_cm3"]
        result = evaluate_trial(trial, FIXTURE["limits"])
        self.assertEqual(result["gate"], "INDETERMINATE")

    def test_uncertainty_overlap_is_indeterminate(self):
        trial = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        trial["measurements"]["efficiency_pct"]["value"] = 94.1
        trial["measurements"]["efficiency_pct"]["u95"] = 0.5
        row = next(x for x in evaluate_trial(trial, FIXTURE["limits"])["decisions"] if x["metric"] == "efficiency_pct")
        self.assertEqual(row["status"], "INDETERMINATE")

    def test_wrong_unit_is_unresolved(self):
        trial = copy.deepcopy(FIXTURE["candidate_bme"])
        trial["measurements"]["wrec_j_cm3"]["unit"] = "Wh/kg"
        row = next(x for x in evaluate_trial(trial, FIXTURE["limits"])["decisions"] if x["metric"] == "wrec_j_cm3")
        self.assertEqual(row["status"], "UNRESOLVED")

    def test_fail_dominates_indeterminate(self):
        trial = copy.deepcopy(FIXTURE["candidate_bme"])
        trial["measurements"]["breakdown_field_kv_cm"]["value"] = 800
        self.assertEqual(evaluate_trial(trial, FIXTURE["limits"])["gate"], "FAIL")

    def test_missing_calibration_is_unresolved(self):
        trial = copy.deepcopy(FIXTURE["candidate_bme"])
        del trial["measurements"]["wrec_j_cm3"]["calibration_id"]
        self.assertEqual(evaluate_trial(trial, FIXTURE["limits"])["gate"], "INDETERMINATE")

    def test_empty_limits_rejected(self):
        with self.assertRaises(GateInputError):
            evaluate_trial(FIXTURE["candidate_bme"], {})

    def test_synthetic_pair_not_eligible_as_physical_comparison(self):
        result = audit_pair(FIXTURE["reference_pt"], FIXTURE["candidate_bme"])
        self.assertFalse(result["paired_comparison_eligible"])

    def test_protocol_mismatch_rejects_pair(self):
        ref = make_traceable_measured(copy.deepcopy(FIXTURE["reference_pt"]))
        cand = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        cand["protocol_id"] = "OTHER"
        self.assertFalse(audit_pair(ref, cand)["paired_comparison_eligible"])

    def test_matched_measured_pair_is_eligible(self):
        ref = make_traceable_measured(copy.deepcopy(FIXTURE["reference_pt"]))
        cand = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        result = audit_pair(ref, cand)
        self.assertTrue(result["paired_comparison_eligible"])
        delta = result["candidate_minus_reference"]["wrec_j_cm3"]
        self.assertAlmostEqual(delta["value"], -0.5)
        self.assertEqual(delta["unit"], "J/cm3")
        self.assertAlmostEqual(delta["conservative_difference_interval"][0], -1.1)
        self.assertAlmostEqual(delta["conservative_difference_interval"][1], 0.1)

    def test_different_batch_rejects_pair(self):
        ref = make_traceable_measured(copy.deepcopy(FIXTURE["reference_pt"]))
        cand = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        cand["batch_id"] = "OTHER_BATCH"
        self.assertFalse(audit_pair(ref, cand)["paired_comparison_eligible"])

    def test_measured_trial_with_traceable_records_can_meet_single_trial_limits(self):
        trial = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        self.assertEqual(evaluate_trial(trial, FIXTURE["limits"])["gate"], "THRESHOLDS_MET_MEASURED_TRIAL")

    def test_expired_calibration_is_unresolved(self):
        trial = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        trial["measurements"]["wrec_j_cm3"]["calibration_valid_until_utc"] = "2026-12-01T00:00:00Z"
        row = next(x for x in evaluate_trial(trial, FIXTURE["limits"])["decisions"] if x["metric"] == "wrec_j_cm3")
        self.assertEqual(row["status"], "UNRESOLVED")

    def test_naive_timestamp_is_unresolved(self):
        trial = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        trial["measurements"]["wrec_j_cm3"]["timestamp_utc"] = "2026-12-17T10:00:00"
        row = next(x for x in evaluate_trial(trial, FIXTURE["limits"])["decisions"] if x["metric"] == "wrec_j_cm3")
        self.assertEqual(row["status"], "UNRESOLVED")

    def test_missing_raw_digest_rejects_pair(self):
        ref = make_traceable_measured(copy.deepcopy(FIXTURE["reference_pt"]))
        cand = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        del cand["measurements"]["wrec_j_cm3"]["raw_data_sha256"]
        self.assertFalse(audit_pair(ref, cand)["paired_comparison_eligible"])

    def test_mismatched_paired_metric_units_reject_comparison(self):
        ref = make_traceable_measured(copy.deepcopy(FIXTURE["reference_pt"]))
        cand = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        cand["measurements"]["wrec_j_cm3"]["unit"] = "Wh/kg"
        result = audit_pair(ref, cand)
        self.assertFalse(result["paired_comparison_eligible"])
        self.assertTrue(any("unit mismatch" in x for x in result["mismatches"]))

    def test_boolean_numeric_value_is_not_traceable(self):
        ref = make_traceable_measured(copy.deepcopy(FIXTURE["reference_pt"]))
        cand = make_traceable_measured(copy.deepcopy(FIXTURE["candidate_bme"]))
        cand["measurements"]["wrec_j_cm3"]["value"] = True
        result = audit_pair(ref, cand)
        self.assertFalse(result["paired_comparison_eligible"])


if __name__ == "__main__":
    unittest.main()
