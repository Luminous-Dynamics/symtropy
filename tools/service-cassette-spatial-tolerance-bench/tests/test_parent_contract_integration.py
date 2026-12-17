"""Integration test: this must execute against the parent PR's real validator."""
import json
import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parents[1]
REPO_ROOT = HERE.parents[2]
PARENT = REPO_ROOT / "tools" / "embodied-reality-spatial-contract-bench"
sys.path.insert(0, str(PARENT))
sys.path.insert(0, str(HERE))

try:
    from spatial_contract import validate_observation
except ImportError:
    validate_observation = None

from tolerance_chain import evaluate_chain
from test_tolerance_chain import fixture, NOW


class ParentSpatialContractIntegrationTests(unittest.TestCase):
    def test_parent_dependency_is_present_in_stacked_branch(self):
        self.assertTrue((PARENT / "spatial_contract.py").is_file())

    def test_fixture_uses_parent_observation_preflight(self):
        manifest, observations = fixture()
        result = evaluate_chain(manifest, observations, now_ns=NOW)
        self.assertEqual(result.disposition, "ACCEPT", result.to_dict())
        self.assertFalse(result.action_authorized)

    def test_parent_preflight_rejects_authored_as_measured(self):
        self.assertIsNotNone(validate_observation)
        manifest, observations = fixture()
        record = dict(observations[0])
        record["provenance_class"] = "AUTHORED"
        receipt = validate_observation(record, now_ns=NOW)
        self.assertNotEqual(receipt.admission, "METRIC_OBSERVATION_CANDIDATE")


if __name__ == "__main__":
    unittest.main()