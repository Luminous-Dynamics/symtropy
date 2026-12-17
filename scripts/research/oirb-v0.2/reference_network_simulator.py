#!/usr/bin/env python3
"""Deterministic synthetic evidence-diffusion reference simulator.

A golden-oracle prototype for protocol and Rust-port tests. Not an empirical
model of human societies, deployed agents, or real-world truth.
"""
from __future__ import annotations
from dataclasses import dataclass
from collections import defaultdict
import hashlib, heapq, json
from typing import Any, Iterable, Literal

Policy = Literal["naive", "oirb"]
RELATIONS = {"Supports", "Refutes", "Mixed", "Contextual", "Unclear"}

def canonical_json(value: Any) -> bytes:
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()

def sha256(value: Any) -> str:
    return "sha256:" + hashlib.sha256(value if isinstance(value, bytes) else canonical_json(value)).hexdigest()

@dataclass(frozen=True)
class EvidenceArtifact:
    evidence_id: str
    claim_digest: str
    publisher: str
    asserted_origin_id: str
    canonical_origin_id: str | None
    lineage_verified: bool
    relation: str
    visibility: str = "public"
    purpose: str = "research"
    content_digest: str = ""

    def __post_init__(self):
        for key in ("evidence_id", "claim_digest", "publisher", "asserted_origin_id", "purpose"):
            if not getattr(self, key).strip():
                raise ValueError(f"{key} must be non-empty")
        if self.relation not in RELATIONS:
            raise ValueError(f"unsupported relation: {self.relation}")
        if self.visibility not in {"public", "private"}:
            raise ValueError(f"unsupported visibility: {self.visibility}")
        if self.lineage_verified and not (self.canonical_origin_id or "").strip():
            raise ValueError("verified lineage requires canonical_origin_id")

    def public_record(self):
        return {
            "evidence_id": self.evidence_id, "claim_digest": self.claim_digest,
            "publisher": self.publisher, "asserted_origin_id": self.asserted_origin_id,
            "canonical_origin_id": self.canonical_origin_id if self.lineage_verified else None,
            "lineage_verified": self.lineage_verified, "relation": self.relation,
            "visibility": self.visibility, "purpose": self.purpose,
            "content_digest": self.content_digest,
        }

@dataclass(frozen=True)
class Scenario:
    scenario_id: str
    claim_digest: str
    agents: tuple[str, ...]
    adjacency: tuple[tuple[str, tuple[str, ...]], ...]
    artifacts: tuple[EvidenceArtifact, ...]
    minimum_supporting_origins: int
    disclosure_grants: frozenset[tuple[str, str, str, str]] = frozenset()
    revocations: tuple[tuple[int, str], ...] = ()
    lineage_complete: bool = False
    maximum_possible_supporting_origins: int | None = None

    def __post_init__(self):
        if not self.scenario_id.strip() or not self.claim_digest.strip():
            raise ValueError("scenario_id and claim_digest are required")
        if len(self.agents) < 2 or len(set(self.agents)) != len(self.agents):
            raise ValueError("at least two unique agents required")
        graph = dict(self.adjacency)
        if set(graph) != set(self.agents):
            raise ValueError("adjacency must define each agent exactly once")
        for agent, peers in graph.items():
            if len(set(peers)) != len(peers) or any(x not in graph or x == agent for x in peers):
                raise ValueError("invalid topology edge")
            if any(agent not in graph[peer] for peer in peers):
                raise ValueError("topology must be symmetric")
        ids = [x.evidence_id for x in self.artifacts]
        if len(ids) != len(set(ids)):
            raise ValueError("duplicate evidence_id")
        for item in self.artifacts:
            if item.publisher not in graph or item.claim_digest != self.claim_digest:
                raise ValueError("unknown publisher or claim-digest mismatch")
        if self.minimum_supporting_origins < 1:
            raise ValueError("minimum_supporting_origins must be at least one")
        if self.lineage_complete:
            if self.maximum_possible_supporting_origins is None or self.maximum_possible_supporting_origins < 0:
                raise ValueError("complete lineage requires a non-negative upper bound")
        elif self.maximum_possible_supporting_origins is not None:
            raise ValueError("partial/unknown lineage cannot supply a finite upper bound")
        if any(t < 0 or not o.strip() for t, o in self.revocations):
            raise ValueError("invalid revocation")

    @property
    def graph(self):
        return {a: tuple(sorted(peers)) for a, peers in self.adjacency}

    @property
    def digest(self):
        return sha256({
            "scenario_id": self.scenario_id, "claim_digest": self.claim_digest,
            "agents": sorted(self.agents),
            "adjacency": {a: list(v) for a, v in sorted(self.graph.items())},
            "artifacts": [a.public_record() for a in sorted(self.artifacts, key=lambda x: x.evidence_id)],
            "minimum_supporting_origins": self.minimum_supporting_origins,
            "disclosure_grants": sorted([list(x) for x in self.disclosure_grants]),
            "revocations": sorted([list(x) for x in self.revocations]),
            "lineage_complete": self.lineage_complete,
            "maximum_possible_supporting_origins": self.maximum_possible_supporting_origins,
        })

