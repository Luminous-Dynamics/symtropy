import copy
import json
import tempfile
import unittest
from pathlib import Path

from validate_profile import DuplicateKeyError, load_json, validate_profile

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "docs/research/fixtures/humanitarian_clinic_synthetic_v0.1.json"
SCHEMA = ROOT / "docs/research/schemas/humanitarian_facility_service_profile_v0.1.schema.json"


class HumanitarianFacilityProfileTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fixture = json.loads(FIXTURE.read_text())
        cls.schema = json.loads(SCHEMA.read_text())

    def test_synthetic_profile_is_structurally_valid_but_not_deployable(self):
        result = validate_profile(copy.deepcopy(self.fixture), self.schema)
        self.assertTrue(result["valid"], result["errors"])
        self.assertFalse(result["owner_output_references_present"])
        self.assertEqual(result["composition_disposition"], "INCOMPLETE_NEEDS_OWNER_OUTPUTS_OR_CORRECTION")
        self.assertFalse(result["deployment_authorized"])

    def test_potable_water_with_unknown_quality_gets_zero_credit(self):
        result = validate_profile(copy.deepcopy(self.fixture), self.schema)
        self.assertEqual(
            result["service_dispositions"]["drinking-water"],
            "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN",
        )

    def test_duplicate_service_id_rejected(self):
        p = copy.deepcopy(self.fixture)
        p["services"][1]["service_id"] = p["services"][0]["service_id"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("service_id values must be unique" in e for e in result["errors"]))

    def test_missing_dependency_rejected(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["depends_on_service_ids"] = ["missing-service"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("missing dependency" in e for e in result["errors"]))

    def test_dependency_cycle_rejected(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["depends_on_service_ids"] = ["cold-chain"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("dependency cycle" in e for e in result["errors"]))

    def test_duplicate_owner_id_rejected(self):
        p = copy.deepcopy(self.fixture)
        duplicate = copy.deepcopy(p["owner_bindings"][0])
        p["owner_bindings"].append(duplicate)
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("owner_id values must be unique" in e for e in result["errors"]))

    def test_cold_chain_without_qualified_envelope_is_not_assessable(self):
        p = copy.deepcopy(self.fixture)
        cold = next(s for s in p["services"] if s["service_type"] == "COLD_CHAIN")
        result = validate_profile(p, self.schema)
        self.assertTrue(result["valid"], result["errors"])
        self.assertEqual(result["service_dispositions"][cold["service_id"]], "NOT_ASSESSED_QUALIFIED_ENVELOPE_MISSING")

    def test_potable_service_must_name_drinking_use(self):
        p = copy.deepcopy(self.fixture)
        water = p["services"][1]
        water["intended_use"] = ["food-preparation"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("intended_use=drinking" in e for e in result["errors"]))

    def test_unknown_owner_rejected(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["owner_id"] = "not-registered"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("undeclared owner_id" in e for e in result["errors"]))

    def test_potable_assessment_cannot_be_asserted_without_refs(self):
        p = copy.deepcopy(self.fixture)
        water = p["services"][1]
        water["quality_admission"] = {
            "disposition": "ADMITTED_FOR_DECLARED_USE",
            "assessment_ref": None,
            "standard_profile_ref": None,
            "intended_use_ref": "SYNTHETIC-USE-DRINKING",
        }
        water["evidence_state"] = "OBSERVED"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("without all exact references" in e for e in result["errors"]))

    def test_synthetic_profile_cannot_promote_evidence(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["evidence_state"] = "INDEPENDENTLY_VERIFIED"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("cannot promote" in e for e in result["errors"]))

    def test_deployment_authorization_cannot_be_true(self):
        p = copy.deepcopy(self.fixture)
        p["deployment_authorized"] = True
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])

    def test_not_set_threshold_cannot_have_target(self):
        p = copy.deepcopy(self.fixture)
        p["services"][1]["service_floor"]["target_value"] = 10
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("threshold_source is NOT_SET" in e for e in result["errors"]))

    def test_duplicate_json_keys_rejected(self):
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "duplicate.json"
            path.write_text('{"a": 1, "a": 2}')
            with self.assertRaises(DuplicateKeyError):
                load_json(path)

    def test_extra_unknown_top_level_field_rejected(self):
        p = copy.deepcopy(self.fixture)
        p["patient_names"] = ["should-never-appear"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])

    def test_claim_ceiling_cannot_be_upgraded(self):
        p = copy.deepcopy(self.fixture)
        p["claim_ceiling"] = "PHYSICALLY_QUALIFIED"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])

    def test_missing_owner_receipt_keeps_composition_incomplete(self):
        p = copy.deepcopy(self.fixture)
        for binding in p["owner_bindings"]:
            binding["binding_state"] = "OUTPUT_CONTRACT_PINNED"
            binding["output_contract_revision"] = "0.1"
        result = validate_profile(p, self.schema)
        self.assertTrue(result["valid"], result["errors"])
        self.assertFalse(result["owner_output_references_present"])
        self.assertEqual(result["composition_disposition"], "INCOMPLETE_NEEDS_OWNER_OUTPUTS_OR_CORRECTION")


if __name__ == "__main__":
    unittest.main()
