import json
import pathlib
import sys
import unittest
from jsonschema import Draft202012Validator

HERE = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE))
from test_tolerance_chain import fixture  # noqa: E402


class SchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        schema_path = HERE / "schema" / "service-cassette-tolerance-chain-v0.1.schema.json"
        cls.schema = json.loads(schema_path.read_text())
        Draft202012Validator.check_schema(cls.schema)
        cls.validator = Draft202012Validator(cls.schema)
        cls.manifest, _ = fixture()

    def test_schema_validates(self):
        self.assertTrue(self.validator.is_valid(self.manifest), list(self.validator.iter_errors(self.manifest)))

    def test_unknown_top_level_rejected(self):
        value = dict(self.manifest)
        value["unknown"] = 1
        self.assertFalse(self.validator.is_valid(value))

    def test_missing_contributor_rejected(self):
        value = json.loads(json.dumps(self.manifest))
        value["interfaces"][0]["contributors"].pop()
        self.assertFalse(self.validator.is_valid(value))

    def test_unknown_interface_field_rejected(self):
        value = json.loads(json.dumps(self.manifest))
        value["interfaces"][0]["unexpected"] = 1
        self.assertFalse(self.validator.is_valid(value))

    def test_wrong_stage_literal_rejected(self):
        value = json.loads(json.dumps(self.manifest))
        value["interfaces"][0]["contributors"][0]["stage"] = "OTHER"
        self.assertFalse(self.validator.is_valid(value))

    def test_positive_and_negative_cases_are_deterministic(self):
        self.assertTrue(self.validator.is_valid(self.manifest))
        self.assertFalse(self.validator.is_valid({"schema_version": "bad"}))


if __name__ == "__main__":
    unittest.main()