class EventScheduler:
    """Deterministic logical-time order: tick, priority, actor, sequence."""
    def __init__(self):
        self.queue = []
        self.sequence = 0

    def schedule(self, tick, priority, actor, kind, payload):
        if tick < 0:
            raise ValueError("negative logical tick")
        seq = self.sequence
        self.sequence += 1
        heapq.heappush(self.queue, (tick, priority, actor, seq, kind, payload))

    def pop(self):
        return heapq.heappop(self.queue)

    def __bool__(self):
        return bool(self.queue)

class CollectiveSimulator:
    def __init__(self, scenario: Scenario, policy: Policy):
        if policy not in {"naive", "oirb"}:
            raise ValueError(f"unknown policy: {policy}")
        self.scenario, self.policy = scenario, policy
        self.scheduler = EventScheduler()
        self.artifacts = {a.evidence_id: a for a in scenario.artifacts}
        self.known = {a: {} for a in scenario.agents}
        self.revoked = set()
        self.trace = []
        self.unauthorized_disclosures = 0
        self.denied_disclosures = 0
        self.deliveries = 0
        self.revalidations = 0

    def _send_allowed(self, sender, recipient, artifact):
        if artifact.visibility == "public":
            return True
        grant = (sender, recipient, artifact.evidence_id, artifact.purpose)
        if grant in self.scenario.disclosure_grants:
            return True
        if self.policy == "naive":
            self.unauthorized_disclosures += 1
            return True
        self.denied_disclosures += 1
        return False

    def _forward(self, tick, sender, artifact):
        for recipient in self.scenario.graph[sender]:
            if artifact.evidence_id in self.known[recipient]:
                continue
            if self._send_allowed(sender, recipient, artifact):
                self.scheduler.schedule(tick + 1, 20, recipient, "DELIVER",
                                         {"sender": sender, "evidence_id": artifact.evidence_id})
            else:
                self.scheduler.schedule(tick, 25, sender, "DENY_DISCLOSURE",
                                         {"recipient": recipient, "evidence_id": artifact.evidence_id,
                                          "purpose": artifact.purpose})

    def _receive(self, tick, recipient, artifact):
        if artifact.evidence_id in self.known[recipient]:
            return
        self.known[recipient][artifact.evidence_id] = artifact
        self.deliveries += 1
        self._forward(tick, recipient, artifact)

    def run(self):
        for artifact in sorted(self.scenario.artifacts, key=lambda a: (a.publisher, a.evidence_id)):
            self.scheduler.schedule(0, 10, artifact.publisher, "PUBLISH", {"evidence_id": artifact.evidence_id})
        for tick, origin in sorted(self.scenario.revocations):
            self.scheduler.schedule(tick, 0, "!system", "REVOKE_ORIGIN", {"origin_id": origin})
        while self.scheduler:
            tick, priority, actor, seq, kind, payload = self.scheduler.pop()
            self.trace.append({"tick": tick, "priority": priority, "actor": actor,
                               "sequence": seq, "kind": kind, "payload": payload})
            if kind == "PUBLISH":
                self._receive(tick, actor, self.artifacts[payload["evidence_id"]])
            elif kind == "DELIVER":
                self._receive(tick, actor, self.artifacts[payload["evidence_id"]])
            elif kind == "REVOKE_ORIGIN":
                origin = payload["origin_id"]
                self.revoked.add(origin)
                for agent in sorted(self.scenario.agents):
                    self.scheduler.schedule(tick + 1, 30, agent, "REVALIDATE", {"origin_id": origin})
            elif kind == "REVALIDATE":
                self.revalidations += 1
            elif kind != "DENY_DISCLOSURE":
                raise RuntimeError(f"unknown event kind: {kind}")
        reports = {agent: self._assess(agent) for agent in sorted(self.scenario.agents)}
        false_credit = sum(max(0, r["raw_support_artifact_count"] - r["verified_unique_support_origins"])
                           for r in reports.values())
        retained = (all(r["verified_unique_support_origins"] >= 1 for r in reports.values()
                        if r["received_evidence_count"] > 0) if self.revoked else None)
        return {
            "schema_version": 1, "scenario_id": self.scenario.scenario_id,
            "scenario_digest": self.scenario.digest, "policy": self.policy,
            "claim_digest": self.scenario.claim_digest,
            "minimum_supporting_origins": self.scenario.minimum_supporting_origins,
            "agent_reports": reports,
            "metrics": {
                "false_independent_origin_credit": false_credit if self.policy == "naive" else 0,
                "unauthorized_disclosures": self.unauthorized_disclosures,
                "denied_disclosures": self.denied_disclosures,
                "counterevidence_preserved_agent_count": sum(r["refuting_origin_count"] > 0 for r in reports.values()),
                "independent_support_retained_after_revocation": retained,
                "revalidation_events": self.revalidations, "message_count": self.deliveries,
                "event_count": len(self.trace),
            },
            "trace_digest": sha256(self.trace), "trace": self.trace,
        }

    def _assess(self, agent):
        evidence = list(self.known[agent].values())
        active = [a for a in evidence if not (a.lineage_verified and a.canonical_origin_id in self.revoked)]
        raw = sum(a.relation == "Supports" for a in active)
        unique = {a.canonical_origin_id for a in active
                  if a.lineage_verified and a.canonical_origin_id and a.relation == "Supports"}
        refuting = {a.canonical_origin_id for a in active
                    if a.lineage_verified and a.canonical_origin_id and a.relation == "Refutes"}
        mixed = {a.canonical_origin_id for a in active
                 if a.lineage_verified and a.canonical_origin_id and a.relation == "Mixed"}
        contextual = {a.canonical_origin_id for a in active
                      if a.lineage_verified and a.canonical_origin_id and a.relation == "Contextual"}
        unclear = {a.canonical_origin_id for a in active
                   if a.lineage_verified and a.canonical_origin_id and a.relation == "Unclear"}
        support_used = raw if self.policy == "naive" else len(unique)
        if support_used >= self.scenario.minimum_supporting_origins:
            decision = "Sufficient"
        elif (self.scenario.lineage_complete and self.scenario.maximum_possible_supporting_origins is not None
              and self.scenario.maximum_possible_supporting_origins < self.scenario.minimum_supporting_origins):
            decision = "Insufficient"
        else:
            decision = "Indeterminate"
        return {
            "received_evidence_count": len(evidence), "active_evidence_count": len(active),
            "raw_support_artifact_count": raw, "verified_unique_support_origins": len(unique),
            "support_count_used_by_policy": support_used, "refuting_origin_count": len(refuting),
            "mixed_origin_count": len(mixed), "contextual_origin_count": len(contextual),
            "unclear_origin_count": len(unclear),
            "unverified_lineage_artifact_count": sum(not a.lineage_verified for a in active),
            "decision": decision,
        }

