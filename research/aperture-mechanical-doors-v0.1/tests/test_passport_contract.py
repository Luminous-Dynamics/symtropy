import json
from pathlib import Path
import unittest

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[1]


class PassportContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schema = json.loads((ROOT / "motion-passport.schema.json").read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(cls.schema)
        cls.validator = Draft202012Validator(cls.schema)

    def load(self, relative_path):
        return json.loads((ROOT / relative_path).read_text(encoding="utf-8"))

    def test_synthetic_example_validates(self):
        passport = self.load("data/synthetic_reference_case.json")
        self.assertEqual(list(self.validator.iter_errors(passport)), [])

    def test_blank_template_validates(self):
        passport = self.load("data/motion-passport-template.json")
        self.assertEqual(list(self.validator.iter_errors(passport)), [])

    def test_physical_evidence_without_raw_measurements_is_rejected(self):
        passport = self.load("data/synthetic_reference_case.json")
        passport["specimen"]["evidence_class"] = "PROTOTYPE"
        passport["status"] = "observed"
        errors = list(self.validator.iter_errors(passport))
        self.assertTrue(any(list(error.path) in ([ "instrumentation" ], [ "measurement_files" ]) for error in errors))

    def test_lab_evidence_without_accreditation_scope_is_rejected(self):
        passport = self.load("data/synthetic_reference_case.json")
        passport["specimen"]["evidence_class"] = "LAB"
        passport["status"] = "observed"
        errors = list(self.validator.iter_errors(passport))
        self.assertTrue(any(list(error.path) == ["evidence", "accreditation_scope_reference"] for error in errors))


if __name__ == "__main__":
    unittest.main()
