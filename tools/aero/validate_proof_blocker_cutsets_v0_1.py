#!/usr/bin/env python3
"""Independent Python oracle for bounded AERO AND/OR proof blocker cutsets.

This implementation deliberately uses Python sets and its own graph traversal;
it does not invoke or consume Rust-derived completion/cutset outputs.
"""
from __future__ import annotations

import json
from pathlib import Path
from typing import Any


class OracleError(ValueError):
    pass


def _minimal_antichain(items: list[frozenset[str]]) -> list[frozenset[str]]:
    unique = set(items)
    ordered = sorted(unique, key=lambda item: (len(item), tuple(sorted(item))))
    result: list[frozenset[str]] = []
    for candidate in ordered:
        if any(existing.issubset(candidate) for existing in result):
            continue
        result.append(candidate)
    return result


def _index_graph(graph: dict[str, Any]) -> dict[str, dict[str, Any]]:
    root = graph.get("root_id")
    if not isinstance(root, str) or not root:
        raise OracleError("missing or empty root_id")

    nodes: dict[str, dict[str, Any]] = {}
    for node in graph.get("nodes", []):
        node_id = node.get("node_id")
        if not isinstance(node_id, str) or not node_id.strip():
            raise OracleError("empty node ID")
        if node_id in nodes:
            raise OracleError(f"duplicate node ID: {node_id}")
        nodes[node_id] = node.get("proposition", {})

    if root not in nodes:
        raise OracleError(f"missing root: {root}")

    for parent, proposition in nodes.items():
        kind = proposition.get("kind")
        if kind not in {"SATISFIED", "BLOCKED", "INELIGIBLE", "ALL", "ANY"}:
            raise OracleError(f"unsupported proposition kind at {parent}")
        if kind not in {"ALL", "ANY"}:
            continue
        children = proposition.get("children")
        if not isinstance(children, list) or not children:
            raise OracleError(f"empty operator at {parent}")
        if len(children) != len(set(children)):
            raise OracleError(f"duplicate child reference at {parent}")
        for child in children:
            if child not in nodes:
                raise OracleError(f"missing child {child} from {parent}")
    return nodes


def _completion_sets(
    node_id: str,
    nodes: dict[str, dict[str, Any]],
    visiting: set[str],
    cache: dict[str, list[frozenset[str]]],
    limit: int,
) -> list[frozenset[str]]:
    if node_id in cache:
        return cache[node_id]
    if node_id in visiting:
        raise OracleError(f"cycle at {node_id}")
    visiting.add(node_id)

    proposition = nodes[node_id]
    kind = proposition["kind"]
    if kind == "SATISFIED":
        result = [frozenset()]
    elif kind == "BLOCKED":
        result = [frozenset({node_id})]
    elif kind == "INELIGIBLE":
        result = []
    elif kind == "ANY":
        alternatives: list[frozenset[str]] = []
        for child in proposition["children"]:
            alternatives.extend(
                _completion_sets(child, nodes, visiting, cache, limit)
            )
            alternatives = _minimal_antichain(alternatives)
            if len(alternatives) > limit:
                raise OracleError(f"enumeration limit exceeded: {limit}")
        result = alternatives
    elif kind == "ALL":
        combinations: list[frozenset[str]] = [frozenset()]
        for child in proposition["children"]:
            child_sets = _completion_sets(child, nodes, visiting, cache, limit)
            if not child_sets:
                combinations = []
                break
            if len(combinations) * len(child_sets) > limit * 4:
                raise OracleError(f"enumeration limit exceeded: {limit}")
            next_sets: list[frozenset[str]] = []
            for current in combinations:
                for alternative in child_sets:
                    next_sets.append(current.union(alternative))
            combinations = _minimal_antichain(next_sets)
            if len(combinations) > limit:
                raise OracleError(f"enumeration limit exceeded: {limit}")
        result = combinations
    else:  # guarded by _index_graph
        raise OracleError(f"unsupported proposition kind: {kind}")

    visiting.remove(node_id)
    if len(result) > limit:
        raise OracleError(f"enumeration limit exceeded: {limit}")
    cache[node_id] = result
    return result


def _minimal_hitting_sets(
    paths: list[frozenset[str]], limit: int
) -> list[frozenset[str]]:
    if not paths:
        raise OracleError("no admissible proof path")
    if any(not path for path in paths):
        return []

    candidates: list[frozenset[str]] = [frozenset()]
    for path in paths:
        if len(candidates) * len(path) > limit * 4:
            raise OracleError(f"enumeration limit exceeded: {limit}")
        next_sets: list[frozenset[str]] = []
        for candidate in candidates:
            if not candidate.isdisjoint(path):
                next_sets.append(candidate)
            else:
                for blocker in path:
                    next_sets.append(candidate.union({blocker}))
        candidates = _minimal_antichain(next_sets)
        if len(candidates) > limit:
            raise OracleError(f"enumeration limit exceeded: {limit}")
    return candidates


