import itertools
import random
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "research" / "transport-resource-aware-search-v0.1"))

from resource_aware_search import (
    CapacityEvidence, DemandCandidates, EvidenceStatus, NoFeasiblePlan,
    PhysicalResourceKey, ResourceUse, RouteCandidate, SearchBudgetExceeded,
    SearchError, SearchPolicy, brute_force_oracle, solve_resource_aware,
)

POLICY = SearchPolicy("fixture-policy-v1", "utc-unix-v1", 100, 200, 2, 100_000)


def evidence(evidence_id, resource, capacity, unit="tonnes", valid_from=100, valid_until=1000,
             observed_at=90, status=EvidenceStatus.CURRENT, time_profile="utc-unix-v1"):
    return CapacityEvidence(evidence_id, resource, capacity, unit, valid_from,
                            valid_until, observed_at, 1, time_profile, status)


def use(edge, resource, evidence_id, quantity, start, end, unit="tonnes"):
    return ResourceUse(edge, resource, evidence_id, quantity, unit, start, end, "utc-unix-v1")


def candidate(cid, edges, cost, uses):
    return RouteCandidate(cid, tuple(edges), cost, tuple(uses))


def two_demand_alias_fixture():
    corridor = PhysicalResourceKey("rail_section", "section-7")
    e_alt1 = PhysicalResourceKey("rail_section", "alt-d1")
    e_alt2 = PhysicalResourceKey("rail_section", "alt-d2")
    ev = [
        evidence("ev-section-7", corridor, 5),
        evidence("ev-alt-d1", e_alt1, 10),
        evidence("ev-alt-d2", e_alt2, 10),
    ]
    d1 = DemandCandidates("d1", 4, "tonnes", (
        candidate("a-direct", ["d1-direct"], 1,
                  [use("d1-direct", corridor, "ev-section-7", 4, 100, 200)]),
        candidate("b-detour", ["d1-alt-a", "d1-alt-b"], 5,
                  [use("d1-alt-a", e_alt1, "ev-alt-d1", 4, 100, 150),
                   use("d1-alt-b", e_alt1, "ev-alt-d1", 4, 150, 200)]),
    ))
    d2 = DemandCandidates("d2", 4, "tonnes", (
        candidate("a-direct", ["d2-direct"], 1,
                  [use("d2-direct", corridor, "ev-section-7", 4, 100, 200)]),
        candidate("b-detour", ["d2-alt-a", "d2-alt-b"], 5,
                  [use("d2-alt-a", e_alt2, "ev-alt-d2", 4, 100, 150),
                   use("d2-alt-b", e_alt2, "ev-alt-d2", 4, 150, 200)]),
    ))
    return (d1, d2), ev


