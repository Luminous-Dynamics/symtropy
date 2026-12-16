// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Effects-disabled passenger walking-access and pickup-stop benchmark.
//!
//! v0.1 is an exact, bounded location-allocation reference over the supplied
//! pedestrian graph and pickup-stop candidates. It computes route-based access
//! (never Euclidean buffers), requires explicit access evidence, and reports
//! service/coverage by declared area and access requirement. It is not a live
//! DRT scheduler, demand predictor, accessibility certification, or dispatch
//! controller. Candidate and source completeness are not inferred.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::fmt;

const MAX_EXACT_SUBSETS: usize = 4_096;

/// Walking requirement for an aggregate demand cohort. This is an operational
/// access contract, not an inferred personal characteristic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PassengerAccessRequirement {
    GeneralWalking,
    StepFree,
}

/// Evidence status for one pedestrian edge or pickup boarding interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PassengerAccessEvidence {
    /// A route/interface has been checked for ordinary pedestrian access.
    VerifiedGeneralAccess,
    /// A route/interface has been checked for step-free access.
    VerifiedStepFree,
    /// Evidence establishes that the route/interface is not accessible.
    KnownInaccessible,
    /// Accessibility is missing, stale, disputed or otherwise unqualified.
    Unknown,
}

impl PassengerAccessEvidence {
    fn supports(self, requirement: PassengerAccessRequirement) -> bool {
        match requirement {
            PassengerAccessRequirement::GeneralWalking => {
                matches!(self, Self::VerifiedGeneralAccess | Self::VerifiedStepFree)
            }
            PassengerAccessRequirement::StepFree => self == Self::VerifiedStepFree,
        }
    }
}

/// One directed pedestrian-network edge. Reverse travel requires a separate
/// edge so stairs, crossings, one-way paths and barriers can be represented.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PedestrianAccessEdge {
    pub edge_id: String,
    pub from_node_id: String,
    pub to_node_id: String,
    pub distance_metres: u64,
    pub walk_seconds: u64,
    pub evidence: PassengerAccessEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PedestrianAccessNetwork {
    pub node_ids: Vec<String>,
    pub edges: Vec<PedestrianAccessEdge>,
}

/// One aggregate origin cohort. Quantity is a count of trips/people for this
/// scenario window, not a person-level location record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerAccessDemand {
    pub demand_id: String,
    pub service_area_id: String,
    pub origin_node_id: String,
    pub quantity: u64,
    pub requirement: PassengerAccessRequirement,
    pub max_walk_seconds: u64,
}

/// Candidate pickup/stop location. The cost uses the currency's minor units
/// supplied with the planning request; it is not annualized unless the caller
/// has normalized all candidate costs to the same declared horizon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerPickupStopCandidate {
    pub stop_id: String,
    pub node_id: String,
    pub boarding_evidence: PassengerAccessEvidence,
    pub fixed_cost_minor_units: u64,
}

/// Explicit resource bounds for exact small-instance enumeration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassengerAccessSearchLimits {
    pub max_selected_stops: usize,
    pub max_evaluated_subsets: usize,
}

