#!/usr/bin/env python3
"""Schema-only validation for the BENCH-SPACE-017 physical model run receipt.

This is not the eventual Rust semantic admission validator. It verifies JSON
Schema shape and explicit evidence-class/admission constraints only.
"""
from __future__ import annotations

import copy
import json
import pathlib
import unittest

from jsonschema import Draft202012Validator, FormatChecker

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "docs" / "research" / "PHYSICAL_MODEL_STATE_ENVELOPE_V0_1.schema.json"


def load_schema() -> dict:
    return json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))


def synthetic_fixture() -> dict:
    return {
        "record_type": "space_physical_model_run_receipt",
        "schema_version": "0.1.0",
        "evidence_class": "executed_model_run",
        "admission_class": "test_only",
        "model": {
            "family": "KESSLER_AT_HOME",
            "name": "synthetic-shape-only-example",
            "version": "2.00",
            "source_provenance": {
                "kind": "git_commit",
                "repository_url": "https://github.com/example/space-model",
                "commit_sha": "a" * 40,
            },
            "artifact_digest": "b" * 64,
            "configuration_digest": "c" * 64,
            "model_documentation_url": "https://www.kesslerathome.org/validation_v2.php",
        },
        "execution": {
            "run_id": "EXAMPLE-NOT-AN-ACTUAL-RUN",
            "status": "completed",
            "started_at": "2026-12-01T00:00:00Z",
            "completed_at": "2026-12-01T00:01:00Z",
            "toolchain": "example-only",
            "seed_protocol": "example-only",
            "seed_manifest_digest": "d" * 64,
            "receipt_digest": "e" * 64,
            "execution_environment": "synthetic shape fixture; no physical model executed",
        },
        "input_data": {
            "dataset_id": "example-dataset-not-real",
            "dataset_version": "0",
            "content_digest": "f" * 64,
            "license": "example-only",
            "data_origin": "synthetic_scenario",
            "data_as_of": "2026-12-01T00:00:00Z",
            "source_url": "https://example.org/dataset",
        },
        "scope": {
            "time_interval": {
                "start": "2026-12-01T00:00:00Z",
                "end": "2026-12-02T00:00:00Z",
            },
            "reference_frame": "Earth-centered inertial; exact realization must be specified",
            "time_scale": "UTC",
            "altitude_range_m": {"min": 200000, "max": 2000000},
            "object_size_range_m": {"min": 0.01, "max": 100},
            "object_classes": ["payload", "rocket_body", "fragment"],
            "included_species": ["catalogued_objects"],
            "excluded_populations": ["uncatalogued objects below declared scope"],
            "population_closure": "partial_known_exclusions",
            "altitude_binning_m": 10000,
        },
        "outputs": [
            {
                "metric_id": "object_count",
                "value": 1000,
                "unit": "objects",
                "semantic": "count",
                "support_scope": "declared altitude and size domain",
            }
        ],
        "uncertainty": {
            "aleatory": {"status": "unquantified", "description": "shape fixture only"},
            "parameter": {"status": "unquantified", "description": "shape fixture only"},
            "model_form": {"status": "unquantified", "description": "shape fixture only"},
            "input_data": {"status": "unquantified", "description": "shape fixture only"},
            "calibration_status": "not_assessed",
        },
        "claim_limits": {
            "operational_use": "not_authorized",
            "physical_truth_established": False,
            "independent_validation_status": "not_assessed",
            "limitations": ["Synthetic schema shape fixture; no model execution or physical result."],
        },
    }


class PhysicalModelStateSchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.schema = load_schema()
        Draft202012Validator.check_schema(cls.schema)
        cls.validator = Draft202012Validator(cls.schema, format_checker=FormatChecker())

    def assert_rejected(self, mutate) -> None:
        record = copy.deepcopy(synthetic_fixture())
        mutate(record)
        self.assertTrue(list(self.validator.iter_errors(record)))

    def test_synthetic_execution_is_valid_only_as_test_only(self) -> None:
        self.assertEqual(list(self.validator.iter_errors(synthetic_fixture())), [])

    def test_public_catalogue_candidate_shape_is_valid(self) -> None:
        record = synthetic_fixture()
        record["admission_class"] = "candidate_for_physical_comparison"
        record["input_data"]["data_origin"] = "public_catalogue"
        self.assertEqual(list(self.validator.iter_errors(record)), [])

    def test_documentation_profile_rejected(self) -> None:
        self.assert_rejected(lambda x: x.update(record_type="documentation_profile"))

    def test_paper_reported_evidence_rejected(self) -> None:
        self.assert_rejected(lambda x: x.update(evidence_class="paper_reported"))

    def test_queued_execution_rejected(self) -> None:
        self.assert_rejected(lambda x: x["execution"].update(status="queued"))

    def test_missing_source_identity_rejected(self) -> None:
        self.assert_rejected(lambda x: x["model"].pop("source_provenance"))

    def test_missing_artifact_digest_rejected(self) -> None:
        self.assert_rejected(lambda x: x["model"].pop("artifact_digest"))

    def test_vendor_release_record_can_be_represented(self) -> None:
        record = synthetic_fixture()
        record["model"]["source_provenance"] = {
            "kind": "vendor_release",
            "publisher": "Kessler-at-home project",
            "release_identifier": "2.00",
            "source_availability": "closed",
            "release_url": "https://www.kesslerathome.org/",
        }
        self.assertEqual(list(self.validator.iter_errors(record)), [])

    def test_vendor_release_missing_identifier_rejected(self) -> None:
        self.assert_rejected(
            lambda x: x["model"].update(
                source_provenance={
                    "kind": "vendor_release",
                    "publisher": "example publisher",
                    "source_availability": "closed",
                }
            )
        )

    def test_unknown_source_provenance_kind_rejected(self) -> None:
        self.assert_rejected(
            lambda x: x["model"].update(
                source_provenance={"kind": "unknown", "identifier": "x"}
            )
        )

    def test_malformed_input_digest_rejected(self) -> None:
        self.assert_rejected(lambda x: x["input_data"].update(content_digest="not-a-digest"))

    def test_missing_reference_frame_rejected(self) -> None:
        self.assert_rejected(lambda x: x["scope"].pop("reference_frame"))

    def test_missing_object_size_coverage_rejected(self) -> None:
        self.assert_rejected(lambda x: x["scope"].pop("object_size_range_m"))

    def test_missing_output_unit_rejected(self) -> None:
        self.assert_rejected(lambda x: x["outputs"][0].pop("unit"))

    def test_false_physical_truth_claim_rejected(self) -> None:
        self.assert_rejected(lambda x: x["claim_limits"].update(physical_truth_established=True))

    def test_operational_authority_claim_rejected(self) -> None:
        self.assert_rejected(lambda x: x["claim_limits"].update(operational_use="authorized"))

    def test_nonexecuted_record_rejected(self) -> None:
        self.assert_rejected(lambda x: x["execution"].update(status="not_executed"))

    def test_synthetic_input_cannot_be_candidate_for_physical_comparison(self) -> None:
        self.assert_rejected(lambda x: x.update(admission_class="candidate_for_physical_comparison"))

    def test_unknown_top_level_key_rejected(self) -> None:
        self.assert_rejected(lambda x: x.update(optimistic_score=1.0))

    def test_schema_rejects_unbounded_metric_semantics(self) -> None:
        self.assert_rejected(lambda x: x["outputs"][0].update(semantic="probability_of_truth"))


if __name__ == "__main__":
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(PhysicalModelStateSchemaTests)
    result = unittest.TextTestRunner(verbosity=2).run(suite)
    raise SystemExit(0 if result.wasSuccessful() else 1)
