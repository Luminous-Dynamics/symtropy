import copy
import importlib.util
import json
import unittest
from pathlib import Path
from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("aurora_service_bindings", ROOT / "tools/aurora_integration/validate_service_bindings.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
DATA = json.loads((ROOT / "docs/tech/aurora-mission-service-bindings-v0.1.json").read_text())
SCHEMA = json.loads((ROOT / "schemas/aurora-mission-service-bindings-v0.1.schema.json").read_text())
OWNER_LIVE = ROOT / "docs/tech/aurora-canonical-owner-registry-v0.1.json"
PROFILE_LIVE = ROOT / "docs/tech/aurora-mission-profiles-v0.1.json"
OWNERS = json.loads((OWNER_LIVE if OWNER_LIVE.exists() else ROOT / "fixtures/owner-domain-snapshot.json").read_text())
PROFILES = json.loads((PROFILE_LIVE if PROFILE_LIVE.exists() else ROOT / "fixtures/mission-profile-snapshot.json").read_text())

def binding(service_id):
    return next(b for b in DATA["mission_service_bindings"] if b["service_id"] == service_id)

class MissionServiceBindingTests(unittest.TestCase):
    def test_registry_schema_valid(self):
        Draft202012Validator.check_schema(SCHEMA)
        self.assertEqual(list(Draft202012Validator(SCHEMA).iter_errors(DATA)), [])

    def test_baseline_bindings_pass(self):
        self.assertEqual(mod.validate(DATA, OWNERS, PROFILES), [])

    def test_all_owner_domains_exist(self):
        domains = {x["domain"] for x in OWNERS["owners"]}
        for item in DATA["mission_service_bindings"]:
            self.assertTrue(set(item["owner_domains"]) <= domains, item["service_id"])

    def test_m3_and_m4_have_core_crew_services(self):
        required = {"CABIN-ATMOSPHERE-CO2", "OXYGEN-GENERATION-AND-DELIVERY", "POTABLE-WATER-AND-RECOVERY", "FOOD-NUTRITION-AND-LOGISTICS"}
        for mid in ("M3", "M4"):
            covered = {b["service_id"] for b in DATA["mission_service_bindings"] if mid in b["mission_profiles"]}
            self.assertTrue(required <= covered)

    def test_duplicate_service_ids_rejected(self):
        bad = copy.deepcopy(DATA)
        bad["mission_service_bindings"].append(copy.deepcopy(bad["mission_service_bindings"][0]))
        self.assertIn("duplicate service_id", mod.validate(bad, OWNERS, PROFILES))

    def test_unknown_owner_domain_rejected(self):
        bad = copy.deepcopy(DATA)
        bad["mission_service_bindings"][0]["owner_domains"].append("invented_subsystem_engine")
        self.assertTrue(any("unknown owner domains" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_unknown_mission_profile_rejected(self):
        bad = copy.deepcopy(DATA)
        bad["mission_service_bindings"][0]["mission_profiles"].append("M9")
        self.assertTrue(any("unknown mission profiles" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_critical_service_requires_independent_fallback(self):
        bad = copy.deepcopy(DATA)
        target = next(x for x in bad["mission_service_bindings"] if x["criticality"] == "crew_critical")
        target["fallback"]["independent"] = False
        self.assertTrue(any("critical service requires an independent fallback" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_biological_loop_gets_no_safety_credit(self):
        bad = copy.deepcopy(DATA)
        target = next(x for x in bad["mission_service_bindings"] if x["service_id"] == "BIOLOGICAL-REGENERATION-AUGMENTATION")
        target["crew_safety_credit"] = True
        self.assertTrue(any("cannot grant AURORA crew-safety credit" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_experimental_process_must_be_isolatable(self):
        bad = copy.deepcopy(DATA)
        target = next(x for x in bad["mission_service_bindings"] if x["service_id"] == "MFECR-EXPERIMENTAL-CO2-RECOVERY")
        target["independently_isolatable"] = False
        self.assertTrue(any("must be independently isolatable" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_open_closure_requires_gaps(self):
        bad = copy.deepcopy(DATA)
        target = next(x for x in bad["mission_service_bindings"] if x["service_id"] == "POTABLE-WATER-AND-RECOVERY")
        target["quantitative_closure"]["open_gaps"] = []
        self.assertTrue(any("requires explicit open_gaps" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_v01_cannot_claim_quantitative_closure(self):
        bad = copy.deepcopy(DATA)
        target = next(x for x in bad["mission_service_bindings"] if x["service_id"] == "CABIN-ATMOSPHERE-CO2")
        target["quantitative_closure"]["state"] = "closed"
        target["quantitative_closure"]["open_gaps"] = []
        self.assertTrue(any("does not authorize quantitative closure" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_queued_workflow_cannot_be_credited_as_pass(self):
        bad = copy.deepcopy(DATA)
        target = next(x for x in bad["mission_service_bindings"] if x["service_id"] == "CABIN-ATMOSPHERE-CO2")
        target["evidence_snapshot"]["workflow_status"] = "queued"
        target["evidence_snapshot"]["credit_for_promotion"] = True
        self.assertTrue(any("queued/pending/not-run workflow cannot be credited" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_successful_workflow_requires_exact_sha_and_run_id(self):
        bad = copy.deepcopy(DATA)
        target = next(x for x in bad["mission_service_bindings"] if x["service_id"] == "CABIN-ATMOSPHERE-CO2")
        target["evidence_snapshot"].pop("exact_head_sha")
        self.assertTrue(any("success snapshot requires exact head SHA" in x for x in mod.validate(bad, OWNERS, PROFILES)))

    def test_m3_m4_critical_service_closure_remains_open(self):
        for sid in ("CABIN-ATMOSPHERE-CO2", "OXYGEN-GENERATION-AND-DELIVERY", "POTABLE-WATER-AND-RECOVERY", "FOOD-NUTRITION-AND-LOGISTICS"):
            self.assertNotEqual(binding(sid)["quantitative_closure"]["state"], "closed")

    def test_mfecr_evidence_classes_are_not_collapsed(self):
        target = binding("MFECR-EXPERIMENTAL-CO2-RECOVERY")
        ceiling = target["evidence_snapshot"]["claim_ceiling"]
        self.assertIn("27.2%", ceiling)
        self.assertIn("73.19%", ceiling)
        self.assertIn("100%", ceiling)
        self.assertFalse(target["crew_safety_credit"])

if __name__ == "__main__":
    unittest.main(verbosity=2)
