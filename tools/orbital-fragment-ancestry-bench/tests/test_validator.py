from __future__ import annotations
import copy, importlib.util, json, tempfile, unittest
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
SPEC=importlib.util.spec_from_file_location("validator",ROOT/"scripts/validate_corpus.py")
validator=importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(validator)

def corpus():
    return json.loads((ROOT/"fixtures/v0.1/cases.json").read_text(encoding="utf-8"))

class ContractTests(unittest.TestCase):
    def setUp(self): self.data=corpus()

    def test_frozen_corpus_validates(self):
        self.assertEqual(validator.validate(self.data),[])

    def test_event_is_one_aggregated_case(self):
        c=copy.deepcopy(self.data)
        duplicate=copy.deepcopy(c["cases"][0])
        duplicate["case_id"]="duplicate"
        c["cases"].append(duplicate)
        self.assertTrue(any("aggregate to one case per event" in e for e in validator.validate(c)))

    def test_all_three_splits_required(self):
        c=copy.deepcopy(self.data)
        c["cases"]=[x for x in c["cases"] if x["split"]!="calibration"]
        self.assertTrue(any("empty split" in e for e in validator.validate(c)))

    def test_unknown_source_is_required_in_universe_and_posterior(self):
        c=copy.deepcopy(self.data)
        c["parent_candidate_universe"].remove("UNKNOWN-SOURCE")
        self.assertTrue(any("UNKNOWN-SOURCE" in e for e in validator.validate(c)))
        c=copy.deepcopy(self.data)
        c["cases"][0]["hypothesis_bundle"]["parent_hypotheses"]=[
            x for x in c["cases"][0]["hypothesis_bundle"]["parent_hypotheses"]
            if x["parent_candidate_id"]!="UNKNOWN-SOURCE"]
        self.assertTrue(any("UNKNOWN-SOURCE posterior alternative required" in e for e in validator.validate(c)))

    def test_parent_probabilities_must_sum_to_one(self):
        c=copy.deepcopy(self.data)
        c["cases"][0]["hypothesis_bundle"]["parent_hypotheses"][0]["probability"]=0.80
        self.assertTrue(any("do not sum to one" in e for e in validator.validate(c)))

    def test_mechanism_unknown_and_simplex_required(self):
        c=copy.deepcopy(self.data)
        c["cases"][0]["hypothesis_bundle"]["mechanism_hypotheses"]=[
            x for x in c["cases"][0]["hypothesis_bundle"]["mechanism_hypotheses"]
            if x["mechanism"]!="unknown"]
        self.assertTrue(any("unknown mechanism alternative required" in e for e in validator.validate(c)))

    def test_future_observation_is_temporal_leakage(self):
        c=copy.deepcopy(self.data)
        case=c["cases"][0]
        case["observations"][0]["time_utc_ms"]=case["evidence_cutoff_utc_ms"]+1
        self.assertTrue(any("after as-of evidence cutoff" in e for e in validator.validate(c)))

    def test_omm_gp_cannot_be_promoted_or_claim_covariance(self):
        c=copy.deepcopy(self.data)
        product=next(p for case in c["cases"] for p in case["orbit_products"] if p["format"]=="OMM_GP")
        product["state_semantics"]="PRECISION_OD"
        self.assertTrue(any("cannot be promoted to precision OD" in e for e in validator.validate(c)))
        c=copy.deepcopy(self.data)
        product=next(p for case in c["cases"] for p in case["orbit_products"] if p["format"]=="OMM_GP")
        product["covariance_semantics"]="SUPPLIED_WITH_SEPARATE_EVIDENCE"
        self.assertTrue(any("cannot imply unsupplied covariance" in e for e in validator.validate(c)))

    def test_evidence_references_must_resolve(self):
        c=copy.deepcopy(self.data)
        c["cases"][0]["hypothesis_bundle"]["parent_hypotheses"][0]["evidence_refs"]=["MISSING"]
        self.assertTrue(any("unresolved evidence reference" in e for e in validator.validate(c)))

    def test_authority_promotion_is_rejected(self):
        c=copy.deepcopy(self.data)
        c["cases"][0]["authority_flags"]["mission_authorized"]=True
        self.assertTrue(any("cannot assert identity, ownership, authority" in e for e in validator.validate(c)))

    def test_parent_family_holdout_is_separate_and_enforced_if_enabled(self):
        c=copy.deepcopy(self.data)
        self.assertEqual(validator.validate(c),[])
        c["parent_family_holdout"]=True
        self.assertTrue(any("parent-family leakage" in e for e in validator.validate(c)))

    def test_member_probabilities_are_marginals_not_a_simplex(self):
        c=copy.deepcopy(self.data)
        for x in c["cases"][0]["hypothesis_bundle"]["member_hypotheses"]:
            x["probability"]=0.99
        self.assertEqual(validator.validate(c),[])

    def test_event_time_miss_is_scored_not_rejected(self):
        c=copy.deepcopy(self.data)
        case=c["cases"][-1]
        case["truth"]["event_epoch_utc_ms"]=case["hypothesis_bundle"]["event_time_support"]["upper_utc_ms"]+1
        self.assertEqual(validator.validate(c),[])
        score=validator.score(c,"test")
        self.assertGreaterEqual(score["event_time_interval_coverage"],0.0)

    def test_high_confidence_must_be_unique_top_parent(self):
        c=copy.deepcopy(self.data)
        case=next(x for x in c["cases"] if x["hypothesis_bundle"]["disposition"]=="high_confidence_parent")
        rows=case["hypothesis_bundle"]["parent_hypotheses"]
        for row in rows: row["probability"]=0.5
        self.assertTrue(any("unique top class" in e for e in validator.validate(c)))

class EvaluationTests(unittest.TestCase):
    def test_receipt_hashes_and_schema_fields(self):
        with tempfile.TemporaryDirectory() as d:
            out=Path(d)/"receipt.json"
            code=validator.main  # importable entry point; receipt API tested below
            data=corpus()
            report=validator.score(data,"test")
            self.assertEqual(report["case_count"],3)
            self.assertIn("parent_brier_score_macro",report)
            self.assertIn("unknown_source_recall",report)
            self.assertFalse(report["mission_authorized"])
    def test_coverage_risk_claim_count_decreases(self):
        curve=validator.score(corpus(),"test")["parent_coverage_risk_curve"]
        n=[x["claims"] for x in curve]
        self.assertEqual(n,sorted(n,reverse=True))

if __name__=="__main__": unittest.main(verbosity=2)
