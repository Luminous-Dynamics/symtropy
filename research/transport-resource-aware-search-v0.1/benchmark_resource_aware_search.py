#!/usr/bin/env python3
"""Synthetic scaling benchmark for the resource-aware reference model."""
from __future__ import annotations

import json
import platform
import statistics
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "research" / "transport-resource-aware-search-v0.1"))
from resource_aware_search import (  # noqa: E402
    CapacityEvidence, DemandCandidates, PhysicalResourceKey, ResourceUse,
    RouteCandidate, SearchPolicy, solve_resource_aware,
)


def make_case(demand_count: int, route_count: int = 4):
    shared = PhysicalResourceKey("rail", "shared-corridor")
    evidence = [CapacityEvidence("shared-evidence", shared, max(1, demand_count // 3),
                                 "units", 100, 10_000, 90, 1, "utc-unix-v1")]
    demands = []
    for i in range(demand_count):
        candidates = []
        for j in range(route_count):
            if j == 0:
                resource = shared
                evidence_id = "shared-evidence"
                start, end = 100, 200
                cost = 1
            else:
                resource = PhysicalResourceKey("alternate", f"alt-{i}-{j}")
                evidence_id = f"ev-{i}-{j}"
                evidence.append(CapacityEvidence(evidence_id, resource, 10, "units",
                                                 100, 10_000, 90, 1, "utc-unix-v1"))
                start, end = 100 + (j - 1) * 30, 130 + (j - 1) * 30
                cost = 2 + j
            edge = f"d{i}-route{j}"
            operation = ResourceUse(edge, resource, evidence_id, 1, "units",
                                    start, end, "utc-unix-v1")
            candidates.append(RouteCandidate(f"route-{j}", (edge,), cost, (operation,)))
        demands.append(DemandCandidates(f"d{i:03d}", 1, "units", tuple(candidates)))
    return tuple(demands), tuple(evidence)


def main():
    rows = []
    for n in (3, 4, 5, 6, 7, 8):
        demands, evidence = make_case(n)
        policy = SearchPolicy("synthetic-scale-v1", "utc-unix-v1", 100, 200, 2, 1_000_000)
        samples = []
        last = None
        for _ in range(7):
            start = time.perf_counter()
            last = solve_resource_aware(demands, evidence, policy)
            samples.append((time.perf_counter() - start) * 1000)
        ordered = sorted(samples)
        rows.append({
            "demand_count": n,
            "routes_per_demand": 4,
            "cartesian_combinations": 4 ** n,
            "median_ms": round(statistics.median(samples), 3),
            "p95_ms_nearest_rank": round(ordered[6], 3),
            "search_steps": last.search_steps,
            "capacity_prunes": last.capacity_prunes,
            "bound_prunes": last.bound_prunes,
            "selected_total_cost": last.total_cost,
            "selected_signature": last.signature,
        })
    print(json.dumps({
        "benchmark": "synthetic-resource-aware-search-v0.1",
        "python": sys.version.split()[0],
        "platform": platform.platform(),
        "repetitions_per_case": 7,
        "note": "Local synthetic screening only; not a production or SOTA comparison.",
        "results": rows,
    }, indent=2))


if __name__ == "__main__":
    main()
