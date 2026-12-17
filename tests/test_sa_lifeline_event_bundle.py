import copy, json, sys, unittest
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from validate_sa_lifeline_event_bundle import BundleError, validate
FIXTURE = ROOT / "research/sa-lifeline-event-replay-001/fixture.json"
with FIXTURE.open(encoding="utf-8") as f:
    VALID = json.load(f)

class TestSALifelineEventBundle(unittest.TestCase):
    def test_valid_fixture(self):
        r=validate(VALID)
        self.assertEqual((r["source_count"],r["source_family_count"],r["event_count"],r["claim_count"]),(6,5,2,12))
        self.assertFalse(r["tap_level_measurements_included"])
    def test_republication_is_same_source_family(self):
        x=copy.deepcopy(VALID); x["sources"][1]["source_family_id"]="independent"
        with self.assertRaisesRegex(BundleError,"independent source family"): validate(x)
    def test_uncaptured_bytes_cannot_have_digest(self):
        x=copy.deepcopy(VALID); x["sources"][0]["sha256"]="a"*64
        with self.assertRaisesRegex(BundleError,"digest invented"): validate(x)
    def test_catalog_only_is_not_event_detail(self):
        x=copy.deepcopy(VALID); x["claims"][0]["type"]="event_time"
        with self.assertRaisesRegex(BundleError,"catalog-only"): validate(x)
    def test_expected_recovery_is_not_observed(self):
        x=copy.deepcopy(VALID); x["claims"][3]["expectation"]["observed"]=True
        with self.assertRaisesRegex(BundleError,"expectation cannot be observed"): validate(x)
    def test_board_requires_no_tap_limitation(self):
        x=copy.deepcopy(VALID); x["claims"][8]["limitations"]=["no measurement"]
        with self.assertRaisesRegex(BundleError,"no-tap limitation"): validate(x)
    def test_reported_board_cannot_be_delivered_service(self):
        x=copy.deepcopy(VALID); x["claims"][8]["admission"]="DELIVERED_SERVICE"
        with self.assertRaisesRegex(BundleError,"board state admission"): validate(x)
    def test_no_report_cannot_be_imputed(self):
        x=copy.deepcopy(VALID); x["claims"][11]["value"]["no_report_imputed_as_normal"]=True
        with self.assertRaisesRegex(BundleError,"no-report imputed"): validate(x)
    def test_reported_network_association_is_not_topology(self):
        x=copy.deepcopy(VALID); x["claims"][10]["value"]["verified_physical_topology"]=True
        with self.assertRaisesRegex(BundleError,"topology promotion"): validate(x)
    def test_events_cannot_be_merged(self):
        x=copy.deepcopy(VALID); x["events"][1]["start_claim_id"]="a_start"
        with self.assertRaises(BundleError): validate(x)
    def test_sequence_cannot_assert_causality(self):
        x=copy.deepcopy(VALID); x["event_sequence"]["causal_linkage"]="ESTABLISHED"
        with self.assertRaisesRegex(BundleError,"causality overclaimed"): validate(x)
    def test_timezone_offset_is_required(self):
        x=copy.deepcopy(VALID); x["claims"][1]["time"]["timestamp"]="2026-09-28T09:45:00Z"
        with self.assertRaisesRegex(BundleError,r"UTC\+02:00"): validate(x)
    def test_missing_scope_is_rejected(self):
        x=copy.deepcopy(VALID); x["claims"][1].pop("scope")
        with self.assertRaisesRegex(BundleError,"explicit scope required"): validate(x)
    def test_missing_evidence_class_is_rejected(self):
        x=copy.deepcopy(VALID); x["claims"][1].pop("evidence_class")
        with self.assertRaisesRegex(BundleError,"evidence class required"): validate(x)
    def test_deterministic_receipt(self):
        self.assertEqual(validate(VALID),validate(copy.deepcopy(VALID)))

if __name__ == "__main__":
    unittest.main()
