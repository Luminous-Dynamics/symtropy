from __future__ import annotations

import hashlib
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "analysis"))
from jonkershoek_snapshot_audit import audit_daily, audit_hourly, git_blob_sha1  # noqa: E402


class SnapshotAuditTests(unittest.TestCase):
    def write_temp(self, text: str) -> Path:
        handle = tempfile.NamedTemporaryFile("w", encoding="utf-8", newline="", delete=False)
        handle.write(text)
        handle.close()
        self.addCleanup(lambda: Path(handle.name).unlink(missing_ok=True))
        return Path(handle.name)

    def test_git_blob_sha1_uses_git_header(self):
        path = self.write_temp("abc")
        self.assertEqual(git_blob_sha1(path), hashlib.sha1(b"blob 3\0abc").hexdigest())

    def test_hourly_requires_timezone_aware_timestamps(self):
        path = self.write_temp(
            "Date,Streamflow,Air Temperature,Rainfall,Relative Humidity,Soil Moisture 20cm,Soil Moisture 10cm,Soil Moisture 30cm,Wind Speed\n"
            "2020-01-01T00:00:00,1,NA,NA,NA,NA,NA,NA,NA\n"
        )
        with self.assertRaises(ValueError):
            audit_hourly(path)

    def test_hourly_episodes_break_across_missing_values_and_gaps(self):
        path = self.write_temp(
            "Date,Streamflow,Air Temperature,Rainfall,Relative Humidity,Soil Moisture 20cm,Soil Moisture 10cm,Soil Moisture 30cm,Wind Speed\n"
            "2020-01-01T00:00:00+02:00,5,NA,NA,NA,NA,NA,NA,NA\n"
            "2020-01-01T01:00:00+02:00,6,NA,NA,NA,NA,NA,NA,NA\n"
            "2020-01-01T02:00:00+02:00,NA,NA,NA,NA,NA,NA,NA,NA\n"
            "2020-01-01T03:00:00+02:00,7,NA,NA,NA,NA,NA,NA,NA\n"
            "2020-01-01T05:00:00+02:00,8,NA,NA,NA,NA,NA,NA,NA\n"
        )
        result = audit_hourly(path)
        self.assertEqual(result["threshold_observations"], 4)
        self.assertEqual(len(result["observed_threshold_episodes"]), 3)
        self.assertEqual(result["observed_threshold_episodes"][0]["observations"], 2)
        self.assertEqual(result["missing_by_column"]["Streamflow"], 1)
        self.assertEqual(result["missing_expected_hour_slots_between_records"], 1)

    def test_daily_gap_and_threshold_are_distinct_from_hourly_events(self):
        path = self.write_temp(
            "Date,Streamflow Ave,Air Temperature Max,Air Temperature Min,Rainfall Total,Relative Humidity Max,Relative Humidity Min,Soil Moisture 30cm Max,Soil Moisture 10cm Max,Soil Moisture 20cm Max,Soil Moisture 30cm Min,Soil Moisture 20cm Min,Soil Moisture 10cm Min,Wind Speed Ave,Wind Speed Max\n"
            "2020-01-01,1,NA,NA,2,NA,NA,NA,NA,NA,NA,NA,NA,NA,NA\n"
            "2020-01-03,5,NA,NA,3,NA,NA,NA,NA,NA,NA,NA,NA,NA,NA\n"
        )
        result = audit_daily(path)
        self.assertEqual(result["missing_calendar_days_between_records"], 1)
        self.assertEqual(result["days_with_daily_mean_above_threshold"], 1)


if __name__ == "__main__":
    unittest.main()
