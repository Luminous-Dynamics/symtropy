from __future__ import annotations
import copy
import importlib.util
import sys
import unittest
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location(
    "graphene_manifest_validator", ROOT / "tools" / "validate_graphene_manifest.py"
)
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
assert spec.loader is not None
spec.loader.exec_module(module)


class RhombohedralDeviceManifestTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        schema = module.load(ROOT / "schemas" / "rhombohedral_device_manifest.schema.json")
        Draft202012Validator.check_schema(schema)
        cls.validator = Draft202012Validator(schema, format_checker=FormatChecker())
        cls.good = module.load(ROOT / "fixtures" / "valid_synthetic_rhombohedral_device.json")

    def test_valid_known_answer(self):
        self.assertEqual(module.validate(self.good, self.validator), [])

    def test_stacking_fractions_sum_to_one(self):
        bad = copy.deepcopy(self.good)
        bad["stacking_map"]["unresolved_fraction"] = 0.2
        self.assertTrue(any("sum to 1.0" in e for e in module.validate(bad, self.validator)))


    def test_active_area_stacking_fractions_sum_to_one(self):
        bad = copy.deepcopy(self.good)
        bad["device"]["active_area_overlap"]["unresolved_fraction"] = 0.3
        self.assertTrue(any("active-area stacking fractions must sum" in e for e in module.validate(bad, self.validator)))

    def test_evaluator_phase_label_rejected(self):
        bad = copy.deepcopy(self.good)
        bad["phase_label"] = "superconducting"
        self.assertTrue(any("Additional properties" in e for e in module.validate(bad, self.validator)))

    def test_map_uri_requires_digest(self):
        bad = copy.deepcopy(self.good)
        bad["stacking_map"]["raw_map_sha256"] = None
        self.assertTrue(any("requires a SHA-256" in e for e in module.validate(bad, self.validator)))

    def test_raw_measurement_uri_requires_digest(self):
        bad = copy.deepcopy(self.good)
        bad["measurements"][0]["raw_data_sha256"] = None
        self.assertTrue(any("raw-data URI requires" in e for e in module.validate(bad, self.validator)))

    def test_synthetic_fixture_cannot_claim_local_archive_hash(self):
        bad = copy.deepcopy(self.good)
        bad["dataset"]["record_status"] = "local_archive_hashed"
        self.assertTrue(any("synthetic fixture" in e for e in module.validate(bad, self.validator)))


if __name__ == "__main__":
    unittest.main()
