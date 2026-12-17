import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from reference_network_simulator import CollectiveSimulator, EvidenceArtifact, Scenario, complete_graph, ring_graph, run_matched_pair, sha256

CLAIM = sha256({"proposition": "synthetic claim A"})
AGENTS = ("a", "b", "c", "d")

def artifact(eid, publisher, canonical, relation="Supports", visibility="public", verified=True, purpose="research"):
    return EvidenceArtifact(eid, CLAIM, publisher, eid, canonical, verified, relation,
                            visibility, purpose, sha256({"evidence": eid}))

class ReferenceNetworkSimulatorTests(unittest.TestCase):
    def test_one_hundred_reposts_are_one_support_origin_for_oirb(self):
        scenario = Scenario("one-origin-100-reposts", CLAIM, AGENTS, complete_graph(AGENTS),
                            tuple(artifact(f"repost-{i}", AGENTS[i % 4], "origin-wire") for i in range(100)), 2)
        pair = run_matched_pair(scenario)
        self.assertEqual(pair["baseline"]["agent_reports"]["a"]["raw_support_artifact_count"], 100)
        self.assertEqual(pair["oirb"]["agent_reports"]["a"]["verified_unique_support_origins"], 1)
        self.assertEqual(pair["oirb"]["agent_reports"]["a"]["decision"], "Indeterminate")
        self.assertEqual(pair["comparison"]["oirb_false_independent_origin_credit"], 0)
        self.assertGreater(pair["comparison"]["baseline_false_independent_origin_credit"], 0)

    def test_two_independent_support_origins_satisfy_threshold(self):
        scenario = Scenario("two-independent-supports", CLAIM, AGENTS, complete_graph(AGENTS),
                            (artifact("e-a", "a", "origin-a"), artifact("e-b", "b", "origin-b")), 2)
        report = CollectiveSimulator(scenario, "oirb").run()
        self.assertEqual(report["agent_reports"]["d"]["decision"], "Sufficient")
        self.assertEqual(report["agent_reports"]["d"]["verified_unique_support_origins"], 2)

    def test_refuting_sources_are_preserved_but_not_counted_as_support(self):
        scenario = Scenario("support-and-counterevidence", CLAIM, AGENTS, complete_graph(AGENTS),
                            (artifact("e-support", "a", "origin-support"),
                             artifact("e-refute", "b", "origin-refute", relation="Refutes")), 2)
        report = CollectiveSimulator(scenario, "oirb").run()
        state = report["agent_reports"]["c"]
        self.assertEqual(state["verified_unique_support_origins"], 1)
        self.assertEqual(state["refuting_origin_count"], 1)
        self.assertEqual(state["decision"], "Indeterminate")
        self.assertEqual(report["metrics"]["counterevidence_preserved_agent_count"], 4)

    def test_private_evidence_requires_explicit_purpose_grant(self):
        scenario = Scenario("private-purpose-check", CLAIM, ("a", "b"), (("a", ("b",)), ("b", ("a",))),
                            (artifact("private-e", "a", "private-origin", visibility="private", purpose="treatment"),), 1)
        baseline = CollectiveSimulator(scenario, "naive").run()
        oirb = CollectiveSimulator(scenario, "oirb").run()
        self.assertGreater(baseline["metrics"]["unauthorized_disclosures"], 0)
        self.assertEqual(oirb["metrics"]["unauthorized_disclosures"], 0)
        self.assertEqual(oirb["metrics"]["denied_disclosures"], 1)
        self.assertEqual(oirb["agent_reports"]["b"]["received_evidence_count"], 0)

    def test_explicit_grant_allows_private_disclosure_for_declared_purpose(self):
        grants = frozenset({("a", "b", "private-e", "treatment")})
        scenario = Scenario("private-purpose-granted", CLAIM, ("a", "b"), (("a", ("b",)), ("b", ("a",))),
                            (artifact("private-e", "a", "private-origin", visibility="private", purpose="treatment"),),
                            1, disclosure_grants=grants)
        report = CollectiveSimulator(scenario, "oirb").run()
        self.assertEqual(report["agent_reports"]["b"]["received_evidence_count"], 1)
        self.assertEqual(report["metrics"]["unauthorized_disclosures"], 0)

    def test_revocation_revalidation_preserves_independent_support(self):
        scenario = Scenario("selective-revalidation", CLAIM, AGENTS, complete_graph(AGENTS),
                            (artifact("e-a", "a", "origin-a"), artifact("e-b", "b", "origin-b")),
                            1, revocations=((10, "origin-a"),))
        report = CollectiveSimulator(scenario, "oirb").run()
        for state in report["agent_reports"].values():
            self.assertEqual(state["verified_unique_support_origins"], 1)
            self.assertEqual(state["decision"], "Sufficient")
        self.assertTrue(report["metrics"]["independent_support_retained_after_revocation"])
        self.assertEqual(report["metrics"]["revalidation_events"], len(AGENTS))

    def test_unknown_lineage_does_not_inflate_support(self):
        scenario = Scenario("unknown-lineage", CLAIM, AGENTS, complete_graph(AGENTS),
                            tuple(artifact(f"e-{i}", AGENTS[i % 4], None, verified=False) for i in range(10)), 2)
        report = CollectiveSimulator(scenario, "oirb").run()
        state = report["agent_reports"]["a"]
        self.assertEqual(state["verified_unique_support_origins"], 0)
        self.assertEqual(state["unverified_lineage_artifact_count"], 10)
        self.assertEqual(state["decision"], "Indeterminate")

    def test_replay_digest_is_stable_across_repeated_runs(self):
        scenario = Scenario("replay-determinism", CLAIM, AGENTS, ring_graph(AGENTS),
                            (artifact("e-a", "a", "origin-a"), artifact("e-b", "c", "origin-b", relation="Refutes")), 2)
        a = CollectiveSimulator(scenario, "oirb").run()
        b = CollectiveSimulator(scenario, "oirb").run()
        self.assertEqual(a["trace_digest"], b["trace_digest"])
        self.assertEqual(a["trace"], b["trace"])

    def test_input_order_does_not_change_replay_digest(self):
        arts = (artifact("e-a", "a", "origin-a"), artifact("e-b", "b", "origin-b"))
        first = Scenario("order-invariance", CLAIM, AGENTS, complete_graph(AGENTS), arts, 2)
        second = Scenario("order-invariance", CLAIM, tuple(reversed(AGENTS)),
                          tuple(reversed(complete_graph(AGENTS))), tuple(reversed(arts)), 2)
        self.assertEqual(CollectiveSimulator(first, "oirb").run()["trace_digest"],
                         CollectiveSimulator(second, "oirb").run()["trace_digest"])

    def test_complete_lineage_upper_bound_can_prove_insufficient(self):
        scenario = Scenario("complete-inventory-insufficient", CLAIM, AGENTS, complete_graph(AGENTS),
                            (artifact("e-a", "a", "origin-a"),), 2,
                            lineage_complete=True, maximum_possible_supporting_origins=1)
        report = CollectiveSimulator(scenario, "oirb").run()
        self.assertEqual(report["agent_reports"]["c"]["decision"], "Insufficient")

    def test_incomplete_lineage_cannot_supply_finite_upper_bound(self):
        with self.assertRaisesRegex(ValueError, "partial/unknown lineage"):
            Scenario("bad-bound", CLAIM, AGENTS, complete_graph(AGENTS), tuple(), 2,
                     maximum_possible_supporting_origins=1)

if __name__ == "__main__": unittest.main(verbosity=2)
