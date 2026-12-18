import copy, json, pathlib, sys, unittest
ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import r13_validate as v

def load(path):
    return json.loads((ROOT / path).read_text())

class Contracts(unittest.TestCase):
    def test_synthetic_contract_passes_reference_only(self):
        c=load("fixtures/synthetic_mode_a_contract.json")
        self.assertEqual(v.validate_contract(c, True)["total_persons"], 7)
    def test_synthetic_rejected_for_production(self):
        with self.assertRaisesRegex(v.Invalid, "synthetic"):
            v.validate_contract(load("fixtures/synthetic_mode_a_contract.json"))
    def test_mode_a_37_rejected(self):
        c=load("fixtures/synthetic_mode_a_contract.json"); c["passengers"]=37
        with self.assertRaisesRegex(v.Invalid, "1..36"): v.validate_contract(c, True)
    def test_fractional_passengers_rejected(self):
        c=load("fixtures/synthetic_mode_a_contract.json"); c["passengers"]=4.5
        with self.assertRaisesRegex(v.Invalid, "integer"): v.validate_contract(c, True)
    def test_fractional_revision_rejected(self):
        c=load("fixtures/synthetic_mode_a_contract.json"); c["revision"]=1.5
        with self.assertRaisesRegex(v.Invalid, "integer"): v.validate_contract(c, True)
    def test_mode_b_12_rejected(self):
        c=load("fixtures/synthetic_mode_a_contract.json")
        c["branch"]="mode_b_passenger_ship"; c["passengers"]=12
        with self.assertRaisesRegex(v.Invalid, "exceed 12"): v.validate_contract(c, True)
    def test_draft_rejected(self):
        c=load("fixtures/synthetic_mode_a_contract.json"); c["status"]="draft"
        with self.assertRaisesRegex(v.Invalid, "frozen"): v.validate_contract(c, True)
    def test_duplicate_mission_rejected(self):
        c=load("fixtures/synthetic_mode_a_contract.json"); c["missions"].append(copy.deepcopy(c["missions"][0]))
        with self.assertRaisesRegex(v.Invalid, "duplicate"): v.validate_contract(c, True)
    def test_missing_regulatory_basis_rejected(self):
        c=load("fixtures/synthetic_mode_a_contract.json"); c["regulatory_basis_ref"]=None
        with self.assertRaisesRegex(v.Invalid, "regulatory_basis_ref"): v.validate_contract(c, True)

class Ledgers(unittest.TestCase):
    def test_mass_and_cg(self):
        r=v.close_mass_ledger(load("fixtures/synthetic_ledgers.json")["mass_ledger"])
        self.assertEqual(r["mass_kg"],130000)
        self.assertAlmostEqual(r["cg_m"][0],-0.6153846153846154)
        self.assertAlmostEqual(r["cg_m"][2],2.0)
        self.assertEqual(r["conservative_mass_uncertainty_kg"],1700)
    def test_missing_mass_position_rejected(self):
        m=load("fixtures/synthetic_ledgers.json")["mass_ledger"]
        del m["items"][0]["z_m"]
        with self.assertRaises(v.Invalid): v.close_mass_ledger(m)
    def test_energy_closes(self):
        e=load("fixtures/synthetic_ledgers.json")["energy_ledger"]
        self.assertAlmostEqual(v.validate_energy(e)["residual_kwh"],0)
    def test_avoided_energy_cannot_be_source(self):
        e=load("fixtures/synthetic_ledgers.json")["energy_ledger"]
        e["external_sources_kwh"]["avoided_propulsion_kwh"]=35
        with self.assertRaisesRegex(v.Invalid,"separate accounting categories"): v.validate_energy(e)
    def test_battery_discharge_cannot_be_double_counted(self):
        e=load("fixtures/synthetic_ledgers.json")["energy_ledger"]
        e["external_sources_kwh"]["battery_discharge_kwh"]=50
        with self.assertRaisesRegex(v.Invalid,"separate accounting categories"): v.validate_energy(e)
    def test_energy_imbalance_rejected(self):
        e=load("fixtures/synthetic_ledgers.json")["energy_ledger"]; e["loads_kwh"]["hotel_bus"]=300
        with self.assertRaisesRegex(v.Invalid,"imbalance"): v.validate_energy(e)

class Comparisons(unittest.TestCase):
    def pair(self):
        base={"service_contract_digest":"a"*64,"eligibility":"PASS","objectives":{
            "energy":{"lower":90,"upper":110,"unit":"kWh","direction":"MINIMIZE"}}}
        other=copy.deepcopy(base); other["objectives"]["energy"]={"lower":100,"upper":120,"unit":"kWh","direction":"MINIMIZE"}
        return base,other
    def test_overlapping_intervals_incomparable(self):
        a,b=self.pair(); self.assertEqual(v.compare(a,b)["result"],"INCOMPARABLE")
    def test_malformed_digest_rejected(self):
        a,b=self.pair(); a["service_contract_digest"]="not-a-digest"
        with self.assertRaisesRegex(v.Invalid,"valid SHA-256"): v.compare(a,b)
    def test_contract_mismatch_rejected(self):
        a,b=self.pair(); b["service_contract_digest"]="b"*64
        with self.assertRaisesRegex(v.Invalid,"digests differ|identical valid"): v.compare(a,b)
    def test_unit_mismatch_rejected(self):
        a,b=self.pair(); b["objectives"]["energy"]["unit"]="MJ"
        with self.assertRaisesRegex(v.Invalid,"unit/direction"): v.compare(a,b)
    def test_robust_dominance_detected(self):
        a,b=self.pair(); a["objectives"]["energy"]={"lower":50,"upper":60,"unit":"kWh","direction":"MINIMIZE"}
        b["objectives"]["energy"]={"lower":90,"upper":100,"unit":"kWh","direction":"MINIMIZE"}
        self.assertEqual(v.compare(a,b)["result"],"A_ROBUSTLY_DOMINATES_B")
        self.assertFalse(v.compare(a,b)["selection_authorized"])

if __name__=="__main__": unittest.main()
