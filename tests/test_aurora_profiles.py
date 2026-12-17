import copy
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("aurora_validate", ROOT / "tools/aurora_integration/validate.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


class MissionProfileTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = mod.load(ROOT / "docs/tech/aurora-mission-profiles-v0.1.json")
        cls.schema = mod.load(ROOT / "schemas/aurora-mission-profiles-v0.1.schema.json")

    def test_baseline_profiles_pass(self):
        self.assertEqual(mod.validate(self.data, self.schema), [])

    def test_duplicate_profile_rejected(self):
        bad = copy.deepcopy(self.data)
        bad["profiles"][1]["mission_id"] = "M0"
        self.assertTrue(any("duplicate mission_id" in e for e in mod.validate(bad, self.schema)))

    def test_m3_cannot_claim_flight_feasibility(self):
        bad = copy.deepcopy(self.data)
        bad["profiles"][3]["evidence_ceiling"] = "ground_hardware_demonstration_required"
        self.assertTrue(any("M3: cannot imply mission feasibility" in e for e in mod.validate(bad, self.schema)))

    def test_experimental_propulsion_gets_zero_credit(self):
        bad = copy.deepcopy(self.data)
        bad["claim_policy"]["experimental_propulsion_credit"] = "provisional_thrust_credit"
        self.assertTrue(any("experimental propulsion" in e for e in mod.validate(bad, self.schema)))

    def test_unqualified_biology_gets_zero_crew_safety_credit(self):
        bad = copy.deepcopy(self.data)
        bad["claim_policy"]["unqualified_biological_safety_credit"] = "conditional"
        self.assertTrue(any("biological processes" in e for e in mod.validate(bad, self.schema)))

    def test_m0_rejects_hazardous_media_claim(self):
        bad = copy.deepcopy(self.data)
        bad["profiles"][0]["destination_or_environment"] = "Terrestrial lab; LOX transfer"
        self.assertTrue(any("M0 must be restricted to inert media" in e for e in mod.validate(bad, self.schema)))

    def test_resource_closure_does_not_claim_flight_feasibility(self):
        bad = copy.deepcopy(self.data)
        bad["claim_policy"]["flight_feasibility_from_resource_closure"] = True
        self.assertTrue(any("resource arithmetic alone" in e for e in mod.validate(bad, self.schema)))

    def test_unknown_top_level_field_rejected(self):
        bad = copy.deepcopy(self.data)
        bad["global_winner"] = "fusion"
        self.assertTrue(any("unknown top-level keys" in e for e in mod.validate(bad, self.schema)))


if __name__ == "__main__":
    unittest.main()