class ResourceAwareSearchTests(unittest.TestCase):
    def test_resource_aware_search_recovers_after_post_selection_rejection(self):
        demands, ev = two_demand_alias_fixture()
        result = solve_resource_aware(demands, ev, POLICY)
        self.assertEqual(result.total_cost, 24)
        self.assertEqual(result.signature, (
            ("d1", "a-direct", ("d1-direct",)),
            ("d2", "b-detour", ("d2-alt-a", "d2-alt-b")),
        ))
        self.assertEqual(result.optimality_scope, "exact_over_supplied_candidate_pools")
        self.assertEqual(result.capacity_prunes, 1)
        self.assertTrue(all(p.peak_quantity <= p.capacity for p in result.resource_peaks))

    def test_static_cheapest_batch_exceeds_aliased_physical_resource(self):
        demands, ev = two_demand_alias_fixture()
        static_cheapest = (demands[0].candidates[0], demands[1].candidates[0])
        corridor_evidence = next(x for x in ev if x.evidence_id == "ev-section-7")
        peak = sum(x.resource_uses[0].quantity for x in static_cheapest)
        self.assertEqual(peak, 8)
        self.assertGreater(peak, corridor_evidence.capacity)

    def test_independent_cartesian_oracle_matches_search(self):
        demands, ev = two_demand_alias_fixture()
        report = solve_resource_aware(demands, ev, POLICY)
        self.assertEqual((report.total_cost, report.signature), brute_force_oracle(demands, ev, POLICY))

    def test_half_open_adjacent_windows_can_reuse_capacity(self):
        resource = PhysicalResourceKey("crane", "crane-1")
        ev = [evidence("crane-evidence", resource, 4)]
        d1 = DemandCandidates("d1", 4, "tonnes", (
            candidate("c1", ["e1"], 1, [use("e1", resource, "crane-evidence", 4, 100, 200)]),
        ))
        d2 = DemandCandidates("d2", 4, "tonnes", (
            candidate("c2", ["e2"], 1, [use("e2", resource, "crane-evidence", 4, 200, 300)]),
        ))
        result = solve_resource_aware((d1, d2), ev, POLICY)
        self.assertEqual(result.total_cost, 8)
        self.assertEqual(result.resource_peaks[0].peak_quantity, 4)

    def test_overlapping_window_prunes_cheapest_candidate(self):
        resource = PhysicalResourceKey("berth", "berth-9")
        ev = [evidence("berth-evidence", resource, 5, "teu")]
        d1 = DemandCandidates("d1", 4, "teu", (
            candidate("c1", ["e1"], 1, [use("e1", resource, "berth-evidence", 4, 100, 220, "teu")]),
        ))
        d2 = DemandCandidates("d2", 4, "teu", (
            candidate("c2", ["e2"], 1, [use("e2", resource, "berth-evidence", 4, 200, 300, "teu")]),
            candidate("c2-later", ["e3"], 3, [use("e3", resource, "berth-evidence", 4, 220, 300, "teu")]),
        ))
        result = solve_resource_aware((d1, d2), ev, POLICY)
        self.assertEqual(result.total_cost, 16)
        self.assertEqual(result.signature[1][1], "c2-later")

    def test_units_are_not_interchangeable(self):
        resource = PhysicalResourceKey("rail", "r1")
        ev = [evidence("ev", resource, 10, "tonnes")]
        d = DemandCandidates("d", 4, "passengers", (
            candidate("c", ["e"], 1, [use("e", resource, "ev", 4, 100, 200, "passengers")]),
        ))
        with self.assertRaisesRegex(SearchError, "resource or unit binding mismatch"):
            solve_resource_aware((d,), ev, POLICY)

    def test_stale_evidence_fails_closed(self):
        resource = PhysicalResourceKey("port", "gate-1")
        ev = [evidence("ev", resource, 10, "teu", observed_at=0)]
        d = DemandCandidates("d", 1, "teu", (
            candidate("c", ["e"], 1, [use("e", resource, "ev", 1, 200, 250, "teu")]),
        ))
        strict = SearchPolicy("strict-freshness", "utc-unix-v1", 100, 50, 2, 100_000)
        with self.assertRaisesRegex(SearchError, "stale at evaluation"):
            solve_resource_aware((d,), ev, strict)

    def test_evidence_fresh_at_evaluation_can_be_stale_at_operation_start(self):
        resource = PhysicalResourceKey("port", "gate-1")
        ev = [evidence("ev", resource, 10, "teu", observed_at=90)]
        d = DemandCandidates("d", 1, "teu", (
            candidate("c", ["e"], 1, [use("e", resource, "ev", 1, 500, 600, "teu")]),
        ))
        with self.assertRaisesRegex(SearchError, "stale by operation start"):
            solve_resource_aware((d,), ev, POLICY)

    def test_expired_evidence_does_not_cover_operation(self):
        resource = PhysicalResourceKey("port", "gate-1")
        ev = [evidence("ev", resource, 10, "teu", valid_until=150)]
        d = DemandCandidates("d", 1, "teu", (
            candidate("c", ["e"], 1, [use("e", resource, "ev", 1, 140, 160, "teu")]),
        ))
        with self.assertRaisesRegex(SearchError, "does not cover"):
            solve_resource_aware((d,), ev, POLICY)

    def test_superseded_evidence_fails_closed(self):
        resource = PhysicalResourceKey("port", "gate-1")
        ev = [evidence("ev", resource, 10, "teu", status=EvidenceStatus.SUPERSEDED)]
        d = DemandCandidates("d", 1, "teu", (
            candidate("c", ["e"], 1, [use("e", resource, "ev", 1, 140, 160, "teu")]),
        ))
        with self.assertRaisesRegex(SearchError, "not current"):
            solve_resource_aware((d,), ev, POLICY)

    def test_one_frozen_evidence_revision_per_physical_resource(self):
        resource = PhysicalResourceKey("port", "gate-1")
        ev = [evidence("ev1", resource, 10, "teu"),
              evidence("ev2", resource, 11, "teu", valid_from=100)]
        d1 = DemandCandidates("d1", 1, "teu", (
            candidate("c1", ["e1"], 1, [use("e1", resource, "ev1", 1, 140, 160, "teu")]),
        ))
        d2 = DemandCandidates("d2", 1, "teu", (
            candidate("c2", ["e2"], 1, [use("e2", resource, "ev2", 1, 170, 190, "teu")]),
        ))
        with self.assertRaisesRegex(SearchError, "multiple capacity evidence"):
            solve_resource_aware((d1, d2), ev, POLICY)

    def test_missing_candidate_leg_binding_rejected(self):
        resource = PhysicalResourceKey("rail", "r1")
        ev = [evidence("ev", resource, 10)]
        d = DemandCandidates("d", 1, "tonnes", (
            candidate("c", ["edge-a", "edge-b"], 1,
                      [use("edge-a", resource, "ev", 1, 100, 120)]),
        ))
        with self.assertRaisesRegex(SearchError, "one-to-one"):
            solve_resource_aware((d,), ev, POLICY)

    def test_candidate_costs_must_be_nonnegative_integers(self):
        resource = PhysicalResourceKey("rail", "r1")
        ev = [evidence("ev", resource, 10)]
        d = DemandCandidates("d", 1, "tonnes", (
            candidate("c", ["e"], -1, [use("e", resource, "ev", 1, 100, 120)]),
        ))
        with self.assertRaisesRegex(SearchError, "negative/non-integer cost"):
            solve_resource_aware((d,), ev, POLICY)

    def test_search_budget_exhaustion_returns_no_partial_plan(self):
        demands, ev = two_demand_alias_fixture()
        policy = SearchPolicy("small", "utc-unix-v1", 100, 200, 2, 2)
        with self.assertRaises(SearchBudgetExceeded):
            solve_resource_aware(demands, ev, policy)

    def test_deterministic_under_input_permutations(self):
        demands, ev = two_demand_alias_fixture()
        first = solve_resource_aware(demands, ev, POLICY)
        reversed_demands = tuple(
            DemandCandidates(d.demand_id, d.quantity, d.unit,
                             tuple(reversed(d.candidates)), d.exhaustive_domain_id)
            for d in reversed(demands)
        )
        second = solve_resource_aware(reversed_demands, tuple(reversed(ev)), POLICY)
        self.assertEqual(first.signature, second.signature)
        self.assertEqual(first.total_cost, second.total_cost)
        self.assertEqual(first.resource_peaks, second.resource_peaks)

    def test_optimality_scope_does_not_overstate_candidate_completeness(self):
        demands, ev = two_demand_alias_fixture()
        result = solve_resource_aware(demands, ev, POLICY)
        self.assertEqual(result.optimality_scope, "exact_over_supplied_candidate_pools")
        complete = tuple(DemandCandidates(d.demand_id, d.quantity, d.unit,
                                          d.candidates, f"domain:{d.demand_id}")
                         for d in demands)
        result2 = solve_resource_aware(complete, ev, POLICY)
        self.assertEqual(result2.optimality_scope, "exact_over_caller_asserted_domains")

    def test_80_seeded_random_cases_match_independent_oracle(self):
        rng = random.Random(20261220)
        for case in range(80):
            common = PhysicalResourceKey("rail", f"common-{case}")
            alt = PhysicalResourceKey("road", f"alt-{case}")
            evidence_items = [evidence(f"ev-common-{case}", common, rng.randint(3, 12)),
                              evidence(f"ev-alt-{case}", alt, rng.randint(3, 12))]
            demands = []
            for i in range(rng.randint(2, 4)):
                qty = rng.randint(1, 4)
                direct = candidate("direct", [f"d{i}-direct"], rng.randint(1, 5),
                                   [use(f"d{i}-direct", common, f"ev-common-{case}", qty, 100, 200)])
                detour = candidate("detour", [f"d{i}-detour"], rng.randint(5, 12),
                                   [use(f"d{i}-detour", alt, f"ev-alt-{case}", qty,
                                        100 + i*30, 130 + i*30)])
                demands.append(DemandCandidates(f"d{i}", qty, "tonnes", (direct, detour)))
            try:
                expected = brute_force_oracle(demands, evidence_items, POLICY)
            except NoFeasiblePlan:
                with self.assertRaises(NoFeasiblePlan):
                    solve_resource_aware(demands, evidence_items, POLICY)
            else:
                actual = solve_resource_aware(demands, evidence_items, POLICY)
                self.assertEqual((actual.total_cost, actual.signature), expected)

    def test_all_combinations_infeasible_returns_no_plan(self):
        resource = PhysicalResourceKey("rail", "only-route")
        ev = [evidence("ev", resource, 3)]
        demands = tuple(
            DemandCandidates(f"d{i}", 2, "tonnes", (
                candidate(f"c{i}", [f"e{i}"], 1,
                          [use(f"e{i}", resource, "ev", 2, 100, 200)]),
            )) for i in range(2)
        )
        with self.assertRaises(NoFeasiblePlan):
            solve_resource_aware(demands, ev, POLICY)

    def test_candidate_route_cannot_repeat_graph_edge(self):
        resource = PhysicalResourceKey("rail", "r1")
        ev = [evidence("ev", resource, 10)]
        d = DemandCandidates("d", 1, "tonnes", (
            candidate("c", ["e", "e"], 1,
                      [use("e", resource, "ev", 1, 100, 120)]),
        ))
        with self.assertRaisesRegex(SearchError, "repeats a graph-edge"):
            solve_resource_aware((d,), ev, POLICY)

    def test_boolean_resource_quantity_is_rejected(self):
        resource = PhysicalResourceKey("rail", "r1")
        ev = [evidence("ev", resource, 10)]
        d = DemandCandidates("d", 1, "tonnes", (
            candidate("c", ["e"], 1,
                      [use("e", resource, "ev", True, 100, 120)]),
        ))
        with self.assertRaisesRegex(SearchError, "invalid resource-use quantity"):
            solve_resource_aware((d,), ev, POLICY)

    def test_boolean_observation_time_is_rejected(self):
        resource = PhysicalResourceKey("rail", "r1")
        ev = [evidence("ev", resource, 10, observed_at=True)]
        d = DemandCandidates("d", 1, "tonnes", (
            candidate("c", ["e"], 1, [use("e", resource, "ev", 1, 100, 120)]),
        ))
        with self.assertRaisesRegex(SearchError, "invalid capacity, revision"):
            solve_resource_aware((d,), ev, POLICY)

    def test_candidate_total_cost_overflow_is_rejected(self):
        resource = PhysicalResourceKey("rail", "r1")
        ev = [evidence("ev", resource, 10)]
        d1 = DemandCandidates("d1", (1 << 64) - 1, "tonnes", (
            candidate("c1", ["e1"], 2,
                      [use("e1", resource, "ev", (1 << 64) - 1, 100, 120)]),
        ))
        with self.assertRaisesRegex(SearchError, "candidate objective arithmetic overflow"):
            solve_resource_aware((d1,), ev, POLICY)

    def test_concurrent_quantity_sum_overflow_fails_closed(self):
        resource = PhysicalResourceKey("rail", "r1")
        max_u64 = (1 << 64) - 1
        ev = [evidence("ev", resource, max_u64, "units")]
        demands = tuple(
            DemandCandidates(f"d{i}", max_u64, "units", (
                candidate(f"c{i}", [f"e{i}"], 0,
                          [use(f"e{i}", resource, "ev", max_u64, 100, 200, "units")]),
            )) for i in range(2)
        )
        with self.assertRaisesRegex(SearchError, "concurrent capacity arithmetic overflow"):
            solve_resource_aware(demands, ev, POLICY)

    def test_branch_and_bound_prunes_and_matches_oracle(self):
        demands, ev = two_demand_alias_fixture()
        report = solve_resource_aware(demands, ev, POLICY)
        self.assertGreater(report.bound_prunes, 0)
        self.assertEqual((report.total_cost, report.signature),
                         brute_force_oracle(demands, ev, POLICY))

    def test_boolean_policy_time_is_rejected(self):
        demands, ev = two_demand_alias_fixture()
        invalid = SearchPolicy("bad", "utc-unix-v1", True, 200, 2, 1000)
        with self.assertRaisesRegex(SearchError, "invalid policy time"):
            solve_resource_aware(demands, ev, invalid)

    def test_unreferenced_evidence_is_rejected(self):
        demands, ev = two_demand_alias_fixture()
        unused = evidence("unused", PhysicalResourceKey("warehouse", "w-1"), 5)
        with self.assertRaisesRegex(SearchError, "unreferenced records"):
            solve_resource_aware(demands, (*ev, unused), POLICY)

    def test_ambiguous_capacity_snapshot_for_same_resource_is_rejected(self):
        resource = PhysicalResourceKey("rail", "section-x")
        ev = [evidence("ev-1", resource, 10), evidence("ev-2", resource, 11)]
        demands = (
            DemandCandidates("d1", 1, "tonnes", (
                candidate("c1", ["e1"], 1, [use("e1", resource, "ev-1", 1, 100, 120)]),
            )),
            DemandCandidates("d2", 1, "tonnes", (
                candidate("c2", ["e2"], 1, [use("e2", resource, "ev-2", 1, 120, 140)]),
            )),
        )
        with self.assertRaisesRegex(SearchError, "multiple capacity evidence records"):
            solve_resource_aware(demands, ev, POLICY)


if __name__ == "__main__":
    unittest.main(verbosity=2)
