import hashlib
import json
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import validate


class NanoObservationContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.fixture = json.loads((ROOT / "docs/research/nanomaterial-state/fixtures/feraspin-measurand-separation.synthetic.json").read_text())
        cls.observations = cls.fixture["observations"]
        cls.events = cls.fixture["preparation_events"]

    def test_full_fixture_passes(self):
        self.assertEqual(validate.run()["status"], "PASS")

    def test_dls_and_tem_are_not_same_measurand(self):
        self.assertEqual(validate.classify_measurand_pair(
            self.observations[0]["measurand"], self.observations[1]["measurand"]),
            "DISTINCT_MEASURANDS")

    def test_same_quantity_different_methods_are_comparable(self):
        a = dict(self.observations[0]["measurand"])
        b = dict(a)
        self.assertEqual(validate.classify_measurand_pair(a, b),
                         "COMPARABLE_MEASURAND_METHOD_COMPARISON_REQUIRED")

    def test_shared_sample_lineage_detected(self):
        self.assertEqual(validate.dependency_relation(
            self.observations[0]["dependency_roots"], self.observations[1]["dependency_roots"]),
            "SHARED_DEPENDENCY")

    def test_unknown_dependency_not_called_independent(self):
        a = dict(self.observations[0]["dependency_roots"])
        b = dict(self.observations[1]["dependency_roots"])
        b["calibration"] = ""
        self.assertEqual(validate.dependency_relation(a, b), "UNKNOWN_DEPENDENCY")

    def test_source_bytes_verified_only_when_digest_and_length_match(self):
        raw = b"synthetic source bytes"
        evidence = {"artifact_sha256": hashlib.sha256(raw).hexdigest(), "artifact_byte_length": len(raw)}
        self.assertTrue(validate.verify_source_artifact_bytes(evidence, raw))
        self.assertFalse(validate.verify_source_artifact_bytes(evidence, raw + b"!"))

    def test_preparation_after_measurement_rejected(self):
        events = json.loads(json.dumps(self.events))
        events[0]["timestamp_utc"] = "2026-12-01T11:00:00Z"
        with self.assertRaises(ValueError):
            validate.validate_preparation_graph(events, self.observations)

    def test_lineage_root_change_rejected(self):
        events = json.loads(json.dumps(self.events))
        events[0]["output_lineage_root"] = "different-root"
        with self.assertRaises(ValueError):
            validate.validate_preparation_graph(events, self.observations)

    def test_dangling_preparation_id_rejected(self):
        observations = json.loads(json.dumps(self.observations))
        observations[0]["sample"]["preparation_event_ids"] = ["missing-event"]
        with self.assertRaises(ValueError):
            validate.validate_preparation_graph(self.events, observations)

    def test_duplicate_sample_producer_rejected(self):
        events = json.loads(json.dumps(self.events))
        events.append(dict(events[0], event_id="duplicate", input_sample_id="elsewhere"))
        with self.assertRaises(ValueError):
            validate.validate_preparation_graph(events, self.observations)


if __name__ == "__main__":
    unittest.main()
