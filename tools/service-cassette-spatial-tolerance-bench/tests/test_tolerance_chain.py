import copy
import math
import pathlib
import sys
import unittest
from dataclasses import dataclass

ROOT = pathlib.Path(__file__).resolve().parents[3]
TOOL = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOL))
from tolerance_chain import evaluate_chain  # noqa: E402

NOW = 10_000_000_000

@dataclass(frozen=True)
class FakeReceipt:
    admission: str
    reasons: tuple[str, ...] = ()


def fake_validator(record, *, now_ns):
    assert now_ns == NOW
    admission = record.get("_test_admission", "METRIC_OBSERVATION_CANDIDATE")
    reasons = ("FIXTURE_EVIDENCE_ONLY",) if admission == "EVIDENCE_ONLY" else ()
    if admission == "REJECTED":
        reasons = ("FIXTURE_INVALID",)
    return FakeReceipt(admission, reasons)


def observation(oid, child, x, *, sample_sequence=1, convention="LEFT_PARENT", provenance="MEASURED", scale=1.0, epoch=7):
    matrix = [[0.0 for _ in range(6)] for _ in range(6)]
    for i in range(3): matrix[i][i] = 1e-8
    for i in range(3, 6): matrix[i][i] = 1e-8
    return {
        "schema_version": "symtropy.spatial-observation/0.1",
        "observation_id": oid,
        "producer_id": "metrology:station-01",
        "sample_sequence": sample_sequence,
        "provenance_class": provenance,
        "sensor": {"sensor_id": "tracker-01", "acquisition_id": f"acq-{oid}", "sensor_kind": "EXTERNAL_TRACKER"},
        "calibration_ref": "calibration://tracker-01/v1",
        "frame": {
            "parent_frame_id": "metrology:bench-01", "child_frame_id": child,
            "frame_epoch": epoch, "coordinate_convention": "ENU_RH",
            "meters_per_unit": scale, "transform_semantics": "PARENT_FROM_CHILD"
        },
        "time": {"clock_domain_id": "clock:bench", "capture_time_ns": NOW-10_000_000,
                 "clock_mapping": {"status": "VERIFIED", "mapping_id": "map-01",
                                  "mapped_runtime_time_ns": NOW-10_000_000,
                                  "uncertainty_ns": 1000, "verification_ref": "clock://map-01"}},
        "pose": {"translation": [x, 0.0, 0.0], "quaternion_xyzw": [0.0, 0.0, 0.0, 1.0]},
        "uncertainty": {"representation": "COVARIANCE_6X6",
                        "ordering": ["TX", "TY", "TZ", "RX", "RY", "RZ"],
                        "perturbation_convention": convention, "matrix": matrix},
        "tracking_status": "TRACKING", "evidence_refs": [f"capture://{oid}"]
    }


def fixture():
    parent = {"parent_frame_id": "metrology:bench-01", "frame_epoch": 7,
              "coordinate_convention": "ENU_RH", "meters_per_unit": 1.0}
    contributors = []
    observations = []
    stages = [
        ("HOST_AS_BUILT", "host-datum", 0.0010),
        ("MODULE_FACTORY", "module-port", 0.0015),
        ("INSTALLATION", "installed-reference", 0.0005),
    ]
    for i, (stage, child, x) in enumerate(stages):
        oid = f"obs-{stage.lower()}"
        observations.append(observation(oid, child, x, sample_sequence=i + 1))
        contributors.append({
            "stage": stage, "observation_id": oid, "child_frame_id": child,
            "nominal_translation_m": [0.0, 0.0, 0.0],
            "nominal_quaternion_xyzw": [0.0, 0.0, 0.0, 1.0],
            "translation_sign": 1, "rotation_sign": 1,
            "allocated_translation_tolerance_m": [0.003, 0.003, 0.003],
            "allocated_rotation_tolerance_rad": 0.002,
        })
    observations.append(observation("obs-final", "cassette-port-final", 0.0031, sample_sequence=4))
    manifest = {
        "schema_version": "symtropy.service-cassette-tolerance-chain/0.1",
        "case_id": "SCTC-POS-001", "uncertainty_guard_factor": 2.0,
        "reference_frame": parent,
        "interfaces": [{
            "interface_id": "water-loop-inlet", "stack_method": "WORST_CASE_LINEAR_ORDERED_QUATERNION",
            "total_translation_tolerance_m": [0.01, 0.01, 0.01],
            "total_rotation_tolerance_rad": 0.008,
            "reconciliation_translation_tolerance_m": [0.0015, 0.0015, 0.0015],
            "reconciliation_rotation_tolerance_rad": 0.002,
            "contributors": contributors,
            "installed_measurement": {"observation_id": "obs-final", "child_frame_id": "cassette-port-final",
                                       "nominal_translation_m": [0.0,0.0,0.0],
                                       "nominal_quaternion_xyzw": [0.0,0.0,0.0,1.0]}
        }]
    }
    return manifest, observations


