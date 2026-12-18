import json, unittest
from pathlib import Path
from research.nereid.r14.tools.aether_validate import validate

FIXTURE=Path(__file__).parents[1]/"fixtures"/"synthetic_pair.json"
class AetherTests(unittest.TestCase):
    def setUp(self): self.case=json.loads(FIXTURE.read_text())
    def test_fixture_contract(self): self.assertEqual(validate(self.case),[])
    def test_reject_bus_above_module(self):
        self.case["ledger"]["pv_bus_kwh"]=101
        self.assertTrue(any("exceeds" in x for x in validate(self.case)))
    def test_reject_negative_hotel(self):
        self.case["ledger"]["hotel_kwh"]=-1
        self.assertTrue(any("hotel_kwh" in x for x in validate(self.case)))
    def test_reject_same_candidate_baseline(self):
        self.case["baseline_id"]=self.case["candidate_id"]
        self.assertTrue(any("identities" in x for x in validate(self.case)))
    def test_requires_net_wind_ledger(self):
        del self.case["ledger"]["wind_net_shaft_kwh_avoided"]
        self.assertTrue(any("gross thrust" in x for x in validate(self.case)))
    def test_requires_evidence_uncertainty(self):
        self.case["evidence"][0]["uncertainty"]=-1
        self.assertTrue(any("uncertainty" in x for x in validate(self.case)))
if __name__=="__main__": unittest.main()
