import importlib.util
import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE))
spec = importlib.util.spec_from_file_location("cassette_benchmark", HERE / "benchmark.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class BenchmarkTests(unittest.TestCase):
    def test_final_measurement_disagreement_is_detected(self):
        result = module.run_case(
            "FINAL_MEASUREMENT_DISAGREES_WITH_STACK",
            lambda manifest, observations: observations[-1]["pose"]["translation"].__setitem__(0, 0.007),
        )
        self.assertTrue(result["stage_only_baseline_accept"])
        self.assertEqual(result["srie_disposition"], "REJECT")
        self.assertIn("TRANSLATION_CHAIN_NOT_CLOSED_0", result["reason_codes"])

    def test_uncertainty_guard_catches_nominal_pass(self):
        result = module.run_case(
            "UNCERTAINTY_EXCEEDS_STAGE_BUDGET",
            lambda manifest, observations: observations[0]["uncertainty"]["matrix"][0].__setitem__(0, 1e-4),
        )
        self.assertTrue(result["stage_only_baseline_accept"])
        self.assertEqual(result["srie_disposition"], "REJECT")

    def test_frame_epoch_mismatch_defers(self):
        result = module.run_case(
            "FRAME_EPOCH_MISMATCH",
            lambda manifest, observations: observations[0]["frame"].__setitem__("frame_epoch", 8),
        )
        self.assertEqual(result["srie_disposition"], "DEFER")

    def test_valid_synthetic_chain_accepts(self):
        result = module.run_case("VALID_CHAIN", lambda manifest, observations: None)
        self.assertTrue(result["stage_only_baseline_accept"])
        self.assertEqual(result["srie_disposition"], "ACCEPT")

    def test_known_answer_summary_is_deterministic(self):
        report = module.build_report()
        self.assertEqual(report["summary"], {
            "stage_only_baseline_accepts": 4,
            "srie_accepts": 1,
            "srie_defers": 1,
            "srie_rejects": 2,
        })


if __name__ == "__main__":
    unittest.main()