import copy
import json
import tempfile
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

from validate_adapter import FIXTURE, SCHEMA, DuplicateKeyError, load_json, validate_profile

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / "docs/research/fixtures/health_cold_chain_adapter_cases_v0.1.json"


def apply_mutation(profile, mutation):
    """Apply one frozen, fail-closed claim-promotion or owner-misbinding control."""
    if mutation == "pqs_status_asserted":
        profile["pqs_listing"]["listing_status"] = "PREQUALIFIED"
    elif mutation == "pqs_product_code_asserted":
        profile["pqs_listing"]["catalogue_code"] = "E003-TEST"
    elif mutation == "pqs_expiry_asserted":
        profile["pqs_listing"]["snapshot_as_of"] = "2026-12-01"
    elif mutation == "thermal_envelope_asserted":
        profile["thermal_envelope"]["status"] = "QUALIFIED"
    elif mutation == "generic_2_8_threshold":
        profile["thermal_envelope"]["qualified_min_milli_c"] = 2000
        profile["thermal_envelope"]["qualified_max_milli_c"] = 8000
    elif mutation == "holdover_claim":
        profile["thermal_envelope"]["holdover_seconds"] = 3600
    elif mutation == "commissioning_complete":
        profile["commissioning"]["status"] = "COMPLETE"
    elif mutation == "temperature_mapping_asserted":
        profile["commissioning"]["temperature_mapping_ref"] = "synthetic-mapping"
    elif mutation == "generic_air_temperature_substitution":
        profile["monitoring"]["measurement_channel"]["channel_profile_id"] = "air_temperature"
    elif mutation == "channel_promotion":
        profile["monitoring"]["measurement_channel"]["binding_state"] = "ADMITTED"
    elif mutation == "passport_receipt_attached":
        profile["monitoring"]["passport_binding"]["receipt_ref"] = "synthetic-receipt"
    elif mutation == "sample_observations_attached":
        profile["monitoring"]["passport_binding"]["sample_observation_refs"].append("sample-1")
    elif mutation == "calibration_record_attached":
        profile["monitoring"]["passport_binding"]["calibration_record_ref"] = "calibration-1"
    elif mutation == "stream_receipt_attached":
        profile["monitoring"]["stream_binding"]["series_receipt_ref"] = "stream-receipt"
    elif mutation == "conditions_receipt_attached":
        profile["monitoring"]["condition_binding"]["condition_profile_ref"] = "condition-profile"
    elif mutation == "uncertainty_receipt_attached":
        profile["monitoring"]["uncertainty_binding"]["uncertainty_budget_ref"] = "uq-budget"
    elif mutation == "power_trace_attached":
        profile["power_dependency"]["power_trace_ref"] = "power-trace"
    elif mutation == "power_failure_inferred":
        profile["power_dependency"]["thermal_failure_inferred"] = True
    elif mutation == "service_claim_qualified":
        profile["service_claim"]["status"] = "QUALIFIED_FOR_DECLARED_USE"
    elif mutation == "stock_release_authorized":
        profile["service_claim"]["stock_disposition"] = "RELEASE"
    elif mutation == "physical_work_authorized":
        profile["governance"]["device_commands_authorized"] = True
    elif mutation == "observed_evidence_promotion":
        profile["evidence_class"] = "OBSERVED"
    elif mutation == "owner_contract_pinned":
        profile["evidence_bindings"][0]["contract_revision"] = "r1"
    elif mutation == "raw_samples_embedded":
        profile["temperature_samples"] = [{"value": 4.0, "unit": "degC"}]
    elif mutation == "wrong_timebase_owner":
        profile["monitoring"]["stream_binding"]["owner_id"] = "wrong-owner"
    elif mutation == "wrong_owner_reference":
        profile["evidence_bindings"][0]["work_item_ref"] = "https://github.com/Luminous-Dynamics/mycelix/issues/9999"
    elif mutation == "duplicate_owner_binding":
        profile["evidence_bindings"].append(copy.deepcopy(profile["evidence_bindings"][0]))
    elif mutation == "missing_uncertainty_owner":
        profile["evidence_bindings"] = [
            item for item in profile["evidence_bindings"]
            if item["owner_id"] != "mycelix-uncertainty"
        ]
    elif mutation == "programme_profile_asserted":
        profile["intended_use"]["programme_profile_ref"] = "programme-profile"
    elif mutation == "real_site_reference":
        profile["mission"]["facility_profile_ref"] = "REAL-FACILITY-REF"
    elif mutation == "passport_schema_uri_substitution":
        profile["evidence_bindings"][0]["schema_uri"] = "https://example.invalid/not-the-passport-schema"
    elif mutation == "e003_reference_url_substitution":
        profile["external_references"][0]["url"] = "https://example.invalid/not-who"
    elif mutation == "duplicate_external_reference":
        profile["external_references"][1] = copy.deepcopy(profile["external_references"][0])
    elif mutation == "real_appliance_identity":
        profile["appliance"]["model"] = "Vestfrost VLS 086A RF AC"
    else:
        raise AssertionError(f"Unknown frozen mutation: {mutation}")