class ToleranceChainTests(unittest.TestCase):
    def evaluate(self, manifest=None, observations=None):
        m, o = fixture()
        return evaluate_chain(manifest if manifest is not None else m,
                              observations if observations is not None else o,
                              now_ns=NOW, observation_validator=fake_validator)

    def test_valid_chain_accepts(self):
        result = self.evaluate()
        self.assertEqual(result.disposition, "ACCEPT")
        self.assertFalse(result.action_authorized)
        self.assertEqual(result.interface_results[0]["disposition"], "ACCEPT")

    def test_missing_contributor_observation_defers(self):
        m, o = fixture(); o = [x for x in o if x["observation_id"] != "obs-module_factory"]
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "DEFER")
        self.assertIn("CONTRIBUTOR_OBSERVATION_MISSING", result.reason_codes)

    def test_missing_installed_observation_defers(self):
        m, o = fixture(); o = o[:-1]
        result = self.evaluate(m, o)
        self.assertIn("INSTALLED_OBSERVATION_MISSING", result.reason_codes)

    def test_stale_or_evidence_only_observation_defers(self):
        m, o = fixture(); o[0]["_test_admission"] = "EVIDENCE_ONLY"
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "DEFER")
        self.assertIn("OBSERVATION_NOT_METRIC_CANDIDATE", result.reason_codes)

    def test_rejected_observation_rejects(self):
        m, o = fixture(); o[0]["_test_admission"] = "REJECTED"
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("CONTRIBUTOR_OBSERVATION_REJECTED", result.reason_codes)

    def test_authored_observation_cannot_become_measurement(self):
        m, o = fixture(); o[0]["provenance_class"] = "AUTHORED"
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "DEFER")
        self.assertIn("OBSERVATION_NOT_MEASURED", result.reason_codes)

    def test_simulated_observation_cannot_become_measurement(self):
        m, o = fixture(); o[0]["provenance_class"] = "SIMULATED"
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "DEFER")

    def test_wrong_parent_frame_defers(self):
        m, o = fixture(); o[0]["frame"]["parent_frame_id"] = "world:other"
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "DEFER")
        self.assertIn("PARENT_FRAME_MISMATCH", result.reason_codes)
        self.assertNotIn("TRANSLATION_CHAIN_NOT_CLOSED_0", result.reason_codes)

    def test_wrong_frame_epoch_defers(self):
        m, o = fixture(); o[0]["frame"]["frame_epoch"] += 1
        result = self.evaluate(m, o)
        self.assertIn("FRAME_EPOCH_MISMATCH", result.reason_codes)
        self.assertNotIn("TRANSLATION_CHAIN_NOT_CLOSED_0", result.reason_codes)

    def test_wrong_coordinate_convention_defers(self):
        m, o = fixture(); o[0]["frame"]["coordinate_convention"] = "NED_RH"
        result = self.evaluate(m, o)
        self.assertIn("COORDINATE_CONVENTION_MISMATCH", result.reason_codes)

    def test_wrong_units_defer(self):
        m, o = fixture(); o[0]["frame"]["meters_per_unit"] = 0.001
        result = self.evaluate(m, o)
        self.assertIn("FRAME_SCALE_MISMATCH", result.reason_codes)

    def test_wrong_child_frame_defers(self):
        m, o = fixture(); o[0]["frame"]["child_frame_id"] = "different-child"
        result = self.evaluate(m, o)
        self.assertIn("CHILD_FRAME_MISMATCH", result.reason_codes)

    def test_non_tracking_observation_defers(self):
        m, o = fixture(); o[0]["tracking_status"] = "LIMITED"
        result = self.evaluate(m, o)
        self.assertIn("TRACKING_NOT_STABLE", result.reason_codes)

    def test_right_body_covariance_is_not_silently_converted(self):
        m, o = fixture(); o[0]["uncertainty"]["perturbation_convention"] = "RIGHT_BODY"
        result = self.evaluate(m, o)
        self.assertIn("COVARIANCE_CONVENTION_UNSUPPORTED", result.reason_codes)

    def test_duplicate_observation_ids_reject(self):
        m, o = fixture(); o[-1] = copy.deepcopy(o[0])
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("DUPLICATE_OBSERVATION_ID", result.reason_codes)

    def test_observation_reuse_across_chain_rejects(self):
        m, o = fixture()
        m["interfaces"][0]["contributors"][1]["observation_id"] = m["interfaces"][0]["contributors"][0]["observation_id"]
        result = self.evaluate(m, o)
        self.assertIn("OBSERVATION_REUSED_ACROSS_CHAIN", result.reason_codes)

    def test_installed_observation_reuse_rejects(self):
        m, o = fixture()
        m["interfaces"][0]["installed_measurement"]["observation_id"] = m["interfaces"][0]["contributors"][0]["observation_id"]
        result = self.evaluate(m, o)
        self.assertIn("INSTALLED_OBSERVATION_REUSED", result.reason_codes)

    def test_wrong_stage_order_rejects(self):
        m, o = fixture(); m["interfaces"][0]["contributors"].reverse()
        result = self.evaluate(m, o)
        self.assertIn("CONTRIBUTOR_STAGE_SET_OR_ORDER_INVALID", result.reason_codes)

    def test_missing_stage_rejects(self):
        m, o = fixture(); m["interfaces"][0]["contributors"].pop()
        result = self.evaluate(m, o)
        self.assertIn("CONTRIBUTOR_STAGE_SET_OR_ORDER_INVALID", result.reason_codes)

    def test_allocated_tolerance_over_total_rejects(self):
        m, o = fixture(); m["interfaces"][0]["contributors"][0]["allocated_translation_tolerance_m"] = [0.02]*3
        result = self.evaluate(m, o)
        self.assertIn("ALLOCATED_STAGE_BUDGET_EXCEEDS_TOTAL", result.reason_codes)

    def test_stage_translation_exceed_rejects(self):
        m, o = fixture(); o[0]["pose"]["translation"][0] = 0.02
        result = self.evaluate(m, o)
        self.assertIn("STAGE_TRANSLATION_BUDGET_EXCEEDED_0", result.reason_codes)

    def test_final_translation_exceed_rejects(self):
        m, o = fixture(); o[-1]["pose"]["translation"][0] = 0.03
        result = self.evaluate(m, o)
        self.assertIn("FINAL_TRANSLATION_BUDGET_EXCEEDED_0", result.reason_codes)

    def test_chain_closure_mismatch_rejects(self):
        m, o = fixture(); o[-1]["pose"]["translation"][0] = 0.006
        result = self.evaluate(m, o)
        self.assertIn("TRANSLATION_CHAIN_NOT_CLOSED_0", result.reason_codes)

    def test_total_tolerance_allocation_cannot_be_compensated_by_good_axis(self):
        m, o = fixture(); m["interfaces"][0]["contributors"][2]["allocated_translation_tolerance_m"] = [0.003,0.003,0.003]
        m["interfaces"][0]["total_translation_tolerance_m"] = [0.005,0.02,0.02]
        result = self.evaluate(m, o)
        self.assertIn("ALLOCATED_STAGE_BUDGET_EXCEEDS_TOTAL", result.reason_codes)

    def test_frame_reference_invalid_rejects(self):
        m, o = fixture(); m["reference_frame"]["meters_per_unit"] = 0.0
        result = self.evaluate(m, o)
        self.assertIn("REFERENCE_FRAME_INVALID", result.reason_codes)

    def test_invalid_guard_rejects(self):
        m, o = fixture(); m["uncertainty_guard_factor"] = float("nan")
        result = self.evaluate(m, o)
        self.assertIn("UNCERTAINTY_GUARD_INVALID", result.reason_codes)

    def test_schema_version_mismatch_rejects(self):
        m, o = fixture(); m["schema_version"] = "old"
        result = self.evaluate(m, o)
        self.assertIn("MANIFEST_SCHEMA_VERSION_INVALID", result.reason_codes)

    def test_empty_interfaces_rejects(self):
        m, o = fixture(); m["interfaces"] = []
        result = self.evaluate(m, o)
        self.assertIn("INTERFACES_MISSING", result.reason_codes)

    def test_unreferenced_observation_rejects(self):
        m, o = fixture()
        o.append(observation("unused-observation", "unused-child", 0.0))
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("OBSERVATION_UNREFERENCED", result.reason_codes)

    def test_non_object_interface_rejects_whole_case(self):
        m, o = fixture()
        m["interfaces"].append("not-an-interface")
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("INTERFACE_NOT_OBJECT", result.reason_codes)
        self.assertEqual(result.interface_results[-1]["disposition"], "REJECT")

    def test_empty_observation_reference_rejects_contributor(self):
        m, o = fixture()
        m["interfaces"][0]["contributors"][0]["observation_id"] = ""
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("CONTRIBUTOR_FIELDS_INVALID", result.reason_codes)

    def test_result_is_input_order_stable_for_observation_list(self):
        m, o = fixture()
        first = self.evaluate(m, o).to_dict()
        second = self.evaluate(m, list(reversed(o))).to_dict()
        self.assertEqual(first, second)

    def test_contributor_sign_controls_stack_direction(self):
        m, o = fixture()
        m["interfaces"][0]["contributors"][1]["translation_sign"] = -1
        o[-1]["pose"]["translation"][0] = -0.0001
        result = self.evaluate(m, o)
        self.assertEqual(result.disposition, "ACCEPT")


    def test_batch_validator_receipt_count_mismatch_rejects(self):
        manifest, observations = fixture()
        result = evaluate_chain(
            manifest,
            observations,
            now_ns=NOW,
            observation_batch_validator=lambda records, *, now_ns: [],
        )
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("OBSERVATION_BATCH_RECEIPT_COUNT_INVALID", result.reason_codes)

    def test_batch_validator_exception_rejects(self):
        manifest, observations = fixture()
        def broken_batch(records, *, now_ns):
            raise RuntimeError("validator unavailable")
        result = evaluate_chain(
            manifest,
            observations,
            now_ns=NOW,
            observation_batch_validator=broken_batch,
        )
        self.assertEqual(result.disposition, "REJECT")
        self.assertIn("OBSERVATION_BATCH_VALIDATOR_ERROR", result.reason_codes)

    def test_output_never_authorizes_action(self):
        result = self.evaluate()
        self.assertFalse(result.action_authorized)
        self.assertFalse(result.to_dict()["action_authorized"])

    def test_multiple_interfaces_evaluated_independently(self):
        m, o = fixture()
        second = copy.deepcopy(m["interfaces"][0])
        second["interface_id"] = "data-port"
        for c in second["contributors"]:
            old = c["observation_id"]
            new = old + "-2"
            c["observation_id"] = new
            c["child_frame_id"] += "-2"
            duplicate = copy.deepcopy(next(x for x in o if x["observation_id"] == old))
            duplicate["observation_id"] = new
            duplicate["frame"]["child_frame_id"] = c["child_frame_id"]
            o.append(duplicate)
        inst = second["installed_measurement"]
        old = inst["observation_id"]; new=old+"-2"
        inst["observation_id"] = new; inst["child_frame_id"] += "-2"
        duplicate=copy.deepcopy(next(x for x in o if x["observation_id"]==old))
        duplicate["observation_id"]=new; duplicate["frame"]["child_frame_id"]=inst["child_frame_id"]
        o.append(duplicate)
        m["interfaces"].append(second)
        result = self.evaluate(m,o)
        self.assertEqual(result.disposition,"ACCEPT")
        self.assertEqual(len(result.interface_results),2)

    def test_duplicate_interface_id_rejects(self):
        m,o=fixture(); m["interfaces"].append(copy.deepcopy(m["interfaces"][0]))
        result=self.evaluate(m,o)
        self.assertIn("INTERFACE_ID_INVALID_OR_DUPLICATE",result.reason_codes)

    def test_wrong_manifest_now_rejects(self):
        m,o=fixture()
        result=evaluate_chain(m,o,now_ns=-1,observation_validator=fake_validator)
        self.assertIn("NOW_NS_INVALID",result.reason_codes)

    def test_final_rotation_exceed_rejects(self):
        m, o = fixture()
        angle = 0.02
        o[-1]["pose"]["quaternion_xyzw"] = [0.0, 0.0, math.sin(angle/2), math.cos(angle/2)]
        result = self.evaluate(m, o)
        self.assertIn("FINAL_ROTATION_BUDGET_EXCEEDED", result.reason_codes)

    def test_rotation_chain_closure_mismatch_rejects(self):
        m, o = fixture()
        m["interfaces"][0]["contributors"][0]["nominal_quaternion_xyzw"] = [0.0,0.0,0.0,1.0]
        o[0]["pose"]["quaternion_xyzw"] = [0.0,0.0,math.sin(0.003),math.cos(0.003)]
        result = self.evaluate(m, o)
        self.assertIn("ROTATION_CHAIN_NOT_CLOSED", result.reason_codes)

    def test_non_unit_nominal_quaternion_rejects(self):
        m, o = fixture(); m["interfaces"][0]["contributors"][0]["nominal_quaternion_xyzw"] = [0.0,0.0,0.0,2.0]
        result = self.evaluate(m,o)
        self.assertIn("CONTRIBUTOR_FIELDS_INVALID", result.reason_codes)

    def test_boolean_sign_rejects(self):
        m, o = fixture(); m["interfaces"][0]["contributors"][0]["translation_sign"] = True
        result = self.evaluate(m,o)
        self.assertIn("CONTRIBUTOR_FIELDS_INVALID", result.reason_codes)

    def test_large_uncertainty_can_fail_tolerance_even_when_nominal_residual_is_zero(self):
        m, o = fixture()
        for i in range(3): o[0]["uncertainty"]["matrix"][i][i] = 1e-5
        result = self.evaluate(m,o)
        self.assertIn("STAGE_TRANSLATION_BUDGET_EXCEEDED_0", result.reason_codes)


if __name__ == "__main__":
    unittest.main()