def derive_proof_plan(
    graph: dict[str, Any], max_sets: int
) -> dict[str, list[list[str]]]:
    if max_sets <= 0:
        raise OracleError("enumeration limit must be greater than zero")
    nodes = _index_graph(graph)
    cache: dict[str, list[frozenset[str]]] = {}
    completions = _completion_sets(
        graph["root_id"], nodes, set(), cache, max_sets
    )
    unreachable = sorted(set(nodes) - set(cache))
    if unreachable:
        raise OracleError(f"unreachable node outside root closure: {unreachable[0]}")
    if not completions:
        raise OracleError("no admissible proof path")
    cuts = _minimal_hitting_sets(completions, max_sets)

    def ordered(family: list[frozenset[str]]) -> list[list[str]]:
        return [
            sorted(item)
            for item in sorted(
                family, key=lambda item: (len(item), tuple(sorted(item)))
            )
        ]

    return {
        "proof_completion_sets": ordered(completions),
        "blocker_cutsets": ordered(cuts),
    }


def _brute_minimal_hitting_sets(
    paths: list[frozenset[str]], universe: list[str]
) -> list[list[str]]:
    result: list[frozenset[str]] = []
    for mask in range(1 << len(universe)):
        candidate = frozenset(
            value for index, value in enumerate(universe) if mask & (1 << index)
        )
        if not all(not candidate.isdisjoint(path) for path in paths):
            continue
        inclusion_minimal = all(
            not all(
                not (candidate - {removed}).isdisjoint(path) for path in paths
            )
            for removed in candidate
        )
        if inclusion_minimal:
            result.append(candidate)
    return [
        sorted(item)
        for item in sorted(
            result, key=lambda item: (len(item), tuple(sorted(item)))
        )
    ]


def _expect_error(graph: dict[str, Any], phrase: str, max_sets: int = 32) -> None:
    try:
        derive_proof_plan(graph, max_sets)
    except OracleError as error:
        if phrase not in str(error):
            raise SystemExit(
                f"FAIL: expected error containing {phrase!r}, got {error!r}"
            )
        return
    raise SystemExit(f"FAIL: graph should have failed with {phrase!r}")


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    fixture_path = (
        root
        / "docs"
        / "research"
        / "aviation"
        / "examples"
        / "aero_proof_blocker_cutsets_v0_1.json"
    )
    fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
    if fixture.get("schema") != "AeroProofBlockerCutsetsFixtureV0_1":
        raise SystemExit("FAIL: fixture schema mismatch")

    for case in fixture.get("cases", []):
        observed = derive_proof_plan(case["graph"], max_sets=128)
        if observed != case["expected"]:
            raise SystemExit(
                f"FAIL: {case['case_id']} expected {case['expected']}, got {observed}"
            )

    _expect_error(
        {
            "root_id": "root",
            "nodes": [
                {"node_id": "root", "proposition": {"kind": "ALL", "children": ["child"]}},
                {"node_id": "child", "proposition": {"kind": "ANY", "children": ["root"]}},
            ],
        },
        "cycle",
    )
    _expect_error(
        {
            "root_id": "root",
            "nodes": [
                {"node_id": "root", "proposition": {"kind": "ALL", "children": ["missing"]}}
            ],
        },
        "missing child",
    )
    _expect_error(
        {
            "root_id": "root",
            "nodes": [
                {"node_id": "root", "proposition": {"kind": "BLOCKED", "class": "MISSING"}},
                {"node_id": "orphan", "proposition": {"kind": "BLOCKED", "class": "STALE"}},
            ],
        },
        "unreachable node",
    )
    _expect_error(
        {
            "root_id": "root",
            "nodes": [
                {"node_id": "root", "proposition": {"kind": "ANY", "children": ["a", "b"]}},
                {"node_id": "a", "proposition": {"kind": "BLOCKED", "class": "MISSING"}},
                {"node_id": "b", "proposition": {"kind": "BLOCKED", "class": "STALE"}},
            ],
        },
        "enumeration limit exceeded",
        max_sets=1,
    )

    universe = ["a", "b", "c"]
    edges = [
        frozenset(
            value for index, value in enumerate(universe) if mask & (1 << index)
        )
        for mask in range(1, 1 << len(universe))
    ]
    # Exhaust every non-empty hypergraph over three vertices against a
    # direct powerset oracle; these are algorithm checks, not operational trials.
    for family_mask in range(1, 1 << len(edges)):
        paths = [
            edge for index, edge in enumerate(edges)
            if family_mask & (1 << index)
        ]
        observed = _minimal_hitting_sets(paths, limit=128)
        expected = _brute_minimal_hitting_sets(paths, universe)
        observed_ordered = [
            sorted(item)
            for item in sorted(
                observed, key=lambda item: (len(item), tuple(sorted(item)))
            )
        ]
        if observed_ordered != expected:
            raise SystemExit(
                f"FAIL: brute-force hypergraph family {family_mask}: "
                f"expected {expected}, got {observed_ordered}"
            )

    print(
        f"PASS: {len(fixture['cases'])} shared proof-completion/cutset vectors "
        "and malformed graph controls"
    )
    print(
        "LIMIT: planning only; no evidence admission, authority, action execution, "
        "or assurance-state mutation"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
