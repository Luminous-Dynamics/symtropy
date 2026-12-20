"""Independent resource-aware batch-search reference model.

Research-only reference: exact search over caller-supplied route candidates,
with physical-resource aliases and operation-window capacity checked during
candidate exploration. It does not authenticate evidence, reserve capacity,
or control equipment. The module deliberately has its own simple interval
accounting so a later Rust implementation can be checked against it.
"""
from __future__ import annotations

from dataclasses import dataclass
from enum import Enum
from itertools import product
from typing import Mapping, Sequence


class SearchError(ValueError):
    pass


class SearchBudgetExceeded(SearchError):
    pass


class NoFeasiblePlan(SearchError):
    pass


class EvidenceStatus(str, Enum):
    CURRENT = "reported_current"
    SUPERSEDED = "superseded"
    REVOKED = "revoked"
    CONFLICTED = "conflicted"


@dataclass(frozen=True, order=True)
class PhysicalResourceKey:
    kind: str
    resource_id: str


@dataclass(frozen=True)
class CapacityEvidence:
    evidence_id: str
    resource: PhysicalResourceKey
    capacity: int
    unit: str
    valid_from: int
    valid_until: int
    observed_at: int
    revision: int
    time_profile: str
    status: EvidenceStatus = EvidenceStatus.CURRENT


@dataclass(frozen=True)
class ResourceUse:
    graph_edge_id: str
    resource: PhysicalResourceKey
    evidence_id: str
    quantity: int
    unit: str
    start: int
    end: int
    time_profile: str


@dataclass(frozen=True)
class RouteCandidate:
    candidate_id: str
    edge_ids: tuple[str, ...]
    cost_per_unit: int
    resource_uses: tuple[ResourceUse, ...]


@dataclass(frozen=True)
class DemandCandidates:
    demand_id: str
    quantity: int
    unit: str
    candidates: tuple[RouteCandidate, ...]
    # This is an assertion about the caller's candidate generator, not proof.
    exhaustive_domain_id: str | None = None


@dataclass(frozen=True)
class SearchPolicy:
    policy_id: str
    time_profile: str
    evaluation_time: int
    max_observation_age: int
    allowed_future_skew: int = 0
    max_search_steps: int = 100_000


@dataclass(frozen=True)
class ResourcePeak:
    resource: PhysicalResourceKey
    evidence_id: str
    capacity: int
    unit: str
    peak_quantity: int
    peak_at: int
    active_assignment_keys: tuple[str, ...]


@dataclass(frozen=True)
class ResourceAwareReport:
    selected: tuple[tuple[str, RouteCandidate], ...]
    total_cost: int
    search_steps: int
    capacity_prunes: int
    bound_prunes: int
    optimality_scope: str
    resource_peaks: tuple[ResourcePeak, ...]
    policy_id: str
    time_profile: str

    @property
    def signature(self) -> tuple[tuple[str, str, tuple[str, ...]], ...]:
        return tuple((demand_id, candidate.candidate_id, candidate.edge_ids)
                     for demand_id, candidate in self.selected)


