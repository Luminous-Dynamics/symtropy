# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
import importlib.util
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("uncertainty_benchmark", HERE / "benchmark.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class BenchmarkTests(unittest.TestCase):
    def test_known_answer_decisions(self):
        report = module.run()
        self.assertEqual(
            [row["overall_decision"] for row in report["cases"]],
            ["INDETERMINATE", "CONFIRMED_CONFORMING", "INDETERMINATE", "CONFIRMED_NONCONFORMING"],
        )

    def test_unknown_correlation_not_less_than_independent_rss(self):
        values = module.run()["aggregates"]
        self.assertGreaterEqual(
            values["unknown_correlation_upper_bound_m"],
            values["independent_declared_rss_m"],
        )

    def test_perfect_positive_correlation_equals_upper_bound(self):
        values = module.run()["aggregates"]
        self.assertAlmostEqual(
            values["unknown_correlation_upper_bound_m"],
            values["perfect_positive_correlation_m"],
        )

    def test_unreferenced_rss_model_is_invalid(self):
        self.assertEqual(
            module.run()["unsupported_unreferenced_rss_model"]["decision"],
            "INVALID",
        )


if __name__ == "__main__":
    unittest.main()
