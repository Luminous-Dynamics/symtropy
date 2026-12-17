# Copyright (C) 2026 Luminous Dynamics
# SPDX-License-Identifier: Apache-2.0 OR MIT
import copy
import math
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from spatial_contract import Admission, Policy, validate_batch, validate_observation


def covariance(diagonal=1e-4):
    return [[diagonal if i == j else 0.0 for j in range(6)] for i in range(6)]


def valid_record(oid="obs-001", seq=1):
    return {
        "schema_version": "symtropy.spatial-observation/0.1",
        "observation_id": oid,
        "producer_id": "device:headset-01",
        "sample_sequence": seq,
        "provenance_class": "MEASURED",
        "sensor": {"sensor_id": "camera-left", "acquisition_id": "capture-2026-001", "sensor_kind": "CAMERA"},
        "calibration_ref": "sha256:calibration-fixture-001",
        "frame": {
            "parent_frame_id": "world:building-A", "child_frame_id": "camera-left",
            "frame_epoch": 7, "coordinate_convention": "ENU_RH",
            "meters_per_unit": 1.0, "transform_semantics": "PARENT_FROM_CHILD"
        },
        "time": {
            "clock_domain_id": "device-clock:monotonic-01", "capture_time_ns": 9_990_000_000,
            "clock_mapping": {"status": "VERIFIED", "mapping_id": "clock-map-01",
                               "mapped_runtime_time_ns": 9_990_000_000, "uncertainty_ns": 100_000,
                               "verification_ref": "clock-verification://clock-map-01"}
        },
        "pose": {"translation": [1.0, 2.0, 3.0], "quaternion_xyzw": [0.0, 0.0, 0.0, 1.0]},
        "uncertainty": {"representation": "COVARIANCE_6X6",
                        "ordering": ["TX", "TY", "TZ", "RX", "RY", "RZ"],
                        "perturbation_convention": "RIGHT_BODY", "matrix": covariance()},
        "tracking_status": "TRACKING",
        "evidence_refs": ["capture://2026-001/frame-0001"]
    }


