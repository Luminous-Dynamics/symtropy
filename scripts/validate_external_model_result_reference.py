#!/usr/bin/env python3
"""Schema-only validation for external model result references.

These records preserve provenance for external files or paper claims without
promoting them into completed model-run receipts.
"""
from __future__ import annotations

import copy
import json
import pathlib
import unittest

from jsonschema import Draft202012Validator, FormatChecker

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "docs" / "research" / "EXTERNAL_MODEL_RESULT_REFERENCE_V0_1.schema.json"
FIXTURE_DIR = ROOT / "docs" / "research" / "fixtures"


def load_json(path: pathlib.Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


class ExternalModelReferenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.schema = load_json(SCHEMA_PATH)
        Draft202012Validator.check_schema(cls.schema)
        cls.validator = Draft202012Validator(cls.schema, format_checker=FormatChecker())
        cls.opus = load_json(FIXTURE_DIR / "opus-esdc-baseline-artifact-reference-v0.1.json")
        cls.paper = load_json(FIXTURE_DIR / "opus-pmd-paper-zenodo-claim-reference-v0.1.json")
        cls.opus_species = load_json(FIXTURE_DIR / "opus-esdc-baseline-species-data-artifact-reference-v0.1.json")
        cls.opus_econ_source = load_json(FIXTURE_DIR / "opus-econ-parameters-substitution-source-reference-v0.1.json")
        cls.opus_solver_source = load_json(FIXTURE_DIR / "opus-open-access-substitution-lookup-source-reference-v0.1.json")

    def assert_rejected(self, record: dict) -> None:
        self.assertTrue(list(self.validator.iter_errors(record)))

    def test_opus_precomputed_artifact_reference_valid(self) -> None:
        self.assertEqual(list(self.validator.iter_errors(self.opus)), [])

    def test_opus_species_data_artifact_reference_valid(self) -> None:
        self.assertEqual(list(self.validator.iter_errors(self.opus_species)), [])

    def test_opus_econ_parameters_source_reference_valid(self) -> None:
        self.assertEqual(list(self.validator.iter_errors(self.opus_econ_source)), [])

    def test_opus_solver_source_reference_valid(self) -> None:
        self.assertEqual(list(self.validator.iter_errors(self.opus_solver_source)), [])

    def test_paper_zenodo_availability_claim_valid_without_execution_claim(self) -> None:
        self.assertEqual(list(self.validator.iter_errors(self.paper)), [])

    def test_precomputed_output_cannot_claim_execution(self) -> None:
        record = copy.deepcopy(self.opus)
        record["execution_claim"] = "executed"
        self.assert_rejected(record)

    def test_reference_cannot_claim_physical_truth(self) -> None:
        record = copy.deepcopy(self.opus)
        record["claim_limits"]["physical_truth_established"] = True
        self.assert_rejected(record)

    def test_reference_cannot_authorize_operations(self) -> None:
        record = copy.deepcopy(self.opus)
        record["claim_limits"]["operational_use"] = "authorized"
        self.assert_rejected(record)

    def test_missing_repository_commit_rejected(self) -> None:
        record = copy.deepcopy(self.opus)
        record["reference"].pop("repository_commit")
        self.assert_rejected(record)

    def test_malformed_git_blob_identifier_rejected(self) -> None:
        record = copy.deepcopy(self.opus)
        record["reference"]["artifact_git_blob_sha1"] = "not-a-git-blob"
        self.assert_rejected(record)

    def test_artifact_cannot_be_marked_as_publication_claim(self) -> None:
        record = copy.deepcopy(self.opus)
        record["reference_class"] = "publication_claim"
        self.assert_rejected(record)

    def test_unknown_retrieval_status_rejected(self) -> None:
        record = copy.deepcopy(self.opus)
        record["reference"]["retrieval_status"] = "executed_and_validated"
        self.assert_rejected(record)

    def test_configuration_absence_must_be_explicit(self) -> None:
        record = copy.deepcopy(self.opus)
        record.pop("input_configuration_binding")
        self.assert_rejected(record)

    def test_publication_reference_requires_resource_doi(self) -> None:
        record = copy.deepcopy(self.paper)
        record["reference"].pop("associated_resource_doi")
        self.assert_rejected(record)

    def test_paper_claim_cannot_be_marked_retrieved_without_status_change(self) -> None:
        record = copy.deepcopy(self.paper)
        record["reference"]["retrieval_status"] = "executed"
        self.assert_rejected(record)

    def test_output_semantics_must_be_declared(self) -> None:
        record = copy.deepcopy(self.opus)
        record["output_description"].pop("semantic_status")
        self.assert_rejected(record)

    def test_unexplained_top_level_fields_rejected(self) -> None:
        record = copy.deepcopy(self.opus)
        record["quality_score"] = 1.0
        self.assert_rejected(record)


if __name__ == "__main__":
    result = unittest.TextTestRunner(verbosity=2).run(
        unittest.defaultTestLoader.loadTestsFromTestCase(ExternalModelReferenceTests)
    )
    raise SystemExit(0 if result.wasSuccessful() else 1)