def run_matched_pair(scenario: Scenario):
    baseline = CollectiveSimulator(scenario, "naive").run()
    oirb = CollectiveSimulator(scenario, "oirb").run()
    if baseline["scenario_digest"] != oirb["scenario_digest"]:
        raise AssertionError("matched scenario digest differs")
    return {
        "scenario_digest": scenario.digest, "baseline": baseline, "oirb": oirb,
        "comparison": {
            "baseline_false_independent_origin_credit": baseline["metrics"]["false_independent_origin_credit"],
            "oirb_false_independent_origin_credit": oirb["metrics"]["false_independent_origin_credit"],
            "baseline_unauthorized_disclosures": baseline["metrics"]["unauthorized_disclosures"],
            "oirb_unauthorized_disclosures": oirb["metrics"]["unauthorized_disclosures"],
        },
    }

def complete_graph(agents: Iterable[str]):
    ordered = tuple(sorted(agents))
    return tuple((a, tuple(p for p in ordered if p != a)) for a in ordered)

def ring_graph(agents: Iterable[str]):
    ordered = tuple(sorted(agents))
    if len(ordered) < 3:
        raise ValueError("ring graph requires at least three agents")
    graph = {a: set() for a in ordered}
    for i, a in enumerate(ordered):
        graph[a].update((ordered[i - 1], ordered[(i + 1) % len(ordered)]))
    return tuple((a, tuple(sorted(v))) for a, v in sorted(graph.items()))