class SpatialContractTests(unittest.TestCase):
    def validate(self, rec, now=10_000_000_000, policy=Policy()):
        return validate_observation(rec, now_ns=now, policy=policy)

    def test_valid_measured_observation_is_candidate_not_authorization(self):
        receipt = self.validate(valid_record())
        self.assertEqual(receipt.admission, Admission.METRIC_OBSERVATION_CANDIDATE.value)
        self.assertFalse(receipt.action_authorized)

    def test_non_measured_authored_is_evidence_only(self):
        rec = valid_record()
        rec["provenance_class"] = "AUTHORED"
        rec.pop("sensor")
        rec.pop("calibration_ref")
        receipt = self.validate(rec)
        self.assertEqual(receipt.admission, Admission.EVIDENCE_ONLY.value)
        self.assertIn("NON_MEASURED_PROVENANCE", receipt.reasons)

    def test_simulated_not_promoted_to_physical_measurement(self):
        rec = valid_record()
        rec["provenance_class"] = "SIMULATED"
        rec.pop("sensor")
        rec.pop("calibration_ref")
        self.assertEqual(self.validate(rec).admission, Admission.EVIDENCE_ONLY.value)

    def test_inferred_not_promoted_to_physical_measurement(self):
        rec = valid_record()
        rec["provenance_class"] = "INFERRED"
        rec.pop("sensor")
        rec.pop("calibration_ref")
        self.assertEqual(self.validate(rec).admission, Admission.EVIDENCE_ONLY.value)

    def test_unknown_scale_is_evidence_only(self):
        rec = valid_record()
        rec["frame"]["meters_per_unit"] = None
        receipt = self.validate(rec)
        self.assertEqual(receipt.admission, Admission.EVIDENCE_ONLY.value)
        self.assertIn("UNKNOWN_METRIC_SCALE", receipt.reasons)

    def test_zero_scale_is_rejected(self):
        rec = valid_record()
        rec["frame"]["meters_per_unit"] = 0.0
        self.assertEqual(self.validate(rec).admission, Admission.REJECTED.value)

    def test_negative_scale_is_rejected(self):
        rec = valid_record()
        rec["frame"]["meters_per_unit"] = -1.0
        self.assertEqual(self.validate(rec).admission, Admission.REJECTED.value)

    def test_unmapped_clock_is_evidence_only(self):
        rec = valid_record()
        rec["time"]["clock_mapping"] = {"status": "UNMAPPED"}
        receipt = self.validate(rec)
        self.assertEqual(receipt.admission, Admission.EVIDENCE_ONLY.value)
        self.assertIn("CLOCK_DOMAIN_UNMAPPED", receipt.reasons)

    def test_clock_uncertainty_above_policy_is_evidence_only(self):
        rec = valid_record()
        rec["time"]["clock_mapping"]["uncertainty_ns"] = 5_000_000
        self.assertIn("CLOCK_MAPPING_UNCERTAINTY_EXCEEDED", self.validate(rec).reasons)

    def test_stale_observation_is_evidence_only(self):
        rec = valid_record()
        rec["time"]["clock_mapping"]["mapped_runtime_time_ns"] = 1
        self.assertIn("OBSERVATION_STALE", self.validate(rec).reasons)

    def test_future_observation_is_evidence_only(self):
        rec = valid_record()
        rec["time"]["clock_mapping"]["mapped_runtime_time_ns"] = 20_000_000_000
        self.assertIn("OBSERVATION_FROM_FUTURE", self.validate(rec).reasons)

    def test_limited_tracking_is_evidence_only(self):
        rec = valid_record()
        rec["tracking_status"] = "LIMITED"
        self.assertIn("TRACKING_LIMITED", self.validate(rec).reasons)

    def test_lost_tracking_is_evidence_only(self):
        rec = valid_record()
        rec["tracking_status"] = "LOST"
        self.assertIn("TRACKING_LOST", self.validate(rec).reasons)

    def test_non_unit_quaternion_is_rejected(self):
        rec = valid_record()
        rec["pose"]["quaternion_xyzw"] = [0.0, 0.0, 0.0, 2.0]
        self.assertIn("NON_UNIT_QUATERNION", self.validate(rec).reasons)

    def test_zero_quaternion_is_rejected(self):
        rec = valid_record()
        rec["pose"]["quaternion_xyzw"] = [0.0, 0.0, 0.0, 0.0]
        self.assertEqual(self.validate(rec).admission, Admission.REJECTED.value)

    def test_non_finite_translation_is_rejected(self):
        rec = valid_record()
        rec["pose"]["translation"][0] = float("nan")
        self.assertIn("INVALID_TRANSLATION", self.validate(rec).reasons)

    def test_non_symmetric_covariance_is_rejected(self):
        rec = valid_record()
        rec["uncertainty"]["matrix"][0][1] = 0.1
        self.assertIn("NON_SYMMETRIC_COVARIANCE", self.validate(rec).reasons)

    def test_non_psd_covariance_is_rejected(self):
        rec = valid_record()
        m = covariance()
        m[0][0] = 1.0
        m[1][1] = 1.0
        m[0][1] = m[1][0] = 2.0
        rec["uncertainty"]["matrix"] = m
        self.assertIn("NON_PSD_COVARIANCE", self.validate(rec).reasons)

    def test_valid_correlated_covariance_is_accepted(self):
        rec = valid_record()
        m = covariance(1.0)
        m[0][1] = m[1][0] = 0.25
        rec["uncertainty"]["matrix"] = m
        self.assertEqual(self.validate(rec).admission, Admission.METRIC_OBSERVATION_CANDIDATE.value)

    def test_bad_covariance_shape_is_rejected(self):
        rec = valid_record()
        rec["uncertainty"]["matrix"] = [[1.0, 0.0]]
        self.assertIn("INVALID_COVARIANCE_SHAPE", self.validate(rec).reasons)

    def test_unknown_covariance_convention_is_rejected(self):
        rec = valid_record()
        rec["uncertainty"]["perturbation_convention"] = "UNDECLARED"
        self.assertIn("UNSUPPORTED_PERTURBATION_CONVENTION", self.validate(rec).reasons)

    def test_unknown_frame_convention_is_rejected(self):
        rec = valid_record()
        rec["frame"]["coordinate_convention"] = "MAGIC"
        self.assertIn("UNSUPPORTED_COORDINATE_CONVENTION", self.validate(rec).reasons)

    def test_wrong_transform_direction_is_rejected(self):
        rec = valid_record()
        rec["frame"]["transform_semantics"] = "CHILD_FROM_PARENT"
        self.assertIn("UNSUPPORTED_TRANSFORM_SEMANTICS", self.validate(rec).reasons)

    def test_self_referential_frame_is_rejected(self):
        rec = valid_record()
        rec["frame"]["child_frame_id"] = rec["frame"]["parent_frame_id"]
        self.assertIn("SELF_REFERENTIAL_FRAME", self.validate(rec).reasons)

    def test_missing_evidence_reference_is_rejected(self):
        rec = valid_record()
        rec["evidence_refs"] = []
        self.assertIn("MISSING_OR_INVALID_EVIDENCE_REFS", self.validate(rec).reasons)

    def test_measured_without_sensor_binding_is_rejected(self):
        rec = valid_record()
        rec.pop("sensor")
        self.assertIn("MEASURED_SOURCE_MISSING_SENSOR_BINDING", self.validate(rec).reasons)

    def test_measured_without_calibration_ref_is_rejected(self):
        rec = valid_record()
        rec.pop("calibration_ref")
        self.assertIn("MEASURED_SOURCE_MISSING_CALIBRATION_REF", self.validate(rec).reasons)

    def test_wrong_schema_version_is_rejected(self):
        rec = valid_record()
        rec["schema_version"] = "future"
        self.assertIn("UNSUPPORTED_SCHEMA_VERSION", self.validate(rec).reasons)

    def test_duplicate_observation_id_rejected_in_batch(self):
        a = valid_record("same", 1)
        b = valid_record("same", 2)
        receipts = validate_batch([a, b], now_ns=10_000_000_000)
        self.assertEqual(receipts[1].admission, Admission.REJECTED.value)
        self.assertIn("DUPLICATE_OBSERVATION_ID", receipts[1].reasons)

    def test_duplicate_source_sequence_rejected_in_batch(self):
        a = valid_record("a", 1)
        b = valid_record("b", 1)
        receipts = validate_batch([a, b], now_ns=10_000_000_000)
        self.assertEqual(receipts[1].admission, Admission.REJECTED.value)
        self.assertIn("DUPLICATE_SOURCE_SEQUENCE", receipts[1].reasons)

    def test_receipt_digest_is_deterministic(self):
        a = valid_record()
        b = copy.deepcopy(a)
        self.assertEqual(self.validate(a).record_sha256, self.validate(b).record_sha256)

    def test_policy_can_tighten_freshness(self):
        rec = valid_record()
        receipt = self.validate(rec, policy=Policy(max_age_ns=1_000_000))
        self.assertIn("OBSERVATION_STALE", receipt.reasons)

    def test_contract_never_authorizes_actions(self):
        self.assertFalse(self.validate(valid_record()).action_authorized)

    def test_noncanonical_nan_record_has_no_digest(self):
        rec = valid_record()
        rec["pose"]["translation"][0] = float("nan")
        receipt = self.validate(rec)
        self.assertIsNone(receipt.record_sha256)
        self.assertIn("NON_CANONICAL_JSON_RECORD_NO_DIGEST", receipt.reasons)

    def test_clock_verified_without_evidence_reference_is_rejected(self):
        rec = valid_record()
        rec["time"]["clock_mapping"].pop("verification_ref")
        self.assertIn("MISSING_CLOCK_VERIFICATION_REF", self.validate(rec).reasons)

    def test_unknown_top_level_property_is_rejected(self):
        rec = valid_record()
        rec["unreviewed_authority"] = True
        self.assertIn("UNKNOWN_TOP_LEVEL_FIELDS", self.validate(rec).reasons)

    def test_unknown_nested_property_is_rejected(self):
        rec = valid_record()
        rec["frame"]["implicit_axis_guess"] = True
        self.assertIn("UNKNOWN_FRAME_FIELDS", self.validate(rec).reasons)

    def test_unhashable_provenance_value_is_rejected_without_crash(self):
        rec = valid_record()
        rec["provenance_class"] = ["MEASURED"]
        self.assertEqual(self.validate(rec).admission, Admission.REJECTED.value)

    def test_unhashable_tracking_value_is_rejected_without_crash(self):
        rec = valid_record()
        rec["tracking_status"] = {"state": "TRACKING"}
        self.assertEqual(self.validate(rec).admission, Admission.REJECTED.value)

    def test_unhashable_clock_status_is_rejected_without_crash(self):
        rec = valid_record()
        rec["time"]["clock_mapping"]["status"] = ["VERIFIED"]
        self.assertEqual(self.validate(rec).admission, Admission.REJECTED.value)

    def test_unhashable_sensor_kind_is_rejected_without_crash(self):
        rec = valid_record()
        rec["sensor"]["sensor_kind"] = {"kind": "CAMERA"}
        self.assertEqual(self.validate(rec).admission, Admission.REJECTED.value)

    def test_singular_positive_semidefinite_covariance_is_accepted(self):
        rec = valid_record()
        rec["uncertainty"]["matrix"] = [[0.0 if i == j else 0.0 for j in range(6)] for i in range(6)]
        self.assertEqual(self.validate(rec).admission, Admission.METRIC_OBSERVATION_CANDIDATE.value)

    def test_large_finite_psd_covariance_is_checked_without_overflow(self):
        rec = valid_record()
        rec["uncertainty"]["matrix"] = [[1e300 if i == j else 0.0 for j in range(6)] for i in range(6)]
        self.assertEqual(self.validate(rec).admission, Admission.METRIC_OBSERVATION_CANDIDATE.value)

    def test_negative_capture_time_is_rejected(self):
        rec = valid_record()
        rec["time"]["capture_time_ns"] = -1
        self.assertIn("INVALID_CAPTURE_TIME", self.validate(rec).reasons)

    def test_negative_mapped_runtime_time_is_rejected(self):
        rec = valid_record()
        rec["time"]["clock_mapping"]["mapped_runtime_time_ns"] = -1
        self.assertIn("INVALID_MAPPED_RUNTIME_TIME", self.validate(rec).reasons)

    def test_non_measured_can_omit_sensor_and_calibration(self):
        rec = valid_record()
        rec["provenance_class"] = "SIMULATED"
        rec.pop("sensor")
        rec.pop("calibration_ref")
        self.assertEqual(self.validate(rec).admission, Admission.EVIDENCE_ONLY.value)


if __name__ == "__main__":
    unittest.main()
