# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Optional Draft 2020-12 schema checks; semantic validator has no dependencies."""
import json
import pathlib
import unittest

try:
    from jsonschema import Draft202012Validator
except ImportError:  # pragma: no cover
    Draft202012Validator = None

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "schema" / "spatial-observation-v0.1.schema.json"


def valid_record():
    zero = [[0.0 for _ in range(6)] for _ in range(6)]
    for i in range(6):
        zero[i][i] = 1e-4
    return {
        "schema_version": "symtropy.spatial-observation/0.1",
        "observation_id": "schema-positive-001",
        "producer_id": "device:test",
        "sample_sequence": 1,
        "provenance_class": "MEASURED",
        "sensor": {"sensor_id": "camera-0", "acquisition_id": "capture-0", "sensor_kind": "CAMERA"},
        "calibration_ref": "calibration://fixture-0",
        "frame": {"parent_frame_id": "world", "child_frame_id": "camera-0", "frame_epoch": 1,
                  "coordinate_convention": "ENU_RH", "meters_per_unit": 1.0,
                  "transform_semantics": "PARENT_FROM_CHILD"},
        "time": {"clock_domain_id": "device-monotonic", "capture_time_ns": 100,
                 "clock_mapping": {"status": "VERIFIED", "mapping_id": "map-0",
                                   "mapped_runtime_time_ns": 100, "uncertainty_ns": 1000,
                                   "verification_ref": "clock-map://fixture-0"}},
        "pose": {"translation": [0.0, 0.0, 0.0], "quaternion_xyzw": [0.0, 0.0, 0.0, 1.0]},
        "uncertainty": {"representation": "COVARIANCE_6X6",
                        "ordering": ["TX", "TY", "TZ", "RX", "RY", "RZ"],
                        "perturbation_convention": "RIGHT_BODY", "matrix": zero},
        "tracking_status": "TRACKING", "evidence_refs": ["capture://fixture-0/frame-0"],
    }


@unittest.skipUnless(Draft202012Validator is not None, "optional dependency jsonschema is not installed")
class SpatialObservationSchemaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(cls.schema)
        cls.validator = Draft202012Validator(cls.schema)

    def errors(self, record):
        return list(self.validator.iter_errors(record))

    def test_measured_record_with_sensor_and_calibration_is_valid(self):
        self.assertEqual(self.errors(valid_record()), [])

    def test_measured_record_requires_sensor_and_calibration(self):
        record = valid_record()
        del record["sensor"]
        self.assertTrue(self.errors(record))
        record = valid_record()
        del record["calibration_ref"]
        self.assertTrue(self.errors(record))

    def test_non_measured_record_can_omit_sensor_and_calibration(self):
        record = valid_record()
        record["provenance_class"] = "SIMULATED"
        del record["sensor"]
        del record["calibration_ref"]
        self.assertEqual(self.errors(record), [])

    def test_unknown_properties_are_rejected(self):
        record = valid_record()
        record["unreviewed_authority"] = True
        self.assertTrue(self.errors(record))

    def test_negative_capture_time_is_rejected(self):
        record = valid_record()
        record["time"]["capture_time_ns"] = -1
        self.assertTrue(self.errors(record))


if __name__ == "__main__":
    unittest.main()