impl Default for PassengerAccessSearchLimits {
    fn default() -> Self {
        Self {
            max_selected_stops: 4,
            max_evaluated_subsets: 1_024,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerAccessPlanInput {
    pub currency_code: String,
    pub network: PedestrianAccessNetwork,
    pub demands: Vec<PassengerAccessDemand>,
    pub candidate_stops: Vec<PassengerPickupStopCandidate>,
    pub limits: PassengerAccessSearchLimits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassengerAccessUnservedReason {
    NoEligiblePickupStop,
    NoVerifiedAccessiblePath,
    OutsideDeclaredAccessThreshold,
    PickupNotSelectedUnderStopBudget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerAccessAssignment {
    pub demand_id: String,
    pub service_area_id: String,
    pub requirement: PassengerAccessRequirement,
    pub quantity: u64,
    pub stop_id: Option<String>,
    pub walk_seconds: Option<u64>,
    pub walk_distance_metres: Option<u64>,
    pub pedestrian_edge_ids: Vec<String>,
    pub unserved_reason: Option<PassengerAccessUnservedReason>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerAccessAreaMetrics {
    pub service_area_id: String,
    pub requirement: PassengerAccessRequirement,
    pub demand_units: u64,
    pub served_units: u64,
    pub unserved_units: u64,
    /// Sum of (trip quantity * walking seconds), not average walking time.
    pub passenger_walk_seconds: u64,
    pub maximum_walk_seconds: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerAccessMetrics {
    pub demand_units: u64,
    pub served_units: u64,
    pub unserved_units: u64,
    /// Sum of (trip quantity * walking seconds), not average walking time.
    pub passenger_walk_seconds: u64,
    pub maximum_walk_seconds: u64,
    pub fixed_cost_minor_units: u64,
    pub selected_stop_count: usize,
    /// Disaggregated outcomes prevent a good city-wide total from hiding an
    /// area or access-requirement cohort with poor/zero service.
    pub area_metrics: Vec<PassengerAccessAreaMetrics>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerAccessPlan {
    pub selected_stops: Vec<PassengerPickupStopCandidate>,
    pub assignments: Vec<PassengerAccessAssignment>,
    pub metrics: PassengerAccessMetrics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassengerAccessOptimalityScope {
    /// Exact enumeration over the caller-supplied stop candidates and access
    /// graph only. This says nothing about whether the source set is complete.
    ExactOverSuppliedPickupCandidatesAndAccessGraph,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassengerAccessReport {
    pub schema_id: String,
    pub currency_code: String,
    pub optimality_scope: PassengerAccessOptimalityScope,
    pub evaluated_subsets: usize,
    /// Sorted deterministically by selected stop IDs.
    pub pareto_plans: Vec<PassengerAccessPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassengerAccessError {
    InvalidCurrencyCode,
    EmptyDemandSet,
    InvalidSearchLimits,
    SearchBudgetAboveHardLimit {
        requested: usize,
        maximum: usize,
    },
    TooManyCandidateStops {
        limit: usize,
    },
    InvalidIdentity(&'static str),
    DuplicateIdentity {
        kind: &'static str,
        id: String,
    },
    UnknownNode {
        kind: &'static str,
        id: String,
    },
    InvalidAccessEdge {
        edge_id: String,
        reason: &'static str,
    },
    InvalidDemand {
        demand_id: String,
        reason: &'static str,
    },
    SearchBudgetExceeded {
        limit: usize,
    },
    ArithmeticOverflow,
}

impl fmt::Display for PassengerAccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCurrencyCode => {
                f.write_str("currency code must be three uppercase ASCII letters")
            }
            Self::EmptyDemandSet => f.write_str("passenger access demand set is empty"),
            Self::InvalidSearchLimits => {
                f.write_str("passenger access search limits must be positive")
            }
            Self::SearchBudgetAboveHardLimit { requested, maximum } => write!(
                f,
                "requested exact subset budget {requested} exceeds hard maximum {maximum}"
            ),
            Self::TooManyCandidateStops { limit } => {
                write!(
                    f,
                    "pickup-stop candidate count exceeds the {limit}-stop reference limit"
                )
            }
            Self::InvalidIdentity(field) => write!(f, "{field} is empty"),
            Self::DuplicateIdentity { kind, id } => {
                write!(f, "duplicate {kind} identity {id}")
            }
            Self::UnknownNode { kind, id } => {
                write!(f, "{kind} references unknown pedestrian node {id}")
            }
            Self::InvalidAccessEdge { edge_id, reason } => {
                write!(f, "pedestrian access edge {edge_id} is invalid: {reason}")
            }
            Self::InvalidDemand { demand_id, reason } => {
                write!(
                    f,
                    "passenger access demand {demand_id} is invalid: {reason}"
                )
            }
            Self::SearchBudgetExceeded { limit } => {
                write!(
                    f,
                    "exact stop-set enumeration exceeded its {limit}-subset budget"
                )
            }
            Self::ArithmeticOverflow => f.write_str("passenger access arithmetic overflowed"),
        }
    }
}

impl std::error::Error for PassengerAccessError {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AccessPath {
    walk_seconds: u64,
    distance_metres: u64,
    edge_ids: Vec<String>,
}

type DemandPathIndex = BTreeMap<String, BTreeMap<String, AccessPath>>;
type AccessHeapEntry = Reverse<(u64, Vec<String>, String, u64)>;
type AreaKey = (String, PassengerAccessRequirement);

fn validate_input(input: &PassengerAccessPlanInput) -> Result<(), PassengerAccessError> {
    if input.currency_code.len() != 3
        || !input
            .currency_code
            .bytes()
            .all(|byte| byte.is_ascii_uppercase())
    {
        return Err(PassengerAccessError::InvalidCurrencyCode);
    }
    if input.demands.is_empty() {
        return Err(PassengerAccessError::EmptyDemandSet);
    }
    if input.limits.max_evaluated_subsets == 0 {
        return Err(PassengerAccessError::InvalidSearchLimits);
    }
    if input.limits.max_evaluated_subsets > MAX_EXACT_SUBSETS {
        return Err(PassengerAccessError::SearchBudgetAboveHardLimit {
            requested: input.limits.max_evaluated_subsets,
            maximum: MAX_EXACT_SUBSETS,
        });
    }
    if input.candidate_stops.len() > 64 {
        return Err(PassengerAccessError::TooManyCandidateStops { limit: 64 });
    }

    let mut nodes = BTreeSet::new();
    for node_id in &input.network.node_ids {
        if node_id.trim().is_empty() {
            return Err(PassengerAccessError::InvalidIdentity("pedestrian node ID"));
        }
        if !nodes.insert(node_id.clone()) {
            return Err(PassengerAccessError::DuplicateIdentity {
                kind: "pedestrian node",
                id: node_id.clone(),
            });
        }
    }

    let mut edge_ids = BTreeSet::new();
    for edge in &input.network.edges {
        if edge.edge_id.trim().is_empty() {
            return Err(PassengerAccessError::InvalidIdentity("pedestrian edge ID"));
        }
        if !edge_ids.insert(edge.edge_id.clone()) {
            return Err(PassengerAccessError::DuplicateIdentity {
                kind: "pedestrian edge",
                id: edge.edge_id.clone(),
            });
        }
        if !nodes.contains(&edge.from_node_id) {
            return Err(PassengerAccessError::UnknownNode {
                kind: "pedestrian edge origin",
                id: edge.from_node_id.clone(),
            });
        }
        if !nodes.contains(&edge.to_node_id) {
            return Err(PassengerAccessError::UnknownNode {
                kind: "pedestrian edge destination",
                id: edge.to_node_id.clone(),
            });
        }
        if edge.from_node_id == edge.to_node_id {
            return Err(PassengerAccessError::InvalidAccessEdge {
                edge_id: edge.edge_id.clone(),
                reason: "self-loop is not a valid pedestrian segment",
            });
        }
        if edge.distance_metres == 0 || edge.walk_seconds == 0 {
            return Err(PassengerAccessError::InvalidAccessEdge {
                edge_id: edge.edge_id.clone(),
                reason: "distance and walk time must be positive",
            });
        }
    }

    let mut demand_ids = BTreeSet::new();
    for demand in &input.demands {
        if demand.demand_id.trim().is_empty()
            || demand.service_area_id.trim().is_empty()
            || demand.origin_node_id.trim().is_empty()
        {
            return Err(PassengerAccessError::InvalidDemand {
                demand_id: demand.demand_id.clone(),
                reason: "demand, service-area and origin identities are required",
            });
        }
        if !demand_ids.insert(demand.demand_id.clone()) {
            return Err(PassengerAccessError::DuplicateIdentity {
                kind: "passenger demand",
                id: demand.demand_id.clone(),
            });
        }
        if !nodes.contains(&demand.origin_node_id) {
            return Err(PassengerAccessError::UnknownNode {
                kind: "passenger demand origin",
                id: demand.origin_node_id.clone(),
            });
        }
        if demand.quantity == 0 {
            return Err(PassengerAccessError::InvalidDemand {
                demand_id: demand.demand_id.clone(),
                reason: "demand quantity must be positive",
            });
        }
    }

    let mut stop_ids = BTreeSet::new();
    for stop in &input.candidate_stops {
        if stop.stop_id.trim().is_empty() {
            return Err(PassengerAccessError::InvalidIdentity("pickup stop ID"));
        }
        if !stop_ids.insert(stop.stop_id.clone()) {
            return Err(PassengerAccessError::DuplicateIdentity {
                kind: "pickup stop",
                id: stop.stop_id.clone(),
            });
        }
        if !nodes.contains(&stop.node_id) {
            return Err(PassengerAccessError::UnknownNode {
                kind: "pickup stop",
                id: stop.node_id.clone(),
            });
        }
    }
    Ok(())
}

fn evidence_supports(
    evidence: PassengerAccessEvidence,
    requirement: PassengerAccessRequirement,
) -> bool {
    evidence.supports(requirement)
}

fn shortest_access_paths(
    network: &PedestrianAccessNetwork,
    origin: &str,
    requirement: PassengerAccessRequirement,
) -> Result<BTreeMap<String, AccessPath>, PassengerAccessError> {
    let mut outgoing: BTreeMap<String, Vec<&PedestrianAccessEdge>> = BTreeMap::new();
    for edge in &network.edges {
        if evidence_supports(edge.evidence, requirement) {
            outgoing
                .entry(edge.from_node_id.clone())
                .or_default()
                .push(edge);
        }
    }
    for edges in outgoing.values_mut() {
        edges.sort_by(|left, right| left.edge_id.cmp(&right.edge_id));
    }

    // Heap order is deterministic: minimum walk time, then lexicographic edge
    // sequence, then destination node. This defines stable equal-cost path ties.
    let mut heap: BinaryHeap<AccessHeapEntry> = BinaryHeap::new();
    let mut best = BTreeMap::new();
    best.insert(
        origin.to_owned(),
        AccessPath {
            walk_seconds: 0,
            distance_metres: 0,
            edge_ids: Vec::new(),
        },
    );
    heap.push(Reverse((0, Vec::new(), origin.to_owned(), 0)));

    while let Some(Reverse((walk_seconds, edge_ids, node_id, distance_metres))) = heap.pop() {
        let is_current = best.get(&node_id).is_some_and(|path: &AccessPath| {
            path.walk_seconds == walk_seconds
                && path.distance_metres == distance_metres
                && path.edge_ids == edge_ids
        });
        if !is_current {
            continue;
        }
        let Some(edges) = outgoing.get(&node_id) else {
            continue;
        };
        for edge in edges {
            let next_seconds = walk_seconds
                .checked_add(edge.walk_seconds)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            let next_distance = distance_metres
                .checked_add(edge.distance_metres)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            let mut next_ids = edge_ids.clone();
            next_ids.push(edge.edge_id.clone());
            let replace = best
                .get(&edge.to_node_id)
                .is_none_or(|previous: &AccessPath| {
                    next_seconds < previous.walk_seconds
                        || (next_seconds == previous.walk_seconds && next_ids < previous.edge_ids)
                });
            if replace {
                best.insert(
                    edge.to_node_id.clone(),
                    AccessPath {
                        walk_seconds: next_seconds,
                        distance_metres: next_distance,
                        edge_ids: next_ids.clone(),
                    },
                );
                heap.push(Reverse((
                    next_seconds,
                    next_ids,
                    edge.to_node_id.clone(),
                    next_distance,
                )));
            }
        }
    }
    Ok(best)
}

fn precompute_demand_paths(
    network: &PedestrianAccessNetwork,
    demands: &[PassengerAccessDemand],
) -> Result<DemandPathIndex, PassengerAccessError> {
    let mut result = BTreeMap::new();
    for demand in demands {
        let paths = shortest_access_paths(network, &demand.origin_node_id, demand.requirement)?;
        result.insert(demand.demand_id.clone(), paths);
    }
    Ok(result)
}

fn unserved_reason(
    demand: &PassengerAccessDemand,
    stops: &[PassengerPickupStopCandidate],
    paths: &BTreeMap<String, AccessPath>,
) -> PassengerAccessUnservedReason {
    let eligible = stops
        .iter()
        .filter(|stop| evidence_supports(stop.boarding_evidence, demand.requirement))
        .collect::<Vec<_>>();
    if eligible.is_empty() {
        return PassengerAccessUnservedReason::NoEligiblePickupStop;
    }
    let reachable = eligible
        .iter()
        .filter_map(|stop| paths.get(&stop.node_id))
        .collect::<Vec<_>>();
    if reachable.is_empty() {
        return PassengerAccessUnservedReason::NoVerifiedAccessiblePath;
    }
    if reachable
        .iter()
        .all(|path| path.walk_seconds > demand.max_walk_seconds)
    {
        return PassengerAccessUnservedReason::OutsideDeclaredAccessThreshold;
    }
    PassengerAccessUnservedReason::PickupNotSelectedUnderStopBudget
}

fn evaluate_selected_stops(
    demands: &[PassengerAccessDemand],
    all_stops: &[PassengerPickupStopCandidate],
    selected_indices: &[usize],
    paths_by_demand: &DemandPathIndex,
) -> Result<PassengerAccessPlan, PassengerAccessError> {
    let selected_stops = selected_indices
        .iter()
        .map(|index| all_stops[*index].clone())
        .collect::<Vec<_>>();
    let mut assignments = Vec::with_capacity(demands.len());
    let mut area_metrics: BTreeMap<AreaKey, PassengerAccessAreaMetrics> = BTreeMap::new();
    let mut overall_demand = 0_u64;
    let mut overall_served = 0_u64;
    let mut overall_walk_seconds = 0_u64;
    let mut overall_max_walk = 0_u64;
    let mut facility_cost = 0_u64;

    for stop in &selected_stops {
        facility_cost = facility_cost
            .checked_add(stop.fixed_cost_minor_units)
            .ok_or(PassengerAccessError::ArithmeticOverflow)?;
    }

    for demand in demands {
        let paths = paths_by_demand
            .get(&demand.demand_id)
            .ok_or(PassengerAccessError::ArithmeticOverflow)?;
        let mut best_assignment: Option<(&PassengerPickupStopCandidate, &AccessPath)> = None;
        for stop in &selected_stops {
            if !evidence_supports(stop.boarding_evidence, demand.requirement) {
                continue;
            }
            let Some(path) = paths.get(&stop.node_id) else {
                continue;
            };
            if path.walk_seconds > demand.max_walk_seconds {
                continue;
            }
            let replace = best_assignment.is_none_or(|(current_stop, current_path)| {
                path.walk_seconds < current_path.walk_seconds
                    || (path.walk_seconds == current_path.walk_seconds
                        && stop.stop_id < current_stop.stop_id)
            });
            if replace {
                best_assignment = Some((stop, path));
            }
        }

        let area_key = (demand.service_area_id.clone(), demand.requirement);
        let area = area_metrics
            .entry(area_key)
            .or_insert(PassengerAccessAreaMetrics {
                service_area_id: demand.service_area_id.clone(),
                requirement: demand.requirement,
                demand_units: 0,
                served_units: 0,
                unserved_units: 0,
                passenger_walk_seconds: 0,
                maximum_walk_seconds: 0,
            });

        overall_demand = overall_demand
            .checked_add(demand.quantity)
            .ok_or(PassengerAccessError::ArithmeticOverflow)?;
        area.demand_units = area
            .demand_units
            .checked_add(demand.quantity)
            .ok_or(PassengerAccessError::ArithmeticOverflow)?;

        if let Some((stop, path)) = best_assignment {
            let passenger_walk = demand
                .quantity
                .checked_mul(path.walk_seconds)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            overall_served = overall_served
                .checked_add(demand.quantity)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            overall_walk_seconds = overall_walk_seconds
                .checked_add(passenger_walk)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            overall_max_walk = overall_max_walk.max(path.walk_seconds);
            area.served_units = area
                .served_units
                .checked_add(demand.quantity)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            area.passenger_walk_seconds = area
                .passenger_walk_seconds
                .checked_add(passenger_walk)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            area.maximum_walk_seconds = area.maximum_walk_seconds.max(path.walk_seconds);
            assignments.push(PassengerAccessAssignment {
                demand_id: demand.demand_id.clone(),
                service_area_id: demand.service_area_id.clone(),
                requirement: demand.requirement,
                quantity: demand.quantity,
                stop_id: Some(stop.stop_id.clone()),
                walk_seconds: Some(path.walk_seconds),
                walk_distance_metres: Some(path.distance_metres),
                pedestrian_edge_ids: path.edge_ids.clone(),
                unserved_reason: None,
            });
        } else {
            area.unserved_units = area
                .unserved_units
                .checked_add(demand.quantity)
                .ok_or(PassengerAccessError::ArithmeticOverflow)?;
            let reason = unserved_reason(demand, all_stops, paths);
            assignments.push(PassengerAccessAssignment {
                demand_id: demand.demand_id.clone(),
                service_area_id: demand.service_area_id.clone(),
                requirement: demand.requirement,
                quantity: demand.quantity,
                stop_id: None,
                walk_seconds: None,
                walk_distance_metres: None,
                pedestrian_edge_ids: Vec::new(),
                unserved_reason: Some(reason),
            });
        }
    }

    assignments.sort_by(|left, right| left.demand_id.cmp(&right.demand_id));
    let unserved = overall_demand
        .checked_sub(overall_served)
        .ok_or(PassengerAccessError::ArithmeticOverflow)?;
    let area_metrics = area_metrics.into_values().collect::<Vec<_>>();
    Ok(PassengerAccessPlan {
        selected_stops,
        assignments,
        metrics: PassengerAccessMetrics {
            demand_units: overall_demand,
            served_units: overall_served,
            unserved_units: unserved,
            passenger_walk_seconds: overall_walk_seconds,
            maximum_walk_seconds: overall_max_walk,
            fixed_cost_minor_units: facility_cost,
            selected_stop_count: selected_indices.len(),
            area_metrics,
        },
    })
}

fn area_metrics_no_worse(
    left: &[PassengerAccessAreaMetrics],
    right: &[PassengerAccessAreaMetrics],
) -> Option<(bool, bool)> {
    if left.len() != right.len() {
        return None;
    }
    let mut no_worse = true;
    let mut strictly_better = false;
    for (a, b) in left.iter().zip(right) {
        if a.service_area_id != b.service_area_id || a.requirement != b.requirement {
            return None;
        }
        if a.served_units < b.served_units
            || a.passenger_walk_seconds > b.passenger_walk_seconds
            || a.maximum_walk_seconds > b.maximum_walk_seconds
        {
            no_worse = false;
            break;
        }
        strictly_better |= a.served_units > b.served_units
            || a.passenger_walk_seconds < b.passenger_walk_seconds
            || a.maximum_walk_seconds < b.maximum_walk_seconds;
    }
    Some((no_worse, strictly_better))
}

fn dominates(left: &PassengerAccessPlan, right: &PassengerAccessPlan) -> bool {
    if left.metrics.served_units < right.metrics.served_units
        || left.metrics.passenger_walk_seconds > right.metrics.passenger_walk_seconds
        || left.metrics.maximum_walk_seconds > right.metrics.maximum_walk_seconds
        || left.metrics.fixed_cost_minor_units > right.metrics.fixed_cost_minor_units
        || left.metrics.selected_stop_count > right.metrics.selected_stop_count
    {
        return false;
    }
    let Some((areas_no_worse, areas_strictly_better)) =
        area_metrics_no_worse(&left.metrics.area_metrics, &right.metrics.area_metrics)
    else {
        return false;
    };
    areas_no_worse
        && (areas_strictly_better
            || left.metrics.served_units > right.metrics.served_units
            || left.metrics.passenger_walk_seconds < right.metrics.passenger_walk_seconds
            || left.metrics.maximum_walk_seconds < right.metrics.maximum_walk_seconds
            || left.metrics.fixed_cost_minor_units < right.metrics.fixed_cost_minor_units
            || left.metrics.selected_stop_count < right.metrics.selected_stop_count)
}

struct EnumerationContext<'a> {
    demands: &'a [PassengerAccessDemand],
    stops: &'a [PassengerPickupStopCandidate],
    paths_by_demand: &'a DemandPathIndex,
    limits: PassengerAccessSearchLimits,
    evaluated: usize,
    plans: Vec<PassengerAccessPlan>,
}

impl EnumerationContext<'_> {
    fn visit(
        &mut self,
        next_stop_index: usize,
        selected_indices: &mut Vec<usize>,
    ) -> Result<(), PassengerAccessError> {
        if self.evaluated >= self.limits.max_evaluated_subsets {
            return Err(PassengerAccessError::SearchBudgetExceeded {
                limit: self.limits.max_evaluated_subsets,
            });
        }
        self.evaluated += 1;
        self.plans.push(evaluate_selected_stops(
            self.demands,
            self.stops,
            selected_indices,
            self.paths_by_demand,
        )?);

        if selected_indices.len() >= self.limits.max_selected_stops {
            return Ok(());
        }
        for index in next_stop_index..self.stops.len() {
            selected_indices.push(index);
            self.visit(index + 1, selected_indices)?;
            selected_indices.pop();
        }
        Ok(())
    }
}

/// Evaluate all stop subsets up to the declared limit and return the
/// nondominated plans. This is an exact reference for small candidate sets,
/// not a large-city optimizer. Budget exhaustion returns no partial report.
pub fn plan_passenger_access(
    mut input: PassengerAccessPlanInput,
) -> Result<PassengerAccessReport, PassengerAccessError> {
    validate_input(&input)?;
    input
        .demands
        .sort_by(|left, right| left.demand_id.cmp(&right.demand_id));
    input
        .candidate_stops
        .sort_by(|left, right| left.stop_id.cmp(&right.stop_id));
    input.network.node_ids.sort();
    input
        .network
        .edges
        .sort_by(|left, right| left.edge_id.cmp(&right.edge_id));

    let demands = input.demands;
    let stops = input.candidate_stops;
    let paths_by_demand = precompute_demand_paths(&input.network, &demands)?;
    let limits = PassengerAccessSearchLimits {
        max_selected_stops: input.limits.max_selected_stops.min(stops.len()),
        max_evaluated_subsets: input.limits.max_evaluated_subsets,
    };
    let mut context = EnumerationContext {
        demands: &demands,
        stops: &stops,
        paths_by_demand: &paths_by_demand,
        limits,
        evaluated: 0,
        plans: Vec::new(),
    };
    context.visit(0, &mut Vec::new())?;

    let plans = context.plans;
    let pareto_plans = plans
        .iter()
        .enumerate()
        .filter(|(index, plan)| {
            !plans
                .iter()
                .enumerate()
                .any(|(other_index, other)| other_index != *index && dominates(other, plan))
        })
        .map(|(_, plan)| plan.clone())
        .collect::<Vec<_>>();
    Ok(PassengerAccessReport {
        schema_id: "symtropy/passenger-access-plan/v0.1".to_owned(),
        currency_code: input.currency_code,
        optimality_scope:
            PassengerAccessOptimalityScope::ExactOverSuppliedPickupCandidatesAndAccessGraph,
        evaluated_subsets: context.evaluated,
        pareto_plans,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(id: &str, from: &str, to: &str, seconds: u64) -> PedestrianAccessEdge {
        PedestrianAccessEdge {
            edge_id: id.to_owned(),
            from_node_id: from.to_owned(),
            to_node_id: to.to_owned(),
            distance_metres: seconds * 2,
            walk_seconds: seconds,
            evidence: PassengerAccessEvidence::VerifiedStepFree,
        }
    }

    fn stop(id: &str, node: &str, cost: u64) -> PassengerPickupStopCandidate {
        PassengerPickupStopCandidate {
            stop_id: id.to_owned(),
            node_id: node.to_owned(),
            boarding_evidence: PassengerAccessEvidence::VerifiedStepFree,
            fixed_cost_minor_units: cost,
        }
    }

    fn demand(
        id: &str,
        area: &str,
        origin: &str,
        quantity: u64,
        requirement: PassengerAccessRequirement,
        max_walk_seconds: u64,
    ) -> PassengerAccessDemand {
        PassengerAccessDemand {
            demand_id: id.to_owned(),
            service_area_id: area.to_owned(),
            origin_node_id: origin.to_owned(),
            quantity,
            requirement,
            max_walk_seconds,
        }
    }

    fn base_input() -> PassengerAccessPlanInput {
        PassengerAccessPlanInput {
            currency_code: "ZAR".to_owned(),
            network: PedestrianAccessNetwork {
                node_ids: vec![
                    "north".to_owned(),
                    "south".to_owned(),
                    "stop-a".to_owned(),
                    "stop-b".to_owned(),
                ],
                edges: vec![
                    edge("n-a", "north", "stop-a", 30),
                    edge("n-b", "north", "stop-b", 200),
                    edge("s-a", "south", "stop-a", 200),
                    edge("s-b", "south", "stop-b", 30),
                ],
            },
            demands: vec![
                demand(
                    "north-demand",
                    "north-zone",
                    "north",
                    10,
                    PassengerAccessRequirement::StepFree,
                    60,
                ),
                demand(
                    "south-demand",
                    "south-zone",
                    "south",
                    20,
                    PassengerAccessRequirement::GeneralWalking,
                    60,
                ),
            ],
            candidate_stops: vec![stop("stop-a", "stop-a", 40), stop("stop-b", "stop-b", 50)],
            limits: PassengerAccessSearchLimits {
                max_selected_stops: 2,
                max_evaluated_subsets: 16,
            },
        }
    }

    #[test]
    fn enumerates_small_pickup_sets_and_preserves_area_specific_pareto_choices() {
        let report = plan_passenger_access(base_input()).unwrap();
        assert_eq!(report.evaluated_subsets, 4);
        assert_eq!(report.pareto_plans.len(), 4);
        let by_stops = report
            .pareto_plans
            .iter()
            .map(|plan| {
                (
                    plan.selected_stops
                        .iter()
                        .map(|stop| stop.stop_id.as_str())
                        .collect::<Vec<_>>(),
                    &plan.metrics,
                )
            })
            .collect::<BTreeMap<_, _>>();
        assert_eq!(by_stops[&Vec::<&str>::new()].served_units, 0);
        assert_eq!(by_stops[&vec!["stop-a"]].served_units, 10);
        assert_eq!(by_stops[&vec!["stop-b"]].served_units, 20);
        assert_eq!(by_stops[&vec!["stop-a", "stop-b"]].served_units, 30);
        let both = by_stops[&vec!["stop-a", "stop-b"]];
        assert_eq!(both.unserved_units, 0);
        assert_eq!(both.passenger_walk_seconds, 900);
        assert_eq!(both.fixed_cost_minor_units, 90);
        assert_eq!(both.area_metrics.len(), 2);
    }

    #[test]
    fn step_free_demand_does_not_use_general_only_edges_or_unknown_stops() {
        let mut input = base_input();
        input.network.edges = vec![PedestrianAccessEdge {
            edge_id: "general-only".to_owned(),
            from_node_id: "north".to_owned(),
            to_node_id: "stop-a".to_owned(),
            distance_metres: 100,
            walk_seconds: 30,
            evidence: PassengerAccessEvidence::VerifiedGeneralAccess,
        }];
        input.candidate_stops = vec![PassengerPickupStopCandidate {
            stop_id: "unverified-stop".to_owned(),
            node_id: "stop-a".to_owned(),
            boarding_evidence: PassengerAccessEvidence::Unknown,
            fixed_cost_minor_units: 10,
        }];
        input.demands = vec![demand(
            "stepfree",
            "north-zone",
            "north",
            1,
            PassengerAccessRequirement::StepFree,
            60,
        )];
        let report = plan_passenger_access(input).unwrap();
        let assignment = &report.pareto_plans[0].assignments[0];
        assert_eq!(
            assignment.unserved_reason,
            Some(PassengerAccessUnservedReason::NoEligiblePickupStop)
        );
        assert_eq!(assignment.stop_id, None);
    }

    #[test]
    fn unknown_access_edges_are_not_interpreted_as_zero_cost_or_accessible() {
        let mut input = base_input();
        input.network.edges[0].evidence = PassengerAccessEvidence::Unknown;
        input.candidate_stops = vec![stop("only", "stop-a", 10)];
        input.demands = vec![demand(
            "north-demand",
            "north-zone",
            "north",
            1,
            PassengerAccessRequirement::GeneralWalking,
            60,
        )];
        let report = plan_passenger_access(input).unwrap();
        assert_eq!(
            report.pareto_plans[0].assignments[0].unserved_reason,
            Some(PassengerAccessUnservedReason::NoVerifiedAccessiblePath)
        );
    }

    #[test]
    fn access_threshold_and_nonselected_stop_reasons_are_distinct() {
        let mut input = base_input();
        input.limits.max_selected_stops = 1;
        // Only stop-a is a candidate in this control, so the south cohort has
        // no eligible pickup within its 60-second access threshold.
        input.candidate_stops.truncate(1);
        let report = plan_passenger_access(input).unwrap();
        let stop_a_plan = report
            .pareto_plans
            .iter()
            .find(|plan| {
                plan.selected_stops
                    .iter()
                    .any(|stop| stop.stop_id == "stop-a")
            })
            .unwrap();
        assert_eq!(
            stop_a_plan.assignments[1].unserved_reason,
            Some(PassengerAccessUnservedReason::OutsideDeclaredAccessThreshold)
        );

        // In this second control, stop-b is reachable within the 100-second
        // threshold but is not selected under the one-stop budget; stop-a is
        // outside that threshold.
        let mut input = base_input();
        input.limits.max_selected_stops = 1;
        input.demands[1].max_walk_seconds = 100;
        let report = plan_passenger_access(input).unwrap();
        let stop_a_plan = report
            .pareto_plans
            .iter()
            .find(|plan| {
                plan.selected_stops
                    .iter()
                    .any(|stop| stop.stop_id == "stop-a")
            })
            .unwrap();
        assert_eq!(
            stop_a_plan.assignments[1].unserved_reason,
            Some(PassengerAccessUnservedReason::PickupNotSelectedUnderStopBudget)
        );
    }

    #[test]
    fn input_order_permutations_produce_identical_report() {
        let mut input = base_input();
        let expected = plan_passenger_access(input.clone()).unwrap();
        input.network.edges.reverse();
        input.network.node_ids.reverse();
        input.demands.reverse();
        input.candidate_stops.reverse();
        let actual = plan_passenger_access(input).unwrap();
        assert_eq!(actual, expected);
    }

    #[test]
    fn search_budget_exhaustion_returns_no_partial_plan() {
        let mut input = base_input();
        input.limits.max_evaluated_subsets = 2;
        assert_eq!(
            plan_passenger_access(input),
            Err(PassengerAccessError::SearchBudgetExceeded { limit: 2 })
        );
    }

    #[test]
    fn person_seconds_overflow_is_rejected() {
        let mut input = base_input();
        input.demands = vec![demand(
            "overflow",
            "north-zone",
            "north",
            u64::MAX,
            PassengerAccessRequirement::StepFree,
            60,
        )];
        input.candidate_stops = vec![stop("near", "stop-a", 0)];
        assert_eq!(
            plan_passenger_access(input),
            Err(PassengerAccessError::ArithmeticOverflow)
        );
    }

    #[test]
    fn route_based_shortest_access_matches_independent_path_enumeration() {
        let network = PedestrianAccessNetwork {
            node_ids: vec!["origin".to_owned(), "mid".to_owned(), "pickup".to_owned()],
            edges: vec![
                edge("z-direct", "origin", "pickup", 30),
                edge("a-first", "origin", "mid", 8),
                edge("b-second", "mid", "pickup", 5),
            ],
        };
        let actual =
            shortest_access_paths(&network, "origin", PassengerAccessRequirement::StepFree)
                .unwrap();
        let pickup = actual.get("pickup").unwrap();
        // Independent hand-enumeration of the two simple paths:
        // z-direct = 30 seconds; a-first + b-second = 13 seconds.
        assert_eq!(pickup.walk_seconds, 13);
        assert_eq!(pickup.distance_metres, 26);
        assert_eq!(
            pickup.edge_ids,
            vec!["a-first".to_owned(), "b-second".to_owned()]
        );
    }

    #[test]
    fn exact_enumeration_rejects_a_user_supplied_unbounded_budget() {
        let mut input = base_input();
        input.limits.max_evaluated_subsets = MAX_EXACT_SUBSETS + 1;
        assert_eq!(
            plan_passenger_access(input),
            Err(PassengerAccessError::SearchBudgetAboveHardLimit {
                requested: MAX_EXACT_SUBSETS + 1,
                maximum: MAX_EXACT_SUBSETS,
            })
        );
    }

    #[test]
    fn duplicate_stop_identity_is_rejected() {
        let mut input = base_input();
        input.candidate_stops.push(input.candidate_stops[0].clone());
        assert!(matches!(
            plan_passenger_access(input),
            Err(PassengerAccessError::DuplicateIdentity {
                kind: "pickup stop",
                ..
            })
        ));
    }
}