def _validate_inputs(demands: Sequence[DemandCandidates],
                     evidence: Sequence[CapacityEvidence], policy: SearchPolicy
                     ) -> tuple[dict[str, CapacityEvidence], tuple[DemandCandidates, ...]]:
    if (not isinstance(policy.policy_id, str) or not policy.policy_id.strip()
            or not isinstance(policy.time_profile, str) or not policy.time_profile.strip()):
        raise SearchError("invalid policy identity or time profile")
    if any(type(value) is not int for value in (
        policy.evaluation_time, policy.max_observation_age,
        policy.allowed_future_skew, policy.max_search_steps,
    )) or policy.evaluation_time < 0 or policy.max_observation_age < 0 \
       or policy.allowed_future_skew < 0 or policy.max_search_steps <= 0:
        raise SearchError("invalid policy time or search limits")
    if not demands:
        raise SearchError("empty demand batch")

    ordered_demands = tuple(sorted(demands, key=lambda item: item.demand_id))
    if len({d.demand_id for d in ordered_demands}) != len(ordered_demands):
        raise SearchError("duplicate demand identity")

    evidence_by_id: dict[str, CapacityEvidence] = {}
    evidence_by_resource: dict[PhysicalResourceKey, CapacityEvidence] = {}
    for item in evidence:
        if (not isinstance(item.resource, PhysicalResourceKey)
                or not all(isinstance(value, str) and value.strip() for value in
                           (item.evidence_id, item.resource.kind, item.resource.resource_id,
                            item.unit, item.time_profile))):
            raise SearchError("incomplete capacity evidence identity")
        if item.evidence_id in evidence_by_id:
            raise SearchError("duplicate evidence ID")
        if any(type(value) is not int for value in (
            item.capacity, item.valid_from, item.valid_until,
            item.observed_at, item.revision,
        )) or item.capacity <= 0 or item.revision <= 0 or item.valid_from < 0 \
           or item.valid_from >= item.valid_until or item.observed_at < 0:
            raise SearchError("invalid capacity, revision, or validity interval")
        if not isinstance(item.status, EvidenceStatus) or item.status is not EvidenceStatus.CURRENT:
            raise SearchError("capacity evidence is not current")
        if item.time_profile != policy.time_profile:
            raise SearchError("capacity evidence time-profile mismatch")
        if item.observed_at > policy.evaluation_time + policy.allowed_future_skew:
            raise SearchError("capacity evidence observation is in the future")
        if policy.evaluation_time - item.observed_at > policy.max_observation_age:
            raise SearchError("capacity evidence is stale at evaluation")
        prior = evidence_by_resource.get(item.resource)
        if prior is not None and prior != item:
            # v0.1 freezes exactly one evidence revision per physical resource
            # for one search. Version transitions are a separate reconciliation.
            raise SearchError("multiple capacity evidence records for one resource")
        evidence_by_id[item.evidence_id] = item
        evidence_by_resource[item.resource] = item

    uses_by_leg: dict[tuple[str, str], ResourceUse] = {}
    referenced_evidence: set[str] = set()
    for demand in ordered_demands:
        if (not isinstance(demand.demand_id, str) or not demand.demand_id.strip()
                or not isinstance(demand.unit, str) or not demand.unit.strip()
                or type(demand.quantity) is not int or demand.quantity <= 0
                or demand.quantity > (1 << 64) - 1):
            raise SearchError("invalid demand identity, quantity, or unit")
        if not demand.candidates:
            raise SearchError(f"demand {demand.demand_id} has no route candidates")
        if demand.exhaustive_domain_id is not None and (
            not isinstance(demand.exhaustive_domain_id, str) or not demand.exhaustive_domain_id.strip()
        ):
            raise SearchError("empty or invalid exhaustive search-domain ID")
        ids: set[str] = set()
        route_signatures: set[tuple[str, ...]] = set()
        for candidate in demand.candidates:
            if (not isinstance(candidate.candidate_id, str) or not candidate.candidate_id.strip()
                    or type(candidate.cost_per_unit) is not int or candidate.cost_per_unit < 0
                    or candidate.cost_per_unit > (1 << 64) - 1):
                raise SearchError("invalid candidate ID or negative/non-integer cost")
            if not isinstance(candidate.edge_ids, tuple) or any(
                not isinstance(edge, str) or not edge.strip() for edge in candidate.edge_ids
            ):
                raise SearchError("route edge IDs must be a tuple of non-empty strings")
            if candidate.candidate_id in ids:
                raise SearchError(f"duplicate candidate ID for {demand.demand_id}")
            ids.add(candidate.candidate_id)
            if candidate.edge_ids in route_signatures:
                raise SearchError(f"duplicate route signature for {demand.demand_id}")
            route_signatures.add(candidate.edge_ids)
            edge_set = set(candidate.edge_ids)
            use_edge_set = {use.graph_edge_id for use in candidate.resource_uses}
            if len(use_edge_set) != len(candidate.resource_uses):
                raise SearchError("duplicate physical-resource binding within route")
            if len(candidate.edge_ids) != len(edge_set):
                raise SearchError("candidate route repeats a graph-edge ID")
            if edge_set != use_edge_set:
                raise SearchError(f"candidate {candidate.candidate_id} lacks exact one-to-one edge bindings")
            if not isinstance(candidate.resource_uses, tuple):
                raise SearchError("candidate resource-use bindings must be a tuple")
            for use in candidate.resource_uses:
                if (not isinstance(use.graph_edge_id, str) or not use.graph_edge_id.strip()
                        or not isinstance(use.resource, PhysicalResourceKey)
                        or not isinstance(use.resource.kind, str) or not use.resource.kind.strip()
                        or not isinstance(use.resource.resource_id, str) or not use.resource.resource_id.strip()
                        or not isinstance(use.evidence_id, str) or not use.evidence_id.strip()
                        or not isinstance(use.unit, str) or not use.unit.strip()
                        or not isinstance(use.time_profile, str) or not use.time_profile.strip()):
                    raise SearchError("incomplete resource-use identity")
                if (type(use.quantity) is not int or type(use.start) is not int or type(use.end) is not int
                        or use.quantity <= 0 or use.quantity > (1 << 64) - 1
                        or use.start < 0 or use.end <= use.start):
                    raise SearchError("invalid resource-use quantity or operation window")
                if use.quantity != demand.quantity or use.unit != demand.unit:
                    raise SearchError("resource-use quantity/unit differs from demand")
                if use.start < policy.evaluation_time:
                    raise SearchError("operation window is already started")
                if use.time_profile != policy.time_profile:
                    raise SearchError("operation window time-profile mismatch")
                item = evidence_by_id.get(use.evidence_id)
                if item is None:
                    raise SearchError(f"unknown evidence ID {use.evidence_id}")
                if item.resource != use.resource or item.unit != use.unit:
                    raise SearchError("physical-resource or unit binding mismatch")
                if use.start < item.valid_from or use.end > item.valid_until:
                    raise SearchError("capacity evidence does not cover full operation window")
                if max(0, use.start - item.observed_at) > policy.max_observation_age:
                    raise SearchError("capacity evidence will be stale by operation start")
                key = (demand.demand_id, use.graph_edge_id)
                previous = uses_by_leg.get(key)
                if previous is not None and previous != use:
                    raise SearchError("one demand/edge leg has conflicting resource bindings")
                uses_by_leg[key] = use
                referenced_evidence.add(use.evidence_id)
    if referenced_evidence != set(evidence_by_id):
        raise SearchError("capacity evidence list has unreferenced records")
    return evidence_by_id, ordered_demands


