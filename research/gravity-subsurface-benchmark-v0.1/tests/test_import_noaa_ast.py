import importlib.util
import hashlib
import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("import_noaa_ast", ROOT / "tools" / "import_noaa_ast.py")
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)

class ImportTests(unittest.TestCase):
    def setUp(self):
        self.rows = (ROOT / "fixtures" / "noaa-africa-sample.ast").read_text(encoding="ascii").splitlines()

    def test_first_row_values(self):
        r = MOD.parse_record(self.rows[0], 1)
        self.assertAlmostEqual(r["latitude_deg_raw"], -34.39150)
        self.assertAlmostEqual(r["longitude_deg_raw"], 17.71900)
        self.assertAlmostEqual(r["vertical_ordinate_raw_m"], -589.0)
        self.assertAlmostEqual(r["observed_gravity_raw_mgal"], 979724.79)

    def test_negative_vertical_ordinate_is_not_flipped(self):
        r = MOD.parse_record(self.rows[0], 1)
        self.assertEqual(r["vertical_ordinate_raw_m"], -589.0)
        self.assertEqual(r["vertical_semantics_status"], "UNRESOLVED_CONFLICT")

    def test_no_horizontal_crs_is_guessed(self):
        self.assertIsNone(MOD.parse_record(self.rows[0], 1)["horizontal_crs"])

    def test_no_gravity_correction_is_applied(self):
        r = MOD.parse_record(self.rows[0], 1)
        self.assertEqual(r["gravity_reduction_status"], "UNKNOWN")
        self.assertEqual(r["observed_gravity_raw_mgal"], 979724.79)

    def test_all_sample_lines_parse(self):
        self.assertEqual(len([MOD.parse_record(x, i + 1) for i, x in enumerate(self.rows)]), 5)

    def test_reject_short_row(self):
        with self.assertRaises(MOD.RecordError):
            MOD.parse_record("-34.39150  17.71900", 1)

    def test_reject_non_ascii(self):
        with self.assertRaises(MOD.RecordError):
            MOD.parse_record(self.rows[0] + "é", 1)

    def test_reject_nan(self):
        with self.assertRaises(MOD.RecordError):
            MOD.parse_record("      NaN" + self.rows[0][9:], 1)

    def test_reject_bad_latitude(self):
        with self.assertRaises(MOD.RecordError):
            MOD.parse_record("+91.00000" + self.rows[0][9:], 1)

    def test_reject_bad_longitude(self):
        with self.assertRaises(MOD.RecordError):
            MOD.parse_record(self.rows[0][:10] + " 181.0000" + self.rows[0][19:], 1)

    def test_reject_separator_corruption(self):
        row = self.rows[0][:29] + "X" + self.rows[0][30:]
        with self.assertRaises(MOD.RecordError):
            MOD.parse_record(row, 1)
    def test_preserves_exact_raw_record_and_digest(self):
        row = module.parse_record(self.sample[0], 1)
        self.assertEqual(row["raw_record_ascii"], self.sample[0])
        expected = hashlib.sha256(self.sample[0].encode("ascii")).hexdigest()
        self.assertEqual(row["raw_record_sha256"], expected)

    def test_rejects_trailing_columns(self):
        with self.assertRaises(module.RecordError):
            module.parse_record(self.sample[0] + "X", 13)


if __name__ == "__main__":
    unittest.main()