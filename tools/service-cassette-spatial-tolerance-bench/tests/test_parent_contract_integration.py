"""Integration tests against the stacked parent PR #8161 validator."""
import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parents[1]
REPO_ROOT = HERE.parents[1]
PARENT = REPO_ROOT / "tools" / "embodied-reality-spatial-contract-bench"
sys.path.insert(0, str(PARENT))
sys.path.insert(0, str(HERE))

from spatial_contract import validate_batch, validate_observation
from tolerance_chain import evaluate_chain
from test_tolerance_chain import fixture, NOW


class ParentSpatialContractIntegrationTests(unittest.TestCase):
    def test_parent_dependency_is_present_in_stacked_branch(self):
        self.assertTrue((PARENT / "spatial_contract.py").is_file())

    def test_fixture_uses_parent_batch_preflight(self):
        manifest, observations = fixture()
        result = evaluate_chain(manifest, observations, now_ns=NOW)
        self.assertEqual(result.disposition, "ACCEPT", result.to_dict())
        self.assertFalse(result.action_authorized)

    def test_parent_preflight_rejects_authored_as_measured(self):
        manifest, observations = fixture()
        record = dict(observations[0])
        record["provenance_class"] = "AUTHORED"
        receipt = validate_observation(record, now_ns=NOW)
        self.assertNotEqual(receipt.admission, "METRIC_OBSERVATION_CANDIDATE")

    def test_parent_batch_rejects_duplicate_source_sequence(self):
        manifest, observations = fixture()
        observations[1]["sample_sequence"] = observations[0]["sample_sequence"]
        receipts = validate_batch(observations, now_ns=NOW)
        self.assertEqual(receipts[1].admission, "REJECTED")
        result = evaluate_chain(manifest, observations, now_ns=NOW)
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("CONTRIBUTOR_OBSERVATION_REJECTED", result.reason_codes)


if __name__ == "__main__":
    unittest.main()
