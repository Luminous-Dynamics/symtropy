import copy
import json
import unittest
from pathlib import Path
from validate_culina_lifecycle_fu import validate

PROTOCOL_PATH = Path(__file__).resolve().parents[1] / "benchmarks" / "culina-reference-kitchen" / "v0.1" / "lifecycle-service-fu.json"
PROTOCOL = json.loads(PROTOCOL_PATH.read_text())

class LifecycleFuTests(unittest.TestCase):
    def clone(self):
        return copy.deepcopy(PROTOCOL)

    def test_reference_protocol_passes(self):
        self.assertEqual(validate(self.clone()), [])

    def test_planned_meal_cannot_be_denominator(self):
        p=self.clone()
        next(x for x in p["functional_units"] if x["id"]=="meal_service")["denominator"]="planned_meals"
        self.assertTrue(any("denominator must be accepted" in e for e in validate(p)))

    def test_missing_functional_unit_rejected(self):
        p=self.clone(); p["functional_units"].pop()
        self.assertTrue(any("three unique declared unit IDs" in e for e in validate(p)))

    def test_unlike_meals_cannot_be_pooled_silently(self):
        p=self.clone(); p["equivalence_requirements"]["pooling_rule"]=""
        self.assertTrue(any("matched fields and meal-family pooling rule" in e for e in validate(p)))

    def test_global_weighted_score_rejected(self):
        p=self.clone(); p["equivalence_requirements"]["no_global_weighted_score"]=False
        self.assertTrue(any("global weighted score" in e for e in validate(p)))

    def test_missing_lifecycle_stage_rejected(self):
        p=self.clone(); p["lifecycle_boundary"]["required_stages"].remove("repair_and_spare_parts")
        self.assertTrue(any("12 unique declared stages" in e for e in validate(p)))

    def test_unknown_not_zero_fill_required(self):
        p=self.clone(); p["lifecycle_boundary"]["missing_data_policy"]="Missing data is zero."
        self.assertTrue(any("preserve unknown" in e for e in validate(p)))

    def test_undisclosed_economic_allocation_rejected(self):
        p=self.clone(); p["allocation_policy"]["prohibited_undisclosed_primary_basis"]=[]
        self.assertTrue(any("economic allocation" in e for e in validate(p)))

    def test_lifetime_sensitivity_required(self):
        p=self.clone(); p["allocation_scenarios"]["lifetime_cases"]=["one_case"]
        self.assertTrue(any("lifetime_cases" in e for e in validate(p)))

    def test_missing_uncertainty_basis_rejected(self):
        p=self.clone(); p["uncertainty_requirements"]["monte_carlo_rule"]="Run Monte Carlo."
        self.assertTrue(any("source and correlation" in e for e in validate(p)))

    def test_carbon_only_cannot_claim_all_sustainability(self):
        p=self.clone(); p["standards"]["carbon_footprint"]="A full environmental sustainability method."
        self.assertTrue(any("climate only" in e for e in validate(p)))

    def test_duplicate_synthetic_case_rejected(self):
        p=self.clone(); p["synthetic_test_cases"][1]["id"]=p["synthetic_test_cases"][0]["id"]
        self.assertTrue(any("12 unique synthetic" in e for e in validate(p)))

    def test_food_loss_separates_weighed_and_self_reported_values(self):
        p=self.clone(); p["food_loss_measurement"]["measurement_classes"]=["self_reported","modelled","unknown"]
        self.assertTrue(any("distinguish weighed" in e for e in validate(p)))

    def test_quick_entry_bucket_cannot_be_promoted_to_measured_mass(self):
        p=self.clone(); p["food_loss_measurement"]["rules"]=[]
        self.assertTrue(any("quick-entry diary quantities" in e for e in validate(p)))

    def test_unpinned_workcell_source_rejected(self):
        p=self.clone(); p["source_bindings"]["kitchen_workcell_manifest"]["commit"]="main"
        self.assertTrue(any("commit must be pinned" in e for e in validate(p)))

if __name__ == "__main__":
    unittest.main()
