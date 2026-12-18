from __future__ import annotations
import copy
import importlib.util
import sys
import unittest
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("sc_validate", ROOT / "tools" / "validate.py")
module = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = module
assert spec.loader is not None
spec.loader.exec_module(module)


class ConductorEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        schema = module.load(ROOT / "schemas" / "conductor_evidence.schema.json")
        Draft202012Validator.check_schema(schema)
        cls.validator = Draft202012Validator(schema, format_checker=FormatChecker())
        cls.good = module.load(ROOT / "fixtures" / "valid_synthetic_transport.json")

    def test_known_answer_fixture(self):
        self.assertEqual(module.validate(self.good, self.validator), [])

    def test_missing_calibration_rejected(self):
        bad = module.load(ROOT / "fixtures" / "invalid_physical_missing_calibration.json")
        self.assertTrue(any("calibration_record_id" in e for e in module.validate(bad, self.validator)))

    def test_synthetic_claim_cannot_qualify(self):
        bad = module.load(ROOT / "fixtures" / "invalid_synthetic_qualified.json")
        self.assertTrue(any("cannot qualify" in e for e in module.validate(bad, self.validator)))

    def test_wrong_jc_denominator_rejected(self):
        bad = copy.deepcopy(self.good)
        bad["transport"]["current_density_reports"][0]["basis"] = "engineering_cross_section"
        self.assertTrue(any("wrong denominator" in e for e in module.validate(bad, self.validator)))

    def test_wrong_je_area_rejected(self):
        bad = copy.deepcopy(self.good)
        bad["transport"]["current_density_reports"][1]["area_mm2"] = 0.1
        self.assertTrue(any("Je area" in e for e in module.validate(bad, self.validator)))

    def test_jc_je_current_matches_critical_current(self):
        bad = copy.deepcopy(self.good)
        bad["transport"]["current_density_reports"][0]["current_a"] = 95.0
        bad["transport"]["current_density_reports"][0]["reported_a_per_mm2"] = 950.0
        self.assertTrue(any("does not match critical_current_a" in e for e in module.validate(bad, self.validator)))

    def test_jet_requires_paper_definition(self):
        bad = copy.deepcopy(self.good)
        bad["transport"]["current_density_reports"].append({
            "metric": "Jet", "basis": "source_defined_threshold_engineering",
            "current_a": 100.0, "area_mm2": 0.95, "reported_a_per_mm2": 100.0 / 0.95,
            "source_definition_ref": None,
        })
        self.assertTrue(any("Jet requires" in e for e in module.validate(bad, self.validator)))

    def test_simulated_ac_loss_cannot_claim_calorimetry(self):
        bad = copy.deepcopy(self.good)
        bad["record_kind"] = "simulation"
        bad["ac_loss"] = {
            "scope": "cable", "method": "total_calorimetry", "measurement_boundary": "whole_cable",
            "frequency_hz": 200.0, "temperature_k": 20.0, "delivered_current_a": 100.0,
            "loss_w_per_m": 1.2, "claimed_total_cable_loss": True,
        }
        self.assertTrue(any("simulation cannot claim" in e for e in module.validate(bad, self.validator)))


if __name__ == "__main__":
    unittest.main()
