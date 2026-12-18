import copy
import json
import unittest
from pathlib import Path
from validate_culina_reference_profile import validate

PROFILE_PATH = Path(__file__).resolve().parents[1] / "benchmarks" / "culina-reference-kitchen" / "v0.1" / "profile.json"
PROFILE = json.loads(PROFILE_PATH.read_text())

class ProfileTests(unittest.TestCase):
    def clone(self):
        return copy.deepcopy(PROFILE)

    def test_reference_profile_passes(self):
        self.assertEqual(validate(self.clone()), [])

    def test_stale_geometry_cannot_be_admitted_silently(self):
        p=self.clone(); p["facility_binding"]["geometry_revision"]="rev-1"
        self.assertTrue(any("geometry_revision must remain null" in x for x in validate(p)))

    def test_physical_runs_must_remain_zero(self):
        p=self.clone(); p["facility_binding"]["physical_runs"]=1
        self.assertTrue(any("physical_runs must remain zero" in x for x in validate(p)))

    def test_constructed_cell_is_not_authorized_in_v01(self):
        p=self.clone(); p["facility_binding"]["constructed"]=True
        self.assertTrue(any("constructed must be false" in x for x in validate(p)))

    def test_duplicate_scenario_id_rejected(self):
        p=self.clone(); p["scenarios"][1]["scenario_id"]=p["scenarios"][0]["scenario_id"]
        self.assertTrue(any("scenario IDs must be unique" in x for x in validate(p)))

    def test_unknown_room_profile_rejected(self):
        p=self.clone(); p["scenarios"][0]["room_profiles"]=["imaginary_room"]
        self.assertTrue(any("unknown or missing room profile" in x for x in validate(p)))

    def test_unknown_task_reference_rejected(self):
        p=self.clone(); p["scenarios"][0]["task_ids"]=["not-a-real-task"]
        self.assertTrue(any("task reference missing" in x for x in validate(p)))

    def test_unknown_metric_reference_rejected(self):
        p=self.clone(); p["scenarios"][0]["metric_ids"]=["made_up_metric"]
        self.assertTrue(any("metric reference missing" in x for x in validate(p)))

    def test_human_observation_before_m4_rejected(self):
        p=self.clone(); p["scenarios"][3]["evidence_required"].append("observed_human")
        self.assertTrue(any("human observation cannot begin before M4" in x for x in validate(p)))

    def test_accessibility_before_m4_rejected(self):
        p=self.clone(); p["scenarios"][0]["metric_ids"].append("accessibility_independent_task_completion_rate")
        self.assertTrue(any("resident accessibility trials require M4" in x for x in validate(p)))

    def test_source_capture_without_method_scope_gate_rejected(self):
        p=self.clone()
        s=next(x for x in p["scenarios"] if x["scenario_id"]=="RK-004")
        s["hard_gates"].remove("method_scope_match")
        self.assertTrue(any("source capture requires method-scope hard gate" in x for x in validate(p)))

    def test_commercial_track_cannot_be_enabled_in_v01(self):
        p=self.clone()
        s=p["scenarios"][0]; s["room_profiles"].append("food_service_separate_track")
        self.assertTrue(any("commercial food-service track is blocked" in x for x in validate(p)))

    def test_unknown_evidence_class_rejected(self):
        p=self.clone(); p["scenarios"][0]["evidence_required"]=["mystery"]
        self.assertTrue(any("invalid/unknown required evidence" in x for x in validate(p)))

    def test_physical_measurement_requires_metrology_owner(self):
        p=self.clone()
        s=next(x for x in p["scenarios"] if x["scenario_id"]=="RK-004")
        s["owner_refs"].remove("metrology")
        self.assertTrue(any("physical observation must bind metrology owner" in x for x in validate(p)))

    def test_unpinned_workcell_source_rejected(self):
        p=self.clone(); p["owner_contracts"]["kitchen_workcell"]["source_commit"]="main"
        self.assertTrue(any("source_commit must be a pinned 40-hex" in x for x in validate(p)))

    def test_standard_scope_exclusion_is_required(self):
        p=self.clone()
        a=next(x for x in p["standards_applicability"] if x["standard_id"]=="ASTM E3087")
        a["scope_gate"]="Use for any hood"
        self.assertTrue(any("ASTM scope exclusion" in x for x in validate(p)))

    def test_human_work_must_not_become_authorized(self):
        p=self.clone(); p["initial_claims"]["occupied_trial_authority"]=True
        self.assertTrue(any("occupied_trial_authority must be false" in x for x in validate(p)))

if __name__ == "__main__":
    unittest.main()
