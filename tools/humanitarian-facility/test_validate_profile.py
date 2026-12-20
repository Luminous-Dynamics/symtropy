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

    def test_t0_rejects_pinned_owner_contracts(self):
        p = copy.deepcopy(self.fixture)
        for binding in p["owner_bindings"]:
            binding["binding_state"] = "OUTPUT_CONTRACT_PINNED"
            binding["output_contract_revision"] = "0.1"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("must remain REFERENCE_ONLY" in e for e in result["errors"]))
        self.assertFalse(result["deployment_authorized"])


    def test_t0_rejects_non_synthetic_evidence_class(self):
        p = copy.deepcopy(self.fixture)
        p["evidence_class"] = "MEASURED_PROFILE"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("SYNTHETIC_FIXTURE" in e for e in result["errors"]))

    def test_t0_rejects_attached_owner_receipts(self):
        p = copy.deepcopy(self.fixture)
        binding = p["owner_bindings"][0]
        binding["binding_state"] = "OUTPUT_RECEIPT_ATTACHED"
        binding["output_contract_revision"] = "0.1"
        binding["output_receipt_ref"] = "urn:synthetic:receipt:must-not-promote"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("must remain REFERENCE_ONLY" in e for e in result["errors"]))

    def test_admitted_water_quality_requires_exact_owner_receipt(self):
        p = copy.deepcopy(self.fixture)
        water = next(s for s in p["services"] if s["service_id"] == "drinking-water")
        water["evidence_state"] = "OBSERVED"
        water["quality_admission"] = {
            "disposition": "ADMITTED_FOR_DECLARED_USE",
            "assessment_ref": "urn:synthetic:assessment:unbound",
            "standard_profile_ref": "urn:synthetic:standard:profile",
            "intended_use_ref": water["intended_use_ref"],
        }
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("without an attached owner receipt" in e for e in result["errors"]))

    def test_water_quality_intended_use_reference_must_match(self):
        p = copy.deepcopy(self.fixture)
        water = next(s for s in p["services"] if s["service_id"] == "drinking-water")
        water["quality_admission"]["intended_use_ref"] = "SYNTHETIC-USE-IRRIGATION"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("must exactly match" in e for e in result["errors"]))

    def test_sanitation_uses_sanitation_owner(self):
        sanitation = next(s for s in self.fixture["services"] if s["service_id"] == "sanitation")
        self.assertEqual(sanitation["owner_id"], "symtropy-sanitation-chain")
        owner = next(b for b in self.fixture["owner_bindings"] if b["owner_id"] == sanitation["owner_id"])
        self.assertIn("/issues/4902", owner["work_item_ref"])

    def test_sanitation_uses_a_separate_nonpotable_water_service(self):
        p = copy.deepcopy(self.fixture)
        sanitation = next(s for s in p["services"] if s["service_id"] == "sanitation")
        self.assertEqual(sanitation["depends_on_service_ids"], ["sanitation-water"])
        water = next(s for s in p["services"] if s["service_id"] == "sanitation-water")
        self.assertEqual(water["service_type"], "NONPOTABLE_WATER")
        self.assertEqual(water["intended_use"], ["clinical-sanitation"])

    def test_nonpotable_water_without_use_quality_admission_gets_zero_credit(self):
        result = validate_profile(copy.deepcopy(self.fixture), self.schema)
        self.assertEqual(
            result["service_dispositions"]["sanitation-water"],
            "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN",
        )

    def test_non_object_root_rejected_without_crashing(self):
        result = validate_profile([], self.schema)
        self.assertFalse(result["valid"])
        self.assertFalse(result["deployment_authorized"])
        self.assertTrue(any("profile root must be an object" in e for e in result["errors"]))

    def test_non_object_service_entry_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        p["services"].append("not-a-service-object")
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))

    def test_non_object_owner_binding_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        p["owner_bindings"].append("not-an-owner-object")
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/owner_bindings" in e for e in result["errors"]))

    def test_invalid_dependency_type_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["depends_on_service_ids"] = 42
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))

    def test_invalid_service_floor_type_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["service_floor"] = "not-an-object"
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))

    def test_invalid_water_quality_shape_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        water = next(s for s in p["services"] if s["service_id"] == "drinking-water")
        water["quality_admission"] = ["not", "an", "object"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))

    def test_unhashable_service_id_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["service_id"] = ["bad-id"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))

    def test_unhashable_service_type_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["service_type"] = ["ELECTRICITY"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))

    def test_unhashable_evidence_state_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        p["services"][0]["evidence_state"] = ["SIMULATED"]
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))

    def test_unhashable_water_evidence_state_rejected_without_crashing(self):
        p = copy.deepcopy(self.fixture)
        water = next(s for s in p["services"] if s["service_id"] == "drinking-water")
        water["evidence_state"] = ["OBSERVED"]
        water["quality_admission"] = {
            "disposition": "ADMITTED_FOR_DECLARED_USE",
            "assessment_ref": "urn:synthetic:assessment:untrusted",
            "standard_profile_ref": "urn:synthetic:standard:profile",
            "intended_use_ref": water["intended_use_ref"],
        }
        result = validate_profile(p, self.schema)
        self.assertFalse(result["valid"])
        self.assertTrue(any("schema/services" in e for e in result["errors"]))
        self.assertTrue(any("cannot claim admitted quality from non-observed evidence" in e for e in result["errors"]))

    def test_all_three_facility_profiles_validate_as_synthetic_only(self):
        fixture_paths = sorted((ROOT / "docs/research/fixtures").glob("humanitarian_*_synthetic_v0.1.json"))
        self.assertEqual(len(fixture_paths), 3, [p.name for p in fixture_paths])
        expected_types = {"PRIMARY_CARE_CLINIC", "COMMUNITY_WATER_POINT", "TEMPORARY_SHELTER"}
        observed_types = set()
        for path in fixture_paths:
            profile = json.loads(path.read_text())
            observed_types.add(profile["facility_scope"]["facility_type"])
            result = validate_profile(profile, self.schema)
            self.assertTrue(result["valid"], f"{path.name}: {result['errors']}")
            self.assertFalse(result["deployment_authorized"], path.name)
            self.assertFalse(result["physical_work_authorized"], path.name)
            self.assertEqual(result["claim_ceiling"], "SYNTHETIC_PROFILE_STRUCTURE_ONLY")
            self.assertFalse(result["owner_output_references_present"], path.name)
            self.assertEqual(result["composition_disposition"], "INCOMPLETE_NEEDS_OWNER_OUTPUTS_OR_CORRECTION")
            for service in profile["services"]:
                if service["service_type"] in {"POTABLE_WATER", "NONPOTABLE_WATER"}:
                    self.assertEqual(result["service_dispositions"][service["service_id"]], "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN")
        self.assertEqual(observed_types, expected_types)

    def test_community_water_point_has_no_potable_credit_without_assessment(self):
        path = ROOT / "docs/research/fixtures/humanitarian_community_water_point_synthetic_v0.1.json"
        profile = json.loads(path.read_text())
        self.assertEqual(profile["facility_scope"]["facility_type"], "COMMUNITY_WATER_POINT")
        result = validate_profile(profile, self.schema)
        self.assertEqual(result["service_dispositions"]["drinking-water"], "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN")
        self.assertIn("pump-power", {s["service_id"] for s in profile["services"]})

    def test_shelter_keeps_water_sanitation_environment_and_repair_separate(self):
        path = ROOT / "docs/research/fixtures/humanitarian_temporary_shelter_synthetic_v0.1.json"
        profile = json.loads(path.read_text())
        self.assertEqual(profile["facility_scope"]["facility_type"], "TEMPORARY_SHELTER")
        service_types = {s["service_type"] for s in profile["services"]}
        self.assertTrue({"POTABLE_WATER", "NONPOTABLE_WATER", "SANITATION", "ENVIRONMENTAL_SUPPORT", "REPAIR_SUPPORT"}.issubset(service_types))
        result = validate_profile(profile, self.schema)
        self.assertEqual(result["service_dispositions"]["drinking-water"], "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN")
        self.assertEqual(result["service_dispositions"]["sanitation-water"], "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN")
        self.assertEqual(result["service_dispositions"]["sanitation-water"], "ZERO_CREDIT_QUALITY_NOT_ADMITTED_OR_UNKNOWN")
        sanitation = next(s for s in profile["services"] if s["service_id"] == "sanitation")
        self.assertEqual(sanitation["depends_on_service_ids"], ["sanitation-water"])
        water = next(s for s in profile["services"] if s["service_id"] == "sanitation-water")
        self.assertEqual(water["intended_use"], ["toilet-flushing"])

    def test_companion_service_floor_units_match_the_declared_metric(self):
        water_point = json.loads((ROOT / "docs/research/fixtures/humanitarian_community_water_point_synthetic_v0.1.json").read_text())
        shelter_profile = json.loads((ROOT / "docs/research/fixtures/humanitarian_temporary_shelter_synthetic_v0.1.json").read_text())
        for profile, expected in [
            (water_point, {"pump-power": "fraction", "communications": "fraction", "repair-support": "hours"}),
            (shelter_profile, {"critical-electricity": "fraction", "communications": "fraction", "sanitation": "fraction", "repair-support": "hours", "environmental-support": "occupant-hour"}),
        ]:
            by_id = {s["service_id"]: s for s in profile["services"]}
            for service_id, unit in expected.items():
                self.assertEqual(by_id[service_id]["service_floor"]["unit"], unit, (profile["profile_id"], service_id))

    def test_shelter_toilet_flushing_water_is_not_personal_hygiene_water(self):
        profile = json.loads((ROOT / "docs/research/fixtures/humanitarian_temporary_shelter_synthetic_v0.1.json").read_text())
        sanitation_water = next(s for s in profile["services"] if s["service_id"] == "sanitation-water")
        self.assertEqual(sanitation_water["intended_use"], ["toilet-flushing"])
        self.assertNotIn("personal-hygiene", sanitation_water["intended_use"])

    def test_electrical_service_is_bound_to_power_system_owner_not_federation_only(self):
        fixtures = [
            ROOT / "docs/research/fixtures/humanitarian_clinic_synthetic_v0.1.json",
            ROOT / "docs/research/fixtures/humanitarian_community_water_point_synthetic_v0.1.json",
            ROOT / "docs/research/fixtures/humanitarian_temporary_shelter_synthetic_v0.1.json",
        ]
        for path in fixtures:
            profile = json.loads(path.read_text())
            owner_ids = {b["owner_id"] for b in profile["owner_bindings"]}
            self.assertIn("symtropy-power-system-resilience", owner_ids, path.name)
            for service in profile["services"]:
                if service["service_type"] == "ELECTRICITY":
                    self.assertEqual(service["owner_id"], "symtropy-power-system-resilience", (path.name, service["service_id"]))

    def test_clinic_cold_chain_requires_an_appliance_envelope_not_a_power_or_standard_reference(self):
        profile = json.loads(FIXTURE.read_text())
        cold = next(s for s in profile["services"] if s["service_type"] == "COLD_CHAIN")
        owners = {b["owner_id"]: b for b in profile["owner_bindings"]}
        self.assertEqual(cold["owner_id"], "symtropy-service-cascade")
        self.assertEqual(cold["evidence_state"], "UNKNOWN")
        self.assertIsNone(cold["qualified_envelope_ref"])
        self.assertIsNone(cold["service_floor"]["target_value"])
        self.assertEqual(cold["service_floor"]["threshold_source"], "NOT_SET")
        self.assertIn("who-imd-pqs-vaccine-refrigeration-reference", owners)
        self.assertIn("who-imd-pqs-temperature-monitoring-reference", owners)
        self.assertTrue(owners["who-imd-pqs-vaccine-refrigeration-reference"]["work_item_ref"].endswith("/e003-refrigerators-and-freezers"))
        self.assertTrue(owners["who-imd-pqs-temperature-monitoring-reference"]["work_item_ref"].endswith("/e006-temperature-monitoring-devices"))
        self.assertTrue(all(owners[x]["binding_state"] == "REFERENCE_ONLY" for x in ("who-imd-pqs-vaccine-refrigeration-reference", "who-imd-pqs-temperature-monitoring-reference")))
        result = validate_profile(profile, self.schema)
        self.assertEqual(result["service_dispositions"]["cold-chain"], "NOT_ASSESSED_QUALIFIED_ENVELOPE_MISSING")

    def test_communications_owner_is_federation_but_service_remains_unknown_without_receipt(self):
        for path in [
            ROOT / "docs/research/fixtures/humanitarian_clinic_synthetic_v0.1.json",
            ROOT / "docs/research/fixtures/humanitarian_community_water_point_synthetic_v0.1.json",
            ROOT / "docs/research/fixtures/humanitarian_temporary_shelter_synthetic_v0.1.json",
        ]:
            profile = json.loads(path.read_text())
            for service in profile["services"]:
                if service["service_type"] == "COMMUNICATIONS":
                    self.assertEqual(service["owner_id"], "symtropy-power-fabric-federation")
                    self.assertEqual(service["evidence_state"], "UNKNOWN")
                    binding = next(b for b in profile["owner_bindings"] if b["owner_id"] == service["owner_id"])
                    self.assertEqual(binding["binding_state"], "REFERENCE_ONLY")
                    self.assertIsNone(binding["output_receipt_ref"])
                    self.assertIsNone(binding["output_contract_revision"])
                    self.assertIn("telecommunications service continuity", binding["role"])
                    result = validate_profile(profile, self.schema)
                    self.assertEqual(result["service_dispositions"][service["service_id"]], "UNKNOWN_NO_CREDIT")
                    break
            else:
                self.fail(f"{path.name} has no communications service")

    def test_t0_dependency_list_is_explicitly_reference_only(self):
        description = self.schema["properties"]["services"]["items"]["properties"]["depends_on_service_ids"].get("description", "")
        self.assertIn("Reference-only dependency inventory", description)
        self.assertIn("does not encode ALL/ANY logic", description)
        self.assertIn("storage/buffer state", description)
        self.assertIn("immediate service failure", description)

if __name__ == "__main__":
    unittest.main()