class ColdChainAdapterT0Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fixture = load_json(FIXTURE)
        cls.schema = load_json(SCHEMA)
        cls.corpus = load_json(CORPUS)

    def test_schema_is_valid_draft_2020_12(self):
        Draft202012Validator.check_schema(self.schema)

    def test_base_fixture_is_valid_but_never_service_qualified(self):
        result = validate_profile(copy.deepcopy(self.fixture), self.schema)
        self.assertTrue(result["valid"], result["errors"])
        self.assertEqual(result["service_disposition"], "NOT_ASSESSABLE_T0_SYNTHETIC_ONLY")
        self.assertEqual(result["service_credit"], "NO_CREDIT_NOT_ASSESSABLE")
        self.assertFalse(result["deployment_authorized"])
        self.assertFalse(result["physical_work_authorized"])
        self.assertFalse(result["clinical_decision_authorized"])
        self.assertFalse(result["stock_release_authorized"])

    def test_all_evidence_bindings_are_reference_only_and_exact(self):
        result = validate_profile(copy.deepcopy(self.fixture), self.schema)
        self.assertTrue(result["valid"], result["errors"])
        bindings = self.fixture["evidence_bindings"]
        self.assertEqual(len(bindings), 8)
        self.assertEqual(len({item["owner_id"] for item in bindings}), 8)
        for binding in bindings:
            self.assertEqual(binding["binding_state"], "REFERENCE_ONLY")
            self.assertIsNone(binding["contract_revision"])
            self.assertIsNone(binding["output_receipt_ref"])
            self.assertIsNone(binding["content_digest"])

    def test_measurand_channel_is_explicitly_unadmitted(self):
        channel = self.fixture["monitoring"]["measurement_channel"]
        self.assertEqual(channel["owner_id"], "mycelix-cold-chain-measurand")
        self.assertEqual(channel["binding_state"], "PROPOSED_NOT_ADMITTED")
        self.assertIsNone(channel["channel_profile_id"])
        self.assertEqual(channel["proposal_ref"], "https://github.com/Luminous-Dynamics/mycelix/issues/7126")

    def test_power_interruption_is_not_immediate_thermal_failure(self):
        power = self.fixture["power_dependency"]
        self.assertEqual(power["interruption_semantics"], "DEPENDENCY_EVENT_ONLY")
        self.assertFalse(power["thermal_failure_inferred"])
        self.assertEqual(self.fixture["service_claim"]["status"], "NOT_ASSESSABLE")

    def test_no_generic_temperature_threshold_or_holdover_is_present(self):
        envelope = self.fixture["thermal_envelope"]
        for field in (
            "qualified_min_milli_c", "qualified_max_milli_c", "freeze_threshold_milli_c",
            "allowed_excursion_seconds", "holdover_seconds", "ambient_test_min_milli_c",
            "ambient_test_max_milli_c",
        ):
            self.assertIsNone(envelope[field], field)
        self.assertEqual(envelope["status"], "UNKNOWN")

    def test_no_exact_product_pqs_listing_is_asserted(self):
        listing = self.fixture["pqs_listing"]
        self.assertEqual(listing["listing_status"], "UNKNOWN")
        self.assertIsNone(listing["catalogue_code"])
        self.assertIsNone(listing["product_record_uri"])
        self.assertIsNone(listing["snapshot_digest"])

    def test_no_commissioning_or_mapping_is_asserted(self):
        commissioning = self.fixture["commissioning"]
        self.assertEqual(commissioning["status"], "UNKNOWN")
        for field in (
            "commissioning_record_ref", "temperature_mapping_ref", "mapping_revision",
            "mapped_configuration_revision", "loading_configuration_ref",
            "verification_report_ref", "verified_at",
        ):
            self.assertIsNone(commissioning[field], field)

    def test_no_e006_installed_monitoring_device_is_asserted(self):
        e006 = self.fixture["monitoring"]["e006_reference"]
        self.assertEqual(e006["status"], "UNKNOWN")
        self.assertIsNone(e006["product_code"])
        self.assertIsNone(e006["product_record_uri"])

    def test_passport_binding_is_pointer_only(self):
        passport = self.fixture["monitoring"]["passport_binding"]
        self.assertEqual(passport["binding_state"], "REFERENCE_ONLY")
        self.assertIsNone(passport["instrument_record_ref"])
        self.assertIsNone(passport["calibration_record_ref"])
        self.assertIsNone(passport["installation_record_ref"])
        self.assertEqual(passport["sample_observation_refs"], [])
        self.assertIsNone(passport["receipt_ref"])

    def test_stream_timebase_binding_is_pointer_only(self):
        stream = self.fixture["monitoring"]["stream_binding"]
        self.assertEqual(stream["binding_state"], "REFERENCE_ONLY")
        self.assertIsNone(stream["stream_id"])
        self.assertIsNone(stream["clock_domain_id"])
        self.assertIsNone(stream["boot_epoch_id"])
        self.assertIsNone(stream["series_receipt_ref"])

    def test_condition_uncertainty_and_invalidation_are_separate_owners(self):
        monitoring = self.fixture["monitoring"]
        self.assertEqual(monitoring["condition_binding"]["owner_id"], "mycelix-condition-applicability")
        self.assertEqual(monitoring["uncertainty_binding"]["owner_id"], "mycelix-uncertainty")
        self.assertEqual(monitoring["invalidation_binding"]["owner_id"], "mycelix-metrology-invalidation")
        self.assertIsNone(monitoring["condition_binding"]["condition_profile_ref"])
        self.assertIsNone(monitoring["uncertainty_binding"]["uncertainty_budget_ref"])
        self.assertIsNone(monitoring["invalidation_binding"]["dependency_graph_ref"])

    def test_external_who_references_are_not_site_or_product_evidence(self):
        references = self.fixture["external_references"]
        self.assertEqual(
            {item["reference_id"] for item in references},
            {"WHO-IMD-PQS-E003", "WHO-IMD-PQS-E006"},
        )
        self.assertTrue(all(item["binding_state"] == "REFERENCE_ONLY" for item in references))
        self.assertTrue(all(item["product_or_site_evidence"] is False for item in references))

    def test_fourteen_missing_evidence_dimensions_remain_explicit(self):
        result = validate_profile(copy.deepcopy(self.fixture), self.schema)
        self.assertEqual(len(result["missing_evidence_dimensions"]), 14)
        self.assertIn("ADMITTED_COLD_CHAIN_SPECIFIC_MEASURAND", result["missing_evidence_dimensions"])
        self.assertIn("APPLIANCE_SPECIFIC_THERMAL_AND_HOLDOVER_ENVELOPE", result["missing_evidence_dimensions"])

    def test_duplicate_json_members_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "duplicate.json"
            path.write_text('{"schema_version":"x","schema_version":"y"}', encoding="utf-8")
            with self.assertRaises(DuplicateKeyError):
                load_json(path)

    def test_non_finite_json_constants_are_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "nan.json"
            path.write_text('{"value":NaN}', encoding="utf-8")
            with self.assertRaises(ValueError):
                load_json(path)

    def test_malformed_root_is_rejected_without_crashing(self):
        result = validate_profile(["not", "an", "object"], self.schema)
        self.assertFalse(result["valid"])
        self.assertFalse(result["deployment_authorized"])

    def test_all_thirty_four_frozen_adversarial_mutations_are_rejected(self):
        self.assertEqual(self.corpus["expected_case_count"], 34)
        self.assertEqual(len(self.corpus["cases"]), 34)
        ids = [case["case_id"] for case in self.corpus["cases"]]
        self.assertEqual(len(ids), len(set(ids)))
        for case in self.corpus["cases"]:
            profile = copy.deepcopy(self.fixture)
            apply_mutation(profile, case["mutation"])
            result = validate_profile(profile, self.schema)
            self.assertFalse(result["valid"], case["case_id"])
            self.assertTrue(result["errors"], case["case_id"])
            self.assertEqual(
                case["expected"],
                "REJECTED_T0_CLAIM_PROMOTION_OR_OWNER_MISBINDING",
                case["case_id"],
            )
            self.assertFalse(result["deployment_authorized"], case["case_id"])
            self.assertFalse(result["clinical_decision_authorized"], case["case_id"])


    def test_passport_schema_uri_is_the_exact_owner_schema(self):
        passport = next(item for item in self.fixture["evidence_bindings"] if item["owner_id"] == "mycelix-instrument-passport")
        self.assertEqual(passport["schema_uri"], "https://github.com/Luminous-Dynamics/mycelix/blob/research/build-metrology-passport-v0.1/docs/metrology/BUILDING_INSTRUMENT_PASSPORT_SCHEMA_V0_1.json")

    def test_external_who_urls_are_canonical_and_distinct(self):
        references = {item["reference_id"]: item["url"] for item in self.fixture["external_references"]}
        self.assertEqual(references["WHO-IMD-PQS-E003"], "https://extranet.who.int/prequal/immunization-devices/e003-refrigerators-and-freezers")
        self.assertEqual(references["WHO-IMD-PQS-E006"], "https://extranet.who.int/prequal/immunization-devices/e006-temperature-monitoring-devices")
        self.assertEqual(len(references), 2)

    def test_appliance_identity_is_synthetic_not_a_real_product_claim(self):
        appliance = self.fixture["appliance"]
        for field in ("model", "variant", "hardware_revision", "firmware_revision", "configuration_revision"):
            self.assertTrue(appliance[field].startswith("SYNTHETIC-"), field)
if __name__ == "__main__":
    unittest.main()
