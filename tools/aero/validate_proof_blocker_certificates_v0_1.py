#!/usr/bin/env python3
"""Independent Python verifier for AERO proof-carrying cutsets v0.1.

No Rust code or optimized generator is imported. A bounded, transparent
powerset oracle independently checks whether both reported minimal families
are complete for the supplied finite blocker universe.
"""
from __future__ import annotations
import hashlib
import json
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "docs/research/aviation/examples/aero_certified_proof_plan_v0_1.json"
CANON = "rust-serde-json-struct-order-v1"
BLOCKERS = {"MISSING", "INCOMPLETE", "REJECTED", "UNVERIFIED", "OUT_OF_SCOPE",
            "CONTRADICTORY", "STALE", "UNSUPPORTED", "INVALIDATED_BY_CHANGE"}
MAX_NODE_ID_BYTES = 256
MAX_REASON_BYTES = 4096


class Invalid(ValueError):
    pass


def unique_pairs(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise Invalid(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def exact(value: Any, fields: set[str], where: str) -> dict[str, Any]:
    if not isinstance(value, dict) or set(value) != fields:
        raise Invalid(f"{where}: field set mismatch")
    return value


def valid_id(value: Any) -> bool:
    return (
        isinstance(value, str)
        and bool(value.strip())
        and len(value.encode("utf-8")) <= MAX_NODE_ID_BYTES
        and value == value.strip()
        and all(0x21 <= ord(char) <= 0x7E for char in value)
    )


def canonical_graph(raw: Any) -> tuple[dict[str, Any], dict[str, dict[str, Any]]]:
    graph = exact(raw, {"root_id", "nodes"}, "graph")
    root = graph["root_id"]
    if not valid_id(root) or not isinstance(graph["nodes"], list):
        raise Invalid("graph root/nodes invalid")
    nodes: dict[str, dict[str, Any]] = {}
    for index, value in enumerate(graph["nodes"]):
        node = exact(value, {"node_id", "proposition"}, f"node[{index}]")
        node_id = node["node_id"]
        if not valid_id(node_id) or node_id in nodes:
            raise Invalid("empty/noncanonical/duplicate node ID")
        prop = node["proposition"]
        if not isinstance(prop, dict):
            raise Invalid("proposition must be an object")
        kind = prop.get("kind")
        shapes = {"SATISFIED": {"kind"}, "BLOCKED": {"kind", "class"},
                  "INELIGIBLE": {"kind", "reason"}, "ALL": {"kind", "children"},
                  "ANY": {"kind", "children"}}
        if kind not in shapes:
            raise Invalid(f"unsupported proposition at {node_id}")
        prop = exact(prop, shapes[kind], f"proposition {node_id}")
        if kind == "BLOCKED" and prop["class"] not in BLOCKERS:
            raise Invalid("unsupported blocker class")
        if kind == "INELIGIBLE" and (
            not isinstance(prop["reason"], str)
            or not prop["reason"].strip()
            or len(prop["reason"].encode("utf-8")) > MAX_REASON_BYTES
        ):
            raise Invalid("empty ineligibility reason")
        if kind in {"ALL", "ANY"}:
            children = prop["children"]
            if not isinstance(children, list) or not children or any(not valid_id(x) for x in children):
                raise Invalid("invalid children")
            if len(children) != len(set(children)):
                raise Invalid("duplicate child")
            prop = {"kind": kind, "children": sorted(children)}
        nodes[node_id] = {"node_id": node_id, "proposition": prop}
    if root not in nodes:
        raise Invalid("missing root")
    for node_id, node in nodes.items():
        prop = node["proposition"]
        if prop["kind"] in {"ALL", "ANY"} and any(x not in nodes for x in prop["children"]):
            raise Invalid(f"missing child from {node_id}")

    visiting: set[str] = set()
    visited: set[str] = set()
    def dfs(node_id: str) -> None:
        if node_id in visited:
            return
        if node_id in visiting:
            raise Invalid(f"cycle at {node_id}")
        visiting.add(node_id)
        prop = nodes[node_id]["proposition"]
        if prop["kind"] in {"ALL", "ANY"}:
            for child in prop["children"]:
                dfs(child)
        visiting.remove(node_id)
        visited.add(node_id)
    dfs(root)
    if visited != set(nodes):
        raise Invalid("unreachable node")
    canonical = {"root_id": root, "nodes": [nodes[x] for x in sorted(nodes)]}
    return canonical, nodes


def graph_digest(graph: dict[str, Any]) -> str:
    body = {"schema": "AeroProofGraphV0_1",
            "canonicalization_profile": CANON, "graph": graph}
    encoded = json.dumps(body, ensure_ascii=False, separators=(",", ":")).encode()
    return hashlib.sha256(encoded).hexdigest()


def root_of(w: Any) -> str:
    if not isinstance(w, dict) or not isinstance(w.get("node_id"), str):
        raise Invalid("witness has no node ID")
    return w["node_id"]


def derivation(node_id: str, witness: Any, nodes: dict[str, dict[str, Any]]) -> frozenset[str]:
    if root_of(witness) != node_id:
        raise Invalid("completion witness node mismatch")
    prop = nodes[node_id]["proposition"]
    kind = witness.get("kind")
    if prop["kind"] == "SATISFIED":
        exact(witness, {"kind", "node_id"}, "SATISFIED witness")
        if kind != "SATISFIED":
            raise Invalid("expected SATISFIED witness")
        return frozenset()
    if prop["kind"] == "BLOCKED":
        exact(witness, {"kind", "node_id", "blocker_class"}, "BLOCKED witness")
        if kind != "BLOCKED" or witness["blocker_class"] != prop["class"]:
            raise Invalid("blocked class mismatch")
        return frozenset({node_id})
    if prop["kind"] == "ALL":
        exact(witness, {"kind", "node_id", "children"}, "ALL witness")
        children = witness["children"]
        if kind != "ALL" or [root_of(x) for x in children] != prop["children"]:
            raise Invalid("AND witness must prove every child exactly once")
        leaves: set[str] = set()
        for child in children:
            leaves.update(derivation(root_of(child), child, nodes))
        return frozenset(leaves)
    if prop["kind"] == "ANY":
        exact(witness, {"kind", "node_id", "selected_child_id", "child"}, "ANY witness")
        child_id = witness["selected_child_id"]
        if kind != "ANY" or child_id not in prop["children"] or root_of(witness["child"]) != child_id:
            raise Invalid("OR witness selects an invalid child")
        return derivation(child_id, witness["child"], nodes)
    raise Invalid("ineligible node cannot discharge a completion path")


def no_path(node_id: str, witness: Any, nodes: dict[str, dict[str, Any]], cutset: set[str]) -> None:
    if root_of(witness) != node_id:
        raise Invalid("no-path witness node mismatch")
    prop = nodes[node_id]["proposition"]
    kind = witness.get("kind")
    if prop["kind"] == "BLOCKED":
        exact(witness, {"kind", "node_id", "blocker_class"}, "removed blocker")
        if kind != "REMOVED_BLOCKER" or node_id not in cutset or witness["blocker_class"] != prop["class"]:
            raise Invalid("no-path blocker not in cutset")
        return
    if prop["kind"] == "INELIGIBLE":
        exact(witness, {"kind", "node_id", "reason"}, "ineligible witness")
        if kind != "INELIGIBLE" or witness["reason"] != prop["reason"]:
            raise Invalid("ineligibility witness mismatch")
        return
    if prop["kind"] == "ALL":
        exact(witness, {"kind", "node_id", "blocked_child"}, "AND no-path witness")
        child = witness["blocked_child"]
        if kind != "ALL" or root_of(child) not in prop["children"]:
            raise Invalid("AND no-path witness has no valid blocked child")
        no_path(root_of(child), child, nodes, cutset)
        return
    if prop["kind"] == "ANY":
        exact(witness, {"kind", "node_id", "children"}, "OR no-path witness")
        children = witness["children"]
        if kind != "ANY" or [root_of(x) for x in children] != prop["children"]:
            raise Invalid("OR no-path witness must cover every alternative")
        for child in children:
            no_path(root_of(child), child, nodes, cutset)
        return
    raise Invalid("satisfied node cannot carry a no-path witness")


def canon_ids(value: Any, where: str) -> list[str]:
    if not isinstance(value, list) or any(not valid_id(x) for x in value) or value != sorted(set(value)):
        raise Invalid(f"{where}: IDs must be sorted and unique")
    return value


MAX_COMPLETENESS_SUBSETS = 1_000_000
MAX_COMPLETENESS_STEPS = 5_000_000


def exact_completeness_oracle(
    graph: dict[str, Any],
    nodes: dict[str, dict[str, Any]],
) -> tuple[list[list[str]], list[list[str]]]:
    blockers = sorted(
        node_id for node_id, node in nodes.items()
        if node["proposition"]["kind"] == "BLOCKED"
    )
    if len(blockers) >= 63:
        raise Invalid("independent completeness powerset exceeds representable bound")
    subset_count = 1 << len(blockers)
    if subset_count > MAX_COMPLETENESS_SUBSETS:
        raise Invalid("independent completeness powerset exceeds configured limit")
    steps = 0

    def tick() -> None:
        nonlocal steps
        steps += 1
        if steps > MAX_COMPLETENESS_STEPS:
            raise Invalid("independent completeness oracle exceeds verification budget")

    def proves(node_id: str, resolved: frozenset[str]) -> bool:
        tick()
        prop = nodes[node_id]["proposition"]
        kind = prop["kind"]
        if kind == "SATISFIED":
            return True
        if kind == "BLOCKED":
            return node_id in resolved
        if kind == "INELIGIBLE":
            return False
        if kind == "ALL":
            return all(proves(child, resolved) for child in prop["children"])
        if kind == "ANY":
            return any(proves(child, resolved) for child in prop["children"])
        raise Invalid(f"unexpected proposition kind: {kind}")

    minimal_completions: list[frozenset[str]] = []
    for mask in range(subset_count):
        tick()
        candidate = frozenset(
            blocker for index, blocker in enumerate(blockers) if mask & (1 << index)
        )
        if not proves(graph["root_id"], candidate):
            continue
        if any(existing.issubset(candidate) for existing in minimal_completions):
            continue
        minimal_completions.append(candidate)
    minimal_completions.sort(key=lambda item: (len(item), tuple(sorted(item))))

    minimal_cutsets: list[frozenset[str]] = []
    for mask in range(subset_count):
        tick()
        candidate = frozenset(
            blocker for index, blocker in enumerate(blockers) if mask & (1 << index)
        )
        if not all(not completion.isdisjoint(candidate) for completion in minimal_completions):
            continue
        if any(existing.issubset(candidate) for existing in minimal_cutsets):
            continue
        minimal_cutsets.append(candidate)
    minimal_cutsets.sort(key=lambda item: (len(item), tuple(sorted(item))))
    return (
        [sorted(item) for item in minimal_completions],
        [sorted(item) for item in minimal_cutsets],
    )


def verify(raw_graph: Any, cert_value: Any) -> None:
    graph, nodes = canonical_graph(raw_graph)
    digest = graph_digest(graph)
    cert = exact(cert_value, {"schema", "canonicalization_profile", "graph_sha256",
                              "plan", "completion_witnesses", "cutset_witnesses"}, "certificate")
    if cert["schema"] != "AeroCertifiedProofPlanV0_1" or cert["canonicalization_profile"] != CANON:
        raise Invalid("certificate schema/profile mismatch")
    if cert["graph_sha256"] != digest:
        raise Invalid("graph digest mismatch")
    plan = exact(cert["plan"], {"proof_completion_sets", "blocker_cutsets"}, "plan")
    comps = [canon_ids(x, "completion") for x in plan["proof_completion_sets"]]
    cuts = [canon_ids(x, "cutset") for x in plan["blocker_cutsets"]]
    expected_comps, expected_cuts = exact_completeness_oracle(graph, nodes)
    if comps != expected_comps:
        raise Invalid("completion family is incomplete or contains a non-minimal/invalid set")
    if cuts != expected_cuts:
        raise Invalid("blocker cutset family is incomplete or contains a non-minimal/invalid set")
    if not comps or comps != sorted(comps, key=lambda x: (len(x), x)) or cuts != sorted(cuts, key=lambda x: (len(x), x)):
        raise Invalid("proof/cutset family is empty or noncanonical")
    if len({tuple(x) for x in comps}) != len(comps) or len({tuple(x) for x in cuts}) != len(cuts):
        raise Invalid("duplicate proof/cutset family member")
    if [] in comps and (comps != [[]] or cuts):
        raise Invalid("satisfied proof must be the only completion and have no cutsets")
    if [] not in comps and any(not x for x in cuts):
        raise Invalid("empty cutset cannot hit non-empty completion paths")

    comp_w = cert["completion_witnesses"]
    cut_w = cert["cutset_witnesses"]
    if len(comp_w) != len(comps) or len(cut_w) != len(cuts):
        raise Invalid("witness family length mismatch")
    comp_lookup = {tuple(x) for x in comps}
    cut_lookup = {tuple(x) for x in cuts}

    for values, witness in zip(comps, comp_w):
        exact(witness, {"graph_sha256", "completion_set", "derivation", "private_cutsets"}, "completion witness")
        if witness["graph_sha256"] != digest or witness["completion_set"] != values:
            raise Invalid("completion witness binding mismatch")
        leaves = derivation(graph["root_id"], witness["derivation"], nodes)
        if sorted(leaves) != values:
            raise Invalid("completion witness leaf union mismatch")
        private = witness["private_cutsets"]
        if len(private) != len(values):
            raise Invalid("completion private-cutset count mismatch")
        for blocker, proof in zip(values, private):
            exact(proof, {"blocker_id", "cutset", "no_path"}, "private cutset proof")
            h = canon_ids(proof["cutset"], "private cutset")
            if proof["blocker_id"] != blocker or tuple(h) not in cut_lookup:
                raise Invalid("private cutset identity mismatch")
            if set(values).intersection(h) != {blocker}:
                raise Invalid("private cutset does not isolate its blocker")
            no_path(graph["root_id"], proof["no_path"], nodes, set(h))

    for values, witness in zip(cuts, cut_w):
        exact(witness, {"graph_sha256", "cutset", "no_path", "private_paths"}, "cutset witness")
        if witness["graph_sha256"] != digest or witness["cutset"] != values:
            raise Invalid("cutset witness binding mismatch")
        for blocker in values:
            if nodes.get(blocker, {}).get("proposition", {}).get("kind") != "BLOCKED":
                raise Invalid("cutset member is not a blocker node")
        no_path(graph["root_id"], witness["no_path"], nodes, set(values))
        private = witness["private_paths"]
        if len(private) != len(values):
            raise Invalid("cutset private-path count mismatch")
        for blocker, proof in zip(values, private):
            exact(proof, {"blocker_id", "completion_set", "derivation"}, "private path proof")
            p = canon_ids(proof["completion_set"], "private completion")
            if proof["blocker_id"] != blocker or tuple(p) not in comp_lookup:
                raise Invalid("private path identity mismatch")
            if set(values).intersection(p) != {blocker}:
                raise Invalid("private path does not isolate its blocker")
            if sorted(derivation(graph["root_id"], proof["derivation"], nodes)) != p:
                raise Invalid("private path derivation mismatch")

    for completion in comps:
        for cutset in cuts:
            if set(completion).isdisjoint(cutset):
                raise Invalid("completion fails to hit a blocker cutset")


def main() -> int:
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"), object_pairs_hook=unique_pairs)
    exact(fixture, {"schema", "cases"}, "fixture")
    if fixture["schema"] != "AeroCertifiedProofPlanFixtureV0_1":
        raise Invalid("fixture schema mismatch")
    if not isinstance(fixture["cases"], list) or len(fixture["cases"]) != 3:
        raise Invalid("fixture must contain the three frozen semantic cases")
    seen: set[str] = set()
    for case in fixture["cases"]:
        exact(case, {"case_id", "graph", "certified"}, "fixture case")
        if case["case_id"] in seen:
            raise Invalid("duplicate certificate fixture case ID")
        seen.add(case["case_id"])
        verify(case["graph"], case["certified"])
    if seen != {"or-of-ands", "shared-common-cause", "already-satisfied-alternative"}:
        raise Invalid("certificate fixture case set changed")
    # The typed Rust and JSON-schema profiles share bounded string identities.
    oversized_node_graph = {
        "root_id": "x" * (MAX_NODE_ID_BYTES + 1),
        "nodes": [{
            "node_id": "x" * (MAX_NODE_ID_BYTES + 1),
            "proposition": {"kind": "SATISFIED"},
        }],
    }
    try:
        canonical_graph(oversized_node_graph)
    except Invalid:
        pass
    else:
        raise Invalid("oversized graph node ID was accepted")

    # Mutual hitting and private-edge minimality alone do not prove family
    # completeness. Retaining only {a,c} and {b,d} remains mutually minimal
    # for {{a,b},{c,d}} but omits two valid minimal cutsets.
    incomplete = json.loads(json.dumps(fixture["cases"][0]))
    allowed = {("a", "c"), ("b", "d")}
    incomplete["certified"]["plan"]["blocker_cutsets"] = [
        item for item in incomplete["certified"]["plan"]["blocker_cutsets"]
        if tuple(item) in allowed
    ]
    incomplete["certified"]["cutset_witnesses"] = [
        item for item in incomplete["certified"]["cutset_witnesses"]
        if tuple(item["cutset"]) in allowed
    ]
    for witness in incomplete["certified"]["completion_witnesses"]:
        witness["private_cutsets"] = [
            item for item in witness["private_cutsets"]
            if tuple(item["cutset"]) in allowed
        ]
    try:
        verify(incomplete["graph"], incomplete["certified"])
    except Invalid as error:
        if "cutset family is incomplete" not in str(error):
            raise
    else:
        raise Invalid("mutually minimal but incomplete dual families were accepted")

    print("PASS: independent Python verification of 3 known-answer certificates (OR-of-ANDs, shared common cause, satisfied alternative)")
    print("PASS: graph digest, AND/OR derivations, no-path proofs, private edges, exact bounded family completeness, blocker duality and empty-path semantics")
    print("LIMIT: three synthetic known-answer graphs; no graph-universe completeness, evidence authenticity, or physical truth")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (Invalid, KeyError, TypeError) as error:
        raise SystemExit(f"FAIL: {error}") from error
