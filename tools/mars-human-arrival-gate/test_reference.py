import unittest
from reference import evaluate_gate

H = "a" * 64
SCOPE = "candidate-hebes-district-01"

def contract(reqs=None):
    return {"gate_id":"MARS_HUMAN_ARRIVAL_V0_1","requirements":reqs if reqs is not None else [{
        "requirement_id":"structure",
        "accepted_evidence_classes":["integrated_uncrewed_test"],
        "claim_ceiling":"district_structure_test_only",
        "minimum_observed_duration_mars_sols":0,
    }]}

def row(**changes):
    value = {
        "evidence_id":"ev-structure-01","requirement_id":"structure",
        "status":"verified_pass","evidence_class":"integrated_uncrewed_test",
        "source_sha256":H,"result_sha256":"b"*64,"configuration_sha256":"c"*64,
        "scope_id":SCOPE,"claim_ceiling":"district_structure_test_only",
        "producer_org_id":"producer","verifier_org_id":"independent-reviewer",
        "independence_attestation_ref":"attestation-001",
        "reviewed_at_mars_sol":200,"valid_from_mars_sol":100,
        "valid_until_mars_sol":300,"observed_duration_mars_sols":0,
    }
    value.update(changes)
    return value

class GateTests(unittest.TestCase):
    def check(self, records, expected="DEFER", c=None, **kwargs):
        result=evaluate_gate(c or contract(), records, scope_id=kwargs.get("scope",SCOPE),
                             as_of_mars_sol=kwargs.get("sol",200))
        self.assertEqual(result["status"], expected)
        return result
    def test_complete_evidence_passes(self): self.check([row()], "PASS")
    def test_empty_evidence_defers(self): self.check([])
    def test_valid_negative_evidence_fails(self): self.check([row(status="verified_fail")], "FAIL")
    def test_stale_negative_evidence_defers(self): self.check([row(status="verified_fail",valid_until_mars_sol=199)])
    def test_wrong_scope_defers(self): self.check([row(scope_id="other")])
    def test_wrong_class_defers(self): self.check([row(evidence_class="simulation_only")])
    def test_claim_ceiling_mismatch_defers(self): self.check([row(claim_ceiling="human_rated")])
    def test_same_producer_and_verifier_defers(self): self.check([row(verifier_org_id="producer")])
    def test_bad_digest_defers(self): self.check([row(result_sha256="bad")])
    def test_duplicate_rows_defers(self): self.check([row(),row(evidence_id="ev-2")])
    def test_empty_contract_never_passes(self):
        r=self.check([],c=contract([]))
        self.assertIn("empty_or_missing_requirement_set",r["contract_errors"])
    def test_endurance_gate_requires_duration(self):
        req=[{"requirement_id":"endurance","accepted_evidence_classes":["uncrewed_endurance"],
              "claim_ceiling":"one_mars_year_uncrewed_only","minimum_observed_duration_mars_sols":669}]
        self.check([row(requirement_id="endurance",evidence_class="uncrewed_endurance",
                        claim_ceiling="one_mars_year_uncrewed_only",observed_duration_mars_sols=668)],
                   c=contract(req))
    def test_future_review_defers(self): self.check([row(reviewed_at_mars_sol=201)])
    def test_duplicate_requirement_ids_defer(self):
        r=self.check([row()],c=contract(contract()["requirements"]*2))
        self.assertTrue(any("duplicate_requirement_id" in e for e in r["contract_errors"]))
    def test_deterministic_input_order(self):
        reqs=contract()["requirements"]+[{"requirement_id":"power","accepted_evidence_classes":["integrated_uncrewed_test"],"claim_ceiling":"district_power_only"}]
        a=row()
        b=row(evidence_id="ev-power",requirement_id="power",claim_ceiling="district_power_only")
        r1=evaluate_gate(contract(reqs),[a,b],scope_id=SCOPE,as_of_mars_sol=200)
        r2=evaluate_gate(contract(list(reversed(reqs))),[b,a],scope_id=SCOPE,as_of_mars_sol=200)
        self.assertEqual(r1,r2)
    def test_bool_is_not_a_mars_sol(self): self.check([row()],sol=True)
    def test_malformed_record_does_not_crash(self): self.check([None])
    def test_unknown_requirement_does_not_satisfy_gate(self): self.check([row(requirement_id="unknown")])
    def test_missing_independence_attestation_defers(self): self.check([row(independence_attestation_ref="")])

if __name__ == "__main__": unittest.main(verbosity=2)