def _peak_for_resource(uses: Sequence[tuple[str, ResourceUse]],
                       evidence: CapacityEvidence) -> ResourcePeak:
    # Independent event-sweep oracle: end events precede starts at equal times
    # via delta aggregation, implementing half-open [start, end) windows.
    events: dict[int, list[tuple[int, str]]] = {}
    for assignment_key, use in uses:
        events.setdefault(use.start, []).append((use.quantity, assignment_key))
        events.setdefault(use.end, []).append((-use.quantity, assignment_key))
    active: set[str] = set()
    current = 0
    peak = 0
    peak_at = 0
    peak_ids: tuple[str, ...] = ()
    for tick in sorted(events):
        # Apply all ends before starts at this timestamp.
        for delta, assignment_key in sorted(events[tick], key=lambda pair: (pair[0] >= 0, pair[1])):
            if delta < 0:
                current += delta
                active.discard(assignment_key)
        for delta, assignment_key in sorted(events[tick], key=lambda pair: (pair[0] <= 0, pair[1])):
            if delta > 0:
                current += delta
                if current > (1 << 64) - 1:
                    raise SearchError("concurrent capacity arithmetic overflow")
                active.add(assignment_key)
        if current < 0:
            raise SearchError("resource event-sweep invariant violated")
        if current > peak:
            peak, peak_at, peak_ids = current, tick, tuple(sorted(active))
    return ResourcePeak(evidence.resource, evidence.evidence_id, evidence.capacity,
                        evidence.unit, peak, peak_at, peak_ids)


