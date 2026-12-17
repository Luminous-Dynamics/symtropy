from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "analysis"))
from jonkershoek_one_step_baselines import run_benchmark  # noqa: E402

HEADER = "Date,Streamflow,Air Temperature,Rainfall,Relative Humidity,Soil Moisture 20cm,Soil Moisture 10cm,Soil Moisture 30cm,Wind Speed\n"


class OneStepBaselineTests(unittest.TestCase):
    def write_csv(self, body: str) -> Path:
        f = tempfile.NamedTemporaryFile("w", encoding="utf-8", newline="", delete=False)
        f.write(HEADER + body)
        f.close()
        self.addCleanup(lambda: Path(f.name).unlink(missing_ok=True))
        return Path(f.name)

    def test_training_mean_uses_only_pre_cutoff_rows(self):
        p = self.write_csv(
            "2021-12-31T22:00:00+02:00,1,NA,NA,NA,NA,NA,NA,NA\n"
            "2021-12-31T23:00:00+02:00,3,NA,NA,NA,NA,NA,NA,NA\n"
            "2022-01-01T00:00:00+02:00,5,NA,NA,NA,NA,NA,NA,NA\n"
            "2022-01-01T01:00:00+02:00,7,NA,NA,NA,NA,NA,NA,NA\n"
        )
        out = run_benchmark(p)
        self.assertEqual(out["training_reference"]["mean_flow_m3s"], 2.0)
        self.assertEqual(out["split"]["valid_training_flow_count"], 2)
        self.assertEqual(out["baselines"]["training_mean"]["n"], 2)

    def test_gaps_break_persistence_pairs(self):
        p = self.write_csv(
            "2021-12-31T23:00:00+02:00,2,NA,NA,NA,NA,NA,NA,NA\n"
            "2022-01-01T00:00:00+02:00,3,NA,NA,NA,NA,NA,NA,NA\n"
            "2022-01-01T02:00:00+02:00,4,NA,NA,NA,NA,NA,NA,NA\n"
        )
        out = run_benchmark(p)
        self.assertEqual(out["baselines"]["persistence_1h"]["n"], 1)
        self.assertEqual(out["baselines"]["seasonal_naive_24h"]["n"], 0)

    def test_daily_lag_requires_exact_24_hour_timestamp(self):
        p = self.write_csv(
            "2021-12-31T00:00:00+02:00,1,NA,NA,NA,NA,NA,NA,NA\n"
            "2022-01-01T00:00:00+02:00,2,NA,NA,NA,NA,NA,NA,NA\n"
        )
        out = run_benchmark(p)
        self.assertEqual(out["baselines"]["seasonal_naive_24h"]["n"], 1)
        self.assertEqual(out["baselines"]["seasonal_naive_24h"]["mae_m3s"], 1.0)

    def test_naive_timestamps_are_rejected(self):
        p = self.write_csv("2021-12-31T23:00:00,2,NA,NA,NA,NA,NA,NA,NA\n")
        with self.assertRaises(ValueError):
            run_benchmark(p)


if __name__ == "__main__":
    unittest.main()
