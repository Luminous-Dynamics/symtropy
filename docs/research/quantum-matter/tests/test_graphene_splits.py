from __future__ import annotations
import copy
import importlib.util
import sys
import unittest
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location(
    "graphene_split_validator", ROOT / "tools" / "validate_device_splits.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
assert spec.loader is not None
spec.loader.exec_module(module)


class RhombohedralSplitTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        schema = module.load(ROOT / "schemas" / "rhombohedral_split_manifest.schema.json")
        Draft202012Validator.check_schema(schema)
        cls.validator = Draft202012Validator(schema, format_checker=FormatChecker())
        cls.valid = module.load(ROOT / "fixtures" / "valid_synthetic_grouped_split.json")

    def test_valid_device_holdout(self):
        self.assertEqual(module.validate(self.valid, self.validator), [])

    def test_device_cannot_cross_partitions(self):
        bad = module.load(ROOT / "fixtures" / "invalid_device_overlap.json")
        self.assertTrue(any("device_id crosses partitions" in error for error in module.validate(bad, self.validator)))

    def test_raw_file_cannot_cross_partitions_even_under_alias(self):
        bad = module.load(ROOT / "fixtures" / "invalid_raw_file_overlap.json")
        self.assertTrue(any("raw_file_sha256 crosses partitions" in error for error in module.validate(bad, self.validator)))

    def test_batch_holdout_rejects_batch_overlap(self):
        bad = copy.deepcopy(self.valid)
        bad["strategy"] = "batch_holdout"
        self.assertTrue(any("fabrication_batch_id crosses partitions" in error for error in module.validate(bad, self.validator)))

    def test_paper_holdout_rejects_paper_overlap(self):
        bad = copy.deepcopy(self.valid)
        bad["strategy"] = "paper_holdout"
        self.assertTrue(any("paper_id crosses partitions" in error for error in module.validate(bad, self.validator)))

    def test_literature_digitization_cannot_enter_raw_discovery_split(self):
        bad = module.load(ROOT / "fixtures" / "invalid_literature_digitization.json")
        self.assertTrue(any("literature digitizations" in error for error in module.validate(bad, self.validator)))

    def test_phase_label_leakage_rejected_by_schema(self):
        bad = module.load(ROOT / "fixtures" / "invalid_split_phase_label_leakage.json")
        self.assertTrue(any("Additional properties" in error for error in module.validate(bad, self.validator)))

    def test_device_holdout_reports_batch_overlap_separately(self):
        summary = module.split_summary(self.valid)
        self.assertEqual(summary["_audit"]["batch_ids_crossing_partitions"], 1)

    def test_summary_counts_devices_not_contact_pair_rows(self):
        summary = module.split_summary(self.valid)
        self.assertEqual(summary["train"]["samples"], 3)
        self.assertEqual(summary["train"]["devices"], 2)
        self.assertEqual(summary["train"]["contact_pairs"], 3)


if __name__ == "__main__":
    unittest.main()