def assess_resource_capacity(uses: Sequence[tuple[str, ResourceUse]],
                             evidence_by_id: Mapping[str, CapacityEvidence]) -> tuple[ResourcePeak, ...]:
    grouped: dict[PhysicalResourceKey, list[tuple[str, ResourceUse]]] = {}
    evidence_by_resource: dict[PhysicalResourceKey, CapacityEvidence] = {}
    for assignment_key, use in uses:
        evidence = evidence_by_id[use.evidence_id]
        grouped.setdefault(use.resource, []).append((assignment_key, use))
        evidence_by_resource[use.resource] = evidence
    peaks = []
    for resource in sorted(grouped):
        peak = _peak_for_resource(grouped[resource], evidence_by_resource[resource])
        if peak.peak_quantity > peak.capacity:
            raise NoFeasiblePlan(
                f"physical resource {resource.resource_id} overcommitted: "
                f"{peak.peak_quantity}>{peak.capacity} {peak.unit}"
            )
        peaks.append(peak)
    return tuple(peaks)


def solve_resource_aware(demands: Sequence[DemandCandidates],
                         evidence: Sequence[CapacityEvidence],
                         policy: SearchPolicy) -> ResourceAwareReport:
    """Find the least-cost feasible assignment during search, not post-selection.

    Exhaustive over each declared route pool. Uses a branch-and-bound lower bound
    from the cheapest remaining candidate; no objective aggregation is hidden
    inside resource scoring. The best report is returned only when the search
    finishes within the declared step budget.
    """
    evidence_by_id, ordered = _validate_inputs(demands, evidence, policy)
    route_costs: dict[tuple[str, str], int] = {}
    ordered_candidates: dict[str, tuple[RouteCandidate, ...]] = {}
    for demand in ordered:
        scored = []
        for candidate in demand.candidates:
            cost = candidate.cost_per_unit * demand.quantity
            if cost > (1 << 64) - 1:
                raise SearchError("candidate objective arithmetic overflow")
            route_costs[(demand.demand_id, candidate.candidate_id)] = cost
            scored.append(candidate)
        ordered_candidates[demand.demand_id] = tuple(sorted(
            scored, key=lambda c: (route_costs[(demand.demand_id, c.candidate_id)],
                                   c.candidate_id, c.edge_ids)
        ))

    minimum_remaining = [0] * (len(ordered) + 1)
    for index in range(len(ordered) - 1, -1, -1):
        demand = ordered[index]
        minimum_remaining[index] = minimum_remaining[index + 1] + min(
            route_costs[(demand.demand_id, c.candidate_id)] for c in ordered_candidates[demand.demand_id]
        )
        if minimum_remaining[index] > (1 << 64) - 1:
            raise SearchError("lower-bound objective arithmetic overflow")

    search_steps = 0
    capacity_prunes = 0
    bound_prunes = 0
    best_cost: int | None = None
    best_signature = None
    best_selection: tuple[tuple[str, RouteCandidate], ...] | None = None
    best_peaks: tuple[ResourcePeak, ...] | None = None

    chosen: list[tuple[str, RouteCandidate]] = []
    active_uses: list[tuple[str, ResourceUse]] = []

    def visit(index: int, partial_cost: int) -> None:
        nonlocal search_steps, capacity_prunes, bound_prunes
        nonlocal best_cost, best_signature, best_selection, best_peaks
        search_steps += 1
        if search_steps > policy.max_search_steps:
            raise SearchBudgetExceeded(
                f"resource-aware candidate search exceeded {policy.max_search_steps} steps"
            )
        if best_cost is not None and partial_cost + minimum_remaining[index] > best_cost:
            bound_prunes += 1
            return
        if index == len(ordered):
            peaks = assess_resource_capacity(active_uses, evidence_by_id)
            signature = tuple((d, c.candidate_id, c.edge_ids) for d, c in chosen)
            if (best_cost is None or partial_cost < best_cost
                    or (partial_cost == best_cost and signature < best_signature)):
                best_cost = partial_cost
                best_signature = signature
                best_selection = tuple(chosen)
                best_peaks = peaks
            return

        demand = ordered[index]
        for candidate in ordered_candidates[demand.demand_id]:
            search_steps += 1
            if search_steps > policy.max_search_steps:
                raise SearchBudgetExceeded(
                    f"resource-aware candidate search exceeded {policy.max_search_steps} steps"
                )
            next_cost = partial_cost + route_costs[(demand.demand_id, candidate.candidate_id)]
            if next_cost > (1 << 64) - 1:
                raise SearchError("partial objective arithmetic overflow")
            lower_bound = next_cost + minimum_remaining[index + 1]
            if lower_bound > (1 << 64) - 1:
                raise SearchError("branch lower-bound arithmetic overflow")
            if lower_bound > (best_cost if best_cost is not None else (1 << 64) - 1):
                bound_prunes += 1
                continue
            start = len(active_uses)
            active_uses.extend(
                (f"{demand.demand_id}/{use.graph_edge_id}", use)
                for use in candidate.resource_uses
            )
            try:
                assess_resource_capacity(active_uses, evidence_by_id)
            except NoFeasiblePlan:
                capacity_prunes += 1
                del active_uses[start:]
                continue
            chosen.append((demand.demand_id, candidate))
            visit(index + 1, next_cost)
            chosen.pop()
            del active_uses[start:]

    visit(0, 0)
    if best_selection is None or best_cost is None or best_peaks is None:
        raise NoFeasiblePlan("no route combination satisfies all physical-resource windows")

    exhaustive_asserted = all(d.exhaustive_domain_id is not None for d in ordered)
    return ResourceAwareReport(
        selected=best_selection,
        total_cost=best_cost,
        search_steps=search_steps,
        capacity_prunes=capacity_prunes,
        bound_prunes=bound_prunes,
        optimality_scope=("exact_over_caller_asserted_domains" if exhaustive_asserted
                          else "exact_over_supplied_candidate_pools"),
        resource_peaks=best_peaks,
        policy_id=policy.policy_id,
        time_profile=policy.time_profile,
    )


