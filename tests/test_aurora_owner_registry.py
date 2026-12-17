import copy
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location(
    "aurora_owner_registry",
    ROOT / "tools/aurora_integration/validate_owner_registry.py",
)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)


class CanonicalOwnerRegistryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = mod.load()

    @staticmethod
    def owner(data, domain):
        return next(x for x in data["owners"] if x["domain"] == domain)

    def test_baseline_owner_registry_passes(self):
        self.assertEqual(mod.validate(self.data), [])

    def test_duplicate_domain_rejected(self):
        bad = copy.deepcopy(self.data)
        bad["owners"].append(copy.deepcopy(bad["owners"][0]))
        self.assertTrue(any("duplicate owner domain" in x for x in mod.validate(bad)))

    def test_missing_domain_rejected(self):
        bad = copy.deepcopy(self.data)
        bad["owners"] = [x for x in bad["owners"] if x["domain"] != "eclss_supportability"]
        self.assertTrue(any("owner domains differ" in x for x in mod.validate(bad)))

    def test_aurora_cannot_be_subsystem_owner(self):
        bad = copy.deepcopy(self.data)
        self.owner(bad, "eclss_supportability")["canonical_owner"] = "AURORA"
        self.assertTrue(any("prohibited AURORA subsystem owner" in x for x in mod.validate(bad)))

    def test_duplicate_engine_must_be_prohibited(self):
        bad = copy.deepcopy(self.data)
        self.owner(bad, "eclss_supportability")["duplicate_engine_prohibited"] = False
        self.assertTrue(any("duplicate domain engine must be prohibited" in x for x in mod.validate(bad)))

    def test_provenance_cannot_be_physical_truth(self):
        bad = copy.deepcopy(self.data)
        bad["global_claim_policy"]["provenance_is_physical_truth"] = True
        self.assertTrue(any("provenance_is_physical_truth" in x for x in mod.validate(bad)))

    def test_symthaea_diagnosis_cannot_authorize_actuation(self):
        bad = copy.deepcopy(self.data)
        self.owner(bad, "safe_active_diagnosis")["aurora_role"] = "consume_and_integrate"
        self.assertTrue(any("safe diagnosis must remain bounded" in x for x in mod.validate(bad)))

    def test_experimental_propulsion_gets_zero_credit(self):
        bad = copy.deepcopy(self.data)
        self.owner(bad, "experimental_energy_and_propulsion")["aurora_role"] = "consume_and_integrate"
        self.assertTrue(any("experimental propulsion must receive zero" in x for x in mod.validate(bad)))

    def test_spatial_locator_must_not_be_guessed(self):
        bad = copy.deepcopy(self.data)
        self.owner(bad, "spatial_context")["repository"] = "Luminous-Dynamics/guessed-repo"
        self.assertTrue(any("unverified Sol-Atlas repository locator" in x for x in mod.validate(bad)))


if __name__ == "__main__":
    unittest.main()
