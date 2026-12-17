import json
import unittest
from pathlib import Path
from src.oracle import ContractError, calculate, compare

ROOT = Path(__file__).resolve().parents[1]
BASE = json.loads((ROOT / "fixtures" / "baseline.json").read_text())
CAND = json.loads((ROOT / "fixtures" / "candidate.json").read_text())

class OracleTests(unittest.TestCase):
    def clone(self, x): return json.loads(json.dumps(x))
    def test_expected_mean_and_integral(self):
        r = calculate(BASE)
        cook = next(x for x in r["occupant_results"] if x["occupant_id"] == "cook")
        self.assertAlmostEqual(cook["mean_occupied_zone_concentration"], 74.0)
        self.assertAlmostEqual(cook["concentration_time_integral"], 74.0 * 50 / 60)
    def test_synthetic_pair(self):
        r = compare(BASE, CAND)
        self.assertEqual(r["status"], "comparable_descriptive_pair")
        self.assertEqual(r["evidence_class"], "synthetic_fixture")
        self.assertEqual(len(r["zone_changes"]), 2)
        self.assertTrue(all(x["candidate_concentration_time"] < x["baseline_concentration_time"] for x in r["occupant_changes"]))
    def test_missing_zone_series_blocks(self):
        x=self.clone(BASE); x["measurements"].pop()
        with self.assertRaises(ContractError): calculate(x)
    def test_negative_value_blocks(self):
        x=self.clone(BASE); x["measurements"][0]["interval_means"][0]=-1
        with self.assertRaises(ContractError): calculate(x)
    def test_unknown_evidence_blocks(self):
        x=self.clone(BASE); x["evidence"]["class"]="unknown"
        with self.assertRaises(ContractError): calculate(x)
    def test_uncalibrated_physical_instrument_blocks(self):
        x=self.clone(BASE); x["evidence"]["class"]="observed_physical"
        x["instrument_registry"]=[{"instrument_id":"meter","model":"M","calibration_status":"not_verified","calibration_valid_at_trial":False,"calibration_reference":None}]
        for m in x["measurements"]: m["instrument_ref"]="meter"
        with self.assertRaises(ContractError): calculate(x)
    def test_control_context_mismatch_blocks_pair(self):
        x=self.clone(CAND); x["controlled_context_by_interval"][0]["window"]="open"
        with self.assertRaises(ContractError): compare(BASE,x)
    def test_occupancy_mismatch_blocks_pair(self):
        x=self.clone(CAND); x["occupants"][0]["zone_by_interval"][0]="living"
        with self.assertRaises(ContractError): compare(BASE,x)
    def test_same_intervention_blocks_pair(self):
        x=self.clone(BASE); x["pairing"]["case_role"]="candidate"
        with self.assertRaises(ContractError): compare(BASE,x)
    def test_nonfinite_context_blocks(self):
        x=self.clone(BASE); x["controlled_context_by_interval"][0]["temperature"]=float("nan")
        with self.assertRaises(ContractError): calculate(x)


    def test_same_run_order_blocks_pair(self):
        x=self.clone(CAND); x["pairing"]["run_order"]=BASE["pairing"]["run_order"]
        with self.assertRaises(ContractError): compare(BASE,x)
    def test_physical_instrument_requires_serial_number(self):
        x=self.clone(BASE); x["evidence"]["class"]="observed_physical"
        x["instrument_registry"]=[{"instrument_id":"meter","model":"M","calibration_status":"calibration_verified","calibration_valid_at_trial":True,"calibration_reference":"CAL-1"}]
        for m in x["measurements"]: m["instrument_ref"]="meter"
        with self.assertRaises(ContractError): calculate(x)

if __name__ == "__main__":
    unittest.main()