def brute_force_oracle(demands: Sequence[DemandCandidates],
                       evidence: Sequence[CapacityEvidence],
                       policy: SearchPolicy) -> tuple[int, tuple[tuple[str, str, tuple[str, ...]], ...]]:
    """Deliberately simple independent product enumerator for tiny fixtures.

    It does not call the search routine, branch-and-bound logic, or the production
    event accounting function. It tests every complete combination and samples
    each distinct time interval to calculate peak use directly.
    """
    evidence_by_id, ordered = _validate_inputs(demands, evidence, policy)
    best: tuple[int, tuple[tuple[str, str, tuple[str, ...]], ...]] | None = None
    for combination in product(*(d.candidates for d in ordered)):
        total = 0
        selected_uses: dict[PhysicalResourceKey, list[tuple[str, ResourceUse]]] = {}
        signature = []
        for demand, candidate in zip(ordered, combination):
            total += demand.quantity * candidate.cost_per_unit
            if total > (1 << 64) - 1:
                raise SearchError("oracle objective arithmetic overflow")
            signature.append((demand.demand_id, candidate.candidate_id, candidate.edge_ids))
            for use in candidate.resource_uses:
                selected_uses.setdefault(use.resource, []).append(
                    (f"{demand.demand_id}/{use.graph_edge_id}", use)
                )
        feasible = True
        for resource, items in selected_uses.items():
            capacity = evidence_by_id[items[0][1].evidence_id].capacity
            endpoints = sorted({point for _key, use in items for point in (use.start, use.end)})
            for point in endpoints[:-1]:
                concurrent = sum(use.quantity for _key, use in items if use.start <= point < use.end)
                if concurrent > capacity:
                    feasible = False
                    break
            if not feasible:
                break
        if not feasible:
            continue
        candidate_result = (total, tuple(signature))
        if best is None or candidate_result < best:
            best = candidate_result
    if best is None:
        raise NoFeasiblePlan("oracle found no feasible combination")
    return best
