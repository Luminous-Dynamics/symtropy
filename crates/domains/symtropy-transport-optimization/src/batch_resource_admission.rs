// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Post-selection qualification of a verified batch against physical-resource
//! operation windows and optional period-total capacity quotas.
//!
//! This module composes existing validators. It does not replace the batch
//! optimizer, the schedule-aware capacity validator, or the period-quota
//! validator. It is an admission gate for a *proposed plan*: when a selected
//! batch fails physical-resource accounting, this module rejects that plan and
//! does not silently re-optimize it.
//!
//! Every selected (demand, graph-edge) leg must have one explicit binding to a
//! physical resource identity, capacity evidence record, operation window, and
//! quantity unit. Two different graph-edge IDs may bind to the same
//! (resource-kind, resource-ID); the schedule-aware validator then accounts for
//! their overlapping use together. Optional period quotas are separately
//! accounted for by exact quota IDs and must contain the whole operation window.
//!
//! This is not a reservation, booking, dispatch, or physical-truth assertion.
//! A successful result is bounded by the exact network, demand/candidate pools,
//! source evidence, graph-edge-to-resource crosswalks, policies, and time
//! profiles supplied by the caller. Issuer authentication and the truth of the
//! crosswalk/evidence remain outside this pure validator.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::{
    BatchAllocationLimits, BatchObjective, BatchOptimalityScope, BatchReportVerificationError,
    DemandRouteCandidates, Network, PeriodCapacityError, PeriodCapacityPolicyV1,
    PeriodCapacityQuotaV1, PeriodCapacityReportV1, PeriodCapacityUseV1, QuantityUnit,
    ScheduledCapacityAssignmentV1, ScheduledCapacityEvidenceV1, ScheduledCapacityPlanError,
    ScheduledCapacityPolicyV1, ScheduledCapacityReportV1, SharedCapacityBatchReport,
    validate_period_capacity_plan, validate_scheduled_capacity_plan,
    verify_shared_capacity_batch_report,
};

/// One explicit binding for one selected route leg.
///
/// `demand_id` + `graph_edge_id` identifies the selected leg. The nested
/// scheduled assignment identifies its owner-reported physical resource,
/// capacity evidence, quantity, unit, and half-open operation window. A period
/// quota is optional because not every resource contract is a period-total
/// quota; when present it must be an exact quota ID for the same physical
/// resource and must contain the whole operation window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchPhysicalResourceBindingV1 {
    pub demand_id: String,
    pub graph_edge_id: String,
    pub scheduled_assignment: ScheduledCapacityAssignmentV1,
    pub period_quota_id: Option<String>,
}

/// Input to the pure post-selection resource admission gate.
pub struct BatchPhysicalResourcePlanInput<'a> {
    pub network: &'a Network,
    pub candidate_sets: &'a [DemandRouteCandidates],
    pub objective: BatchObjective,
    pub search_limits: BatchAllocationLimits,
    pub batch_report: &'a SharedCapacityBatchReport,
    pub bindings: &'a [BatchPhysicalResourceBindingV1],
    pub schedule_evidence: &'a [ScheduledCapacityEvidenceV1],
    pub evaluation_time_epoch_seconds: u64,
    pub schedule_policy: &'a ScheduledCapacityPolicyV1,
    /// Supply only period quotas referenced by bindings. Quota units are total
    /// quantity in a half-open period, not concurrent occupancy or a rate.
    pub period_quotas: &'a [PeriodCapacityQuotaV1],
    /// Required exactly when at least one binding references a period quota.
    pub period_policy: Option<&'a PeriodCapacityPolicyV1>,
}

/// A deterministic read-only crosswalk receipt for one selected graph leg.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchPhysicalResourceBindingReceiptV1 {
    pub demand_id: String,
    pub graph_edge_id: String,
    pub scheduled_assignment_id: String,
    pub evidence_id: String,
    pub resource_kind: super::CargoTransferCapacityResourceKind,
    pub resource_id: String,
    pub capacity_units: u64,
    pub capacity_unit: QuantityUnit,
    pub operation_window: super::OperationWindowV1,
    pub period_quota_id: Option<String>,
}

/// Successful validation of the batch proposal and its resource-accounting
/// evidence. The reports remain proposals; no resource is consumed or reserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchPhysicalResourcePlanReportV1 {
    pub objective: BatchObjective,
    pub optimality_scope: BatchOptimalityScope,
    pub search_steps: usize,
    pub binding_receipts: Vec<BatchPhysicalResourceBindingReceiptV1>,
    pub scheduled_capacity: ScheduledCapacityReportV1,
    pub period_capacity: Option<PeriodCapacityReportV1>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchPhysicalResourceAdmissionError {
    BatchReport(BatchReportVerificationError),
    InvalidInput(&'static str),
    MissingBinding {
        demand_id: String,
        graph_edge_id: String,
    },
    UnreferencedBinding {
        demand_id: String,
        graph_edge_id: String,
    },
    DuplicateBinding {
        demand_id: String,
        graph_edge_id: String,
    },
    QuantityOrUnitMismatch {
        demand_id: String,
        graph_edge_id: String,
    },
    UnknownPeriodQuota(String),
    PeriodQuotaResourceMismatch(String),
    PeriodQuotaWindowNotCovered(String),
    UnreferencedPeriodQuota(String),
    PeriodPolicyRequired,
    PeriodPolicyWithoutUses,
    PeriodTimeProfileMismatch,
    ScheduledCapacity(ScheduledCapacityPlanError),
    PeriodCapacity(PeriodCapacityError),
}

impl fmt::Display for BatchPhysicalResourceAdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BatchReport(error) => write!(f, "batch report verification failed: {error}"),
            Self::InvalidInput(reason) => {
                write!(f, "resource admission input is invalid: {reason}")
            }
            Self::MissingBinding {
                demand_id,
                graph_edge_id,
            } => write!(
                f,
                "selected route leg {demand_id}/{graph_edge_id} has no physical-resource binding"
            ),
            Self::UnreferencedBinding {
                demand_id,
                graph_edge_id,
            } => write!(
                f,
                "physical-resource binding {demand_id}/{graph_edge_id} is not a selected route leg"
            ),
            Self::DuplicateBinding {
                demand_id,
                graph_edge_id,
            } => write!(
                f,
                "selected route leg {demand_id}/{graph_edge_id} has duplicate physical-resource bindings"
            ),
            Self::QuantityOrUnitMismatch {
                demand_id,
                graph_edge_id,
            } => write!(
                f,
                "physical-resource binding {demand_id}/{graph_edge_id} does not use the demand's exact quantity and unit"
            ),
            Self::UnknownPeriodQuota(id) => write!(f, "period quota {id} is not supplied"),
            Self::PeriodQuotaResourceMismatch(id) => write!(
                f,
                "period quota {id} does not match the scheduled physical resource and unit"
            ),
            Self::PeriodQuotaWindowNotCovered(id) => write!(
                f,
                "period quota {id} does not contain the full operation window"
            ),
            Self::UnreferencedPeriodQuota(id) => {
                write!(
                    f,
                    "period quota {id} is not referenced by a selected route leg"
                )
            }
            Self::PeriodPolicyRequired => {
                write!(
                    f,
                    "a period-capacity policy is required when a binding references a quota"
                )
            }
            Self::PeriodPolicyWithoutUses => {
                write!(
                    f,
                    "a period-capacity policy was supplied without any quota use"
                )
            }
            Self::PeriodTimeProfileMismatch => {
                write!(
                    f,
                    "schedule and period-quota policies use different time profiles"
                )
            }
            Self::ScheduledCapacity(error) => {
                write!(f, "scheduled physical-resource capacity failed: {error}")
            }
            Self::PeriodCapacity(error) => {
                write!(f, "period-total capacity failed: {error}")
            }
        }
    }
}

impl std::error::Error for BatchPhysicalResourceAdmissionError {}

/// Verify a selected static batch, then qualify every selected graph-edge leg
/// against source-backed physical-resource windows and any exact period quotas.
///
/// Important sequencing:
/// 1. Independently verify the batch report against its exact network/candidates.
/// 2. Require a one-to-one mapping for every selected (demand, graph-edge) leg.
/// 3. Call the existing schedule-aware validator for physical-resource aliasing,
///    operation-window overlap, evidence freshness and validity.
/// 4. Optionally call the existing period-quota validator for total use within
///    explicitly supplied periods.
///
/// This function does not search alternate routes after a resource rejection.
/// The optimizer remains exact only over its supplied candidate pools and
/// static graph-edge limits; a separate resource-aware search integration is a
/// future step. No authority, reservation or dispatch state is created.
pub fn validate_batch_physical_resource_plan(
    input: BatchPhysicalResourcePlanInput<'_>,
) -> Result<BatchPhysicalResourcePlanReportV1, BatchPhysicalResourceAdmissionError> {
    verify_shared_capacity_batch_report(
        input.network,
        input.candidate_sets,
        input.objective,
        input.search_limits,
        input.batch_report,
    )
    .map_err(BatchPhysicalResourceAdmissionError::BatchReport)?;

    let demands_by_id = input
        .candidate_sets
        .iter()
        .map(|candidate_set| (candidate_set.demand.id.as_str(), candidate_set))
        .collect::<BTreeMap<_, _>>();

    // Build the exact set of selected route legs from the independently
    // verified batch. The route edge is still a graph identifier; no physical
    // resource identity is inferred from that string.
    let mut expected_legs = BTreeMap::new();
    for selected in &input.batch_report.assignments {
        let candidate_set = demands_by_id.get(selected.demand_id.as_str()).ok_or(
            BatchPhysicalResourceAdmissionError::InvalidInput(
                "verified assignment has no declared demand",
            ),
        )?;
        for graph_edge_id in &selected.route.edge_ids {
            let key = (selected.demand_id.clone(), graph_edge_id.clone());
            if expected_legs
                .insert(
                    key,
                    (candidate_set.demand.quantity, candidate_set.demand.unit),
                )
                .is_some()
            {
                return Err(BatchPhysicalResourceAdmissionError::InvalidInput(
                    "verified route repeats a demand/edge leg identity",
                ));
            }
        }
    }

    let mut seen_legs = BTreeSet::new();
    let mut schedule_assignments = Vec::with_capacity(input.bindings.len());
    let mut period_quota_ids = BTreeSet::new();
    let mut period_uses = Vec::new();
    let mut binding_receipts = Vec::with_capacity(input.bindings.len());

    for binding in input.bindings {
        let key = (binding.demand_id.clone(), binding.graph_edge_id.clone());
        let Some((demand_quantity, demand_unit)) = expected_legs.get(&key).copied() else {
            return Err(BatchPhysicalResourceAdmissionError::UnreferencedBinding {
                demand_id: binding.demand_id.clone(),
                graph_edge_id: binding.graph_edge_id.clone(),
            });
        };
        if !seen_legs.insert(key.clone()) {
            return Err(BatchPhysicalResourceAdmissionError::DuplicateBinding {
                demand_id: binding.demand_id.clone(),
                graph_edge_id: binding.graph_edge_id.clone(),
            });
        }

        let assignment = &binding.scheduled_assignment;
        if assignment.capacity_units != demand_quantity || assignment.capacity_unit != demand_unit {
            return Err(
                BatchPhysicalResourceAdmissionError::QuantityOrUnitMismatch {
                    demand_id: binding.demand_id.clone(),
                    graph_edge_id: binding.graph_edge_id.clone(),
                },
            );
        }
        schedule_assignments.push(assignment.clone());

        if let Some(quota_id) = &binding.period_quota_id {
            if quota_id.trim().is_empty() {
                return Err(BatchPhysicalResourceAdmissionError::InvalidInput(
                    "period quota identity is blank",
                ));
            }
            period_quota_ids.insert(quota_id.clone());
            period_uses.push(PeriodCapacityUseV1 {
                allocation_id: assignment.assignment_id.clone(),
                quota_id: quota_id.clone(),
                capacity_units_used: demand_quantity,
                capacity_unit: demand_unit,
            });
        }

        binding_receipts.push(BatchPhysicalResourceBindingReceiptV1 {
            demand_id: binding.demand_id.clone(),
            graph_edge_id: binding.graph_edge_id.clone(),
            scheduled_assignment_id: assignment.assignment_id.clone(),
            evidence_id: assignment.evidence_id.clone(),
            resource_kind: assignment.resource_kind,
            resource_id: assignment.resource_id.clone(),
            capacity_units: assignment.capacity_units,
            capacity_unit: assignment.capacity_unit,
            operation_window: assignment.window.clone(),
            period_quota_id: binding.period_quota_id.clone(),
        });
    }

    for (demand_id, graph_edge_id) in expected_legs.keys() {
        if !seen_legs.contains(&(demand_id.clone(), graph_edge_id.clone())) {
            return Err(BatchPhysicalResourceAdmissionError::MissingBinding {
                demand_id: demand_id.clone(),
                graph_edge_id: graph_edge_id.clone(),
            });
        }
    }

    // The schedule validator is the single owner of time-window/freshness and
    // alias-aware concurrent capacity semantics.
    let scheduled_capacity = validate_scheduled_capacity_plan(
        &schedule_assignments,
        input.schedule_evidence,
        input.evaluation_time_epoch_seconds,
        input.schedule_policy,
    )
    .map_err(BatchPhysicalResourceAdmissionError::ScheduledCapacity)?;

    let period_capacity = if period_quota_ids.is_empty() {
        if !input.period_quotas.is_empty() {
            return Err(
                BatchPhysicalResourceAdmissionError::UnreferencedPeriodQuota(
                    input.period_quotas[0].evidence.budget_id.clone(),
                ),
            );
        }
        if input.period_policy.is_some() {
            return Err(BatchPhysicalResourceAdmissionError::PeriodPolicyWithoutUses);
        }
        None
    } else {
        let period_policy = input
            .period_policy
            .ok_or(BatchPhysicalResourceAdmissionError::PeriodPolicyRequired)?;
        if period_policy.expected_time_profile_id != input.schedule_policy.expected_time_profile_id
        {
            return Err(BatchPhysicalResourceAdmissionError::PeriodTimeProfileMismatch);
        }

        let quotas_by_id = input
            .period_quotas
            .iter()
            .map(|quota| (quota.evidence.budget_id.as_str(), quota))
            .collect::<BTreeMap<_, _>>();
        if quotas_by_id.len() != input.period_quotas.len() {
            return Err(BatchPhysicalResourceAdmissionError::InvalidInput(
                "period quota IDs are duplicated",
            ));
        }
        for quota_id in &period_quota_ids {
            if !quotas_by_id.contains_key(quota_id.as_str()) {
                return Err(BatchPhysicalResourceAdmissionError::UnknownPeriodQuota(
                    quota_id.clone(),
                ));
            }
        }
        for quota in input.period_quotas {
            let quota_id = &quota.evidence.budget_id;
            if !period_quota_ids.contains(quota_id) {
                return Err(
                    BatchPhysicalResourceAdmissionError::UnreferencedPeriodQuota(quota_id.clone()),
                );
            }
        }

        for binding in input.bindings {
            let Some(quota_id) = &binding.period_quota_id else {
                continue;
            };
            let quota = quotas_by_id.get(quota_id.as_str()).ok_or_else(|| {
                BatchPhysicalResourceAdmissionError::UnknownPeriodQuota(quota_id.clone())
            })?;
            let assignment = &binding.scheduled_assignment;
            if quota.evidence.resource_kind != assignment.resource_kind
                || quota.evidence.resource_id != assignment.resource_id
                || quota.evidence.capacity_unit != assignment.capacity_unit
                || quota.evidence.time_profile_id != assignment.window.time_profile_id
            {
                return Err(
                    BatchPhysicalResourceAdmissionError::PeriodQuotaResourceMismatch(
                        quota_id.clone(),
                    ),
                );
            }
            if quota.period_start_epoch_seconds > assignment.window.planned_start_epoch_seconds
                || assignment.window.planned_end_epoch_seconds > quota.period_end_epoch_seconds
            {
                return Err(
                    BatchPhysicalResourceAdmissionError::PeriodQuotaWindowNotCovered(
                        quota_id.clone(),
                    ),
                );
            }
        }

        Some(
            validate_period_capacity_plan(
                &period_uses,
                input.period_quotas,
                input.evaluation_time_epoch_seconds,
                period_policy,
            )
            .map_err(BatchPhysicalResourceAdmissionError::PeriodCapacity)?,
        )
    };

    binding_receipts.sort_by(|left, right| {
        (&left.demand_id, &left.graph_edge_id).cmp(&(&right.demand_id, &right.graph_edge_id))
    });

    Ok(BatchPhysicalResourcePlanReportV1 {
        objective: input.batch_report.objective,
        optimality_scope: input.batch_report.optimality_scope,
        search_steps: input.batch_report.search_steps,
        binding_receipts,
        scheduled_capacity,
        period_capacity,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CandidatePoolCompleteness, Demand, Edge, EdgeMetrics, Mode, Route, RouteMetrics,
        select_shared_capacity_batch,
    };

    const TIME_PROFILE: &str = "utc-unix-v1";

    struct Fixture {
        network: Network,
        candidates: Vec<DemandRouteCandidates>,
        report: SharedCapacityBatchReport,
        limits: BatchAllocationLimits,
        schedule_policy: ScheduledCapacityPolicyV1,
        period_policy: PeriodCapacityPolicyV1,
    }

    fn fixture() -> Fixture {
        let mut network = Network::new(["A", "B"], "ZAR").unwrap();
        network.add_edge(Edge::movement(
            "edge-a",
            "A",
            "B",
            Mode::Rail,
            10,
            QuantityUnit::Tonnes,
            EdgeMetrics::default(),
        ));
        network.add_edge(Edge::movement(
            "edge-b",
            "A",
            "B",
            Mode::Rail,
            10,
            QuantityUnit::Tonnes,
            EdgeMetrics::default(),
        ));
        let demand = |id: &str| Demand {
            id: id.to_owned(),
            origin: "A".to_owned(),
            destination: "B".to_owned(),
            quantity: 3,
            unit: QuantityUnit::Tonnes,
            max_elapsed_seconds: None,
            max_transfers: None,
        };
        let route = |edge: &str| Route {
            edge_ids: vec![edge.to_owned()],
            transfer_count: 0,
            metrics_per_unit: RouteMetrics::default(),
        };
        let candidates = vec![
            DemandRouteCandidates {
                demand: demand("d1"),
                routes: vec![route("edge-a")],
                completeness: CandidatePoolCompleteness::Unknown,
            },
            DemandRouteCandidates {
                demand: demand("d2"),
                routes: vec![route("edge-b")],
                completeness: CandidatePoolCompleteness::Unknown,
            },
        ];
        let limits = BatchAllocationLimits {
            max_search_steps: 100,
        };
        let report = select_shared_capacity_batch(
            &network,
            &candidates,
            BatchObjective::OperatorCostMinorUnits,
            limits,
        )
        .unwrap();
        Fixture {
            network,
            candidates,
            report,
            limits,
            schedule_policy: schedule_policy(),
            period_policy: period_policy(),
        }
    }

    fn schedule_policy() -> ScheduledCapacityPolicyV1 {
        ScheduledCapacityPolicyV1 {
            policy_id: "physical-resource-policy-v1".to_owned(),
            expected_time_profile_id: TIME_PROFILE.to_owned(),
            max_observation_age_seconds: 200,
            allowed_future_clock_skew_seconds: 2,
        }
    }

    fn period_policy() -> PeriodCapacityPolicyV1 {
        PeriodCapacityPolicyV1 {
            policy_id: "daily-period-quota-policy-v1".to_owned(),
            expected_time_profile_id: TIME_PROFILE.to_owned(),
            max_observation_age_seconds: 200,
            allowed_future_clock_skew_seconds: 2,
        }
    }

    fn evidence(id: &str, resource: &str, capacity: u64) -> ScheduledCapacityEvidenceV1 {
        ScheduledCapacityEvidenceV1 {
            budget_id: id.to_owned(),
            resource_kind: crate::CargoTransferCapacityResourceKind::TransferEdge,
            resource_id: resource.to_owned(),
            terminal_id: None,
            capacity_scope_id: "source-scope-alpha".to_owned(),
            capacity_units: capacity,
            capacity_unit: QuantityUnit::Tonnes,
            authority_id: "infrastructure-owner".to_owned(),
            authority_profile_id: "rail-owner-profile-v1".to_owned(),
            source_record_id: format!("source-{id}"),
            source_schema_profile_id: "capacity-snapshot-v1".to_owned(),
            source_record_digest: format!("sha256:{id}"),
            revision: 1,
            supersedes_revision: None,
            source_event_time_epoch_seconds: Some(99),
            capacity_observed_at_epoch_seconds: Some(100),
            repository_recorded_at_epoch_seconds: Some(101),
            valid_from_epoch_seconds: Some(150),
            valid_until_epoch_seconds: Some(1_000),
            time_profile_id: TIME_PROFILE.to_owned(),
            status: crate::CargoTransferCapacityEvidenceStatus::ReportedCurrent,
        }
    }

    struct BindingSpec<'a> {
        demand_id: &'a str,
        edge_id: &'a str,
        assignment_id: &'a str,
        evidence_id: &'a str,
        resource: &'a str,
        units: u64,
        start: u64,
        end: u64,
        period_quota_id: Option<&'a str>,
    }

    fn binding(spec: BindingSpec<'_>) -> BatchPhysicalResourceBindingV1 {
        BatchPhysicalResourceBindingV1 {
            demand_id: spec.demand_id.to_owned(),
            graph_edge_id: spec.edge_id.to_owned(),
            scheduled_assignment: ScheduledCapacityAssignmentV1 {
                assignment_id: spec.assignment_id.to_owned(),
                evidence_id: spec.evidence_id.to_owned(),
                resource_kind: crate::CargoTransferCapacityResourceKind::TransferEdge,
                resource_id: spec.resource.to_owned(),
                capacity_scope_id: "source-scope-alpha".to_owned(),
                capacity_units: spec.units,
                capacity_unit: QuantityUnit::Tonnes,
                terminal_id: None,
                window: super::super::OperationWindowV1 {
                    time_profile_id: TIME_PROFILE.to_owned(),
                    planned_start_epoch_seconds: spec.start,
                    planned_end_epoch_seconds: spec.end,
                },
            },
            period_quota_id: spec.period_quota_id.map(str::to_owned),
        }
    }

    fn quota(id: &str, resource: &str, capacity: u64) -> PeriodCapacityQuotaV1 {
        PeriodCapacityQuotaV1 {
            evidence: evidence(id, resource, capacity),
            period_start_epoch_seconds: 150,
            period_end_epoch_seconds: 500,
        }
    }

    fn input<'a>(
        f: &'a Fixture,
        bindings: &'a [BatchPhysicalResourceBindingV1],
        schedule_evidence: &'a [ScheduledCapacityEvidenceV1],
        period_quotas: &'a [PeriodCapacityQuotaV1],
        period_policy: Option<&'a PeriodCapacityPolicyV1>,
    ) -> BatchPhysicalResourcePlanInput<'a> {
        BatchPhysicalResourcePlanInput {
            network: &f.network,
            candidate_sets: &f.candidates,
            objective: BatchObjective::OperatorCostMinorUnits,
            search_limits: f.limits,
            batch_report: &f.report,
            bindings,
            schedule_evidence,
            evaluation_time_epoch_seconds: 120,
            schedule_policy: &f.schedule_policy,
            period_quotas,
            period_policy,
        }
    }

    fn two_bindings(
        first_window: (u64, u64),
        second_window: (u64, u64),
        units: u64,
        period_quota_id: Option<&str>,
    ) -> Vec<BatchPhysicalResourceBindingV1> {
        vec![
            binding(BindingSpec {
                demand_id: "d1",
                edge_id: "edge-a",
                assignment_id: "assignment-a",
                evidence_id: "schedule-evidence",
                resource: "physical-rail-section-7",
                units,
                start: first_window.0,
                end: first_window.1,
                period_quota_id,
            }),
            binding(BindingSpec {
                demand_id: "d2",
                edge_id: "edge-b",
                assignment_id: "assignment-b",
                evidence_id: "schedule-evidence",
                resource: "physical-rail-section-7",
                units,
                start: second_window.0,
                end: second_window.1,
                period_quota_id,
            }),
        ]
    }

    #[test]
    fn aliases_across_graph_edges_cannot_double_spend_overlapping_physical_resource() {
        let f = fixture();
        let bindings = two_bindings((200, 300), (200, 300), 3, None);
        let evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 5)];
        assert_eq!(
            validate_batch_physical_resource_plan(input(&f, &bindings, &evidence, &[], None)),
            Err(BatchPhysicalResourceAdmissionError::ScheduledCapacity(
                ScheduledCapacityPlanError::CapacityExceeded
            ))
        );
    }

    #[test]
    fn adjacent_half_open_windows_can_reuse_physical_resource_capacity() {
        let f = fixture();
        let bindings = two_bindings((200, 300), (300, 400), 3, None);
        let evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 3)];
        let report =
            validate_batch_physical_resource_plan(input(&f, &bindings, &evidence, &[], None))
                .unwrap();
        assert_eq!(report.binding_receipts.len(), 2);
        assert_eq!(report.scheduled_capacity.resources.len(), 1);
        assert_eq!(
            report.scheduled_capacity.resources[0].maximum_concurrent_units,
            3
        );
        assert!(report.period_capacity.is_none());
    }

    #[test]
    fn period_quota_accounts_for_aliases_across_distinct_graph_edges() {
        let f = fixture();
        let bindings = two_bindings((200, 300), (300, 400), 3, Some("daily-rail-quota"));
        let schedule_evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 10)];
        let quotas = vec![quota("daily-rail-quota", "physical-rail-section-7", 5)];
        assert_eq!(
            validate_batch_physical_resource_plan(input(
                &f,
                &bindings,
                &schedule_evidence,
                &quotas,
                Some(&f.period_policy),
            )),
            Err(BatchPhysicalResourceAdmissionError::PeriodCapacity(
                PeriodCapacityError::CapacityExceeded
            ))
        );
    }

    #[test]
    fn rejects_missing_selected_edge_binding() {
        let f = fixture();
        let bindings = vec![binding(BindingSpec {
            demand_id: "d1",
            edge_id: "edge-a",
            assignment_id: "assignment-a",
            evidence_id: "schedule-evidence",
            resource: "physical-rail-section-7",
            units: 3,
            start: 200,
            end: 300,
            period_quota_id: None,
        })];
        let evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 5)];
        assert_eq!(
            validate_batch_physical_resource_plan(input(&f, &bindings, &evidence, &[], None)),
            Err(BatchPhysicalResourceAdmissionError::MissingBinding {
                demand_id: "d2".to_owned(),
                graph_edge_id: "edge-b".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_period_quota_for_a_different_physical_resource() {
        let f = fixture();
        let bindings = two_bindings((200, 300), (300, 400), 3, Some("daily-rail-quota"));
        let schedule_evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 10)];
        let quotas = vec![quota("daily-rail-quota", "different-resource", 10)];
        assert_eq!(
            validate_batch_physical_resource_plan(input(
                &f,
                &bindings,
                &schedule_evidence,
                &quotas,
                Some(&f.period_policy)
            )),
            Err(
                BatchPhysicalResourceAdmissionError::PeriodQuotaResourceMismatch(
                    "daily-rail-quota".to_owned()
                )
            )
        );
    }

    #[test]
    fn rejects_operation_window_that_crosses_period_quota_boundary() {
        let f = fixture();
        let bindings = two_bindings((200, 300), (300, 400), 3, Some("daily-rail-quota"));
        let schedule_evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 10)];
        let mut q = quota("daily-rail-quota", "physical-rail-section-7", 10);
        q.period_end_epoch_seconds = 350;
        let quotas = vec![q];
        assert_eq!(
            validate_batch_physical_resource_plan(input(
                &f,
                &bindings,
                &schedule_evidence,
                &quotas,
                Some(&f.period_policy)
            )),
            Err(
                BatchPhysicalResourceAdmissionError::PeriodQuotaWindowNotCovered(
                    "daily-rail-quota".to_owned()
                )
            )
        );
    }

    #[test]
    fn rejects_duplicate_binding_for_a_selected_route_leg() {
        let f = fixture();
        let mut bindings = two_bindings((200, 300), (300, 400), 3, None);
        bindings.push(bindings[0].clone());
        let evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 10)];
        assert_eq!(
            validate_batch_physical_resource_plan(input(&f, &bindings, &evidence, &[], None)),
            Err(BatchPhysicalResourceAdmissionError::DuplicateBinding {
                demand_id: "d1".to_owned(),
                graph_edge_id: "edge-a".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_quantity_or_unit_reinterpretation_at_the_resource_boundary() {
        let f = fixture();
        let mut bindings = two_bindings((200, 300), (300, 400), 3, None);
        bindings[0].scheduled_assignment.capacity_units = 4;
        let evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 10)];
        assert_eq!(
            validate_batch_physical_resource_plan(input(&f, &bindings, &evidence, &[], None)),
            Err(
                BatchPhysicalResourceAdmissionError::QuantityOrUnitMismatch {
                    demand_id: "d1".to_owned(),
                    graph_edge_id: "edge-a".to_owned(),
                }
            )
        );
        bindings[0].scheduled_assignment.capacity_units = 3;
        bindings[0].scheduled_assignment.capacity_unit = QuantityUnit::Passengers;
        assert_eq!(
            validate_batch_physical_resource_plan(input(&f, &bindings, &evidence, &[], None)),
            Err(
                BatchPhysicalResourceAdmissionError::QuantityOrUnitMismatch {
                    demand_id: "d1".to_owned(),
                    graph_edge_id: "edge-a".to_owned(),
                }
            )
        );
    }

    #[test]
    fn rejects_period_quota_not_referenced_by_any_selected_leg() {
        let f = fixture();
        let bindings = two_bindings((200, 300), (300, 400), 3, None);
        let schedule_evidence = vec![evidence("schedule-evidence", "physical-rail-section-7", 10)];
        let quotas = vec![quota("unused-quota", "physical-rail-section-7", 20)];
        assert_eq!(
            validate_batch_physical_resource_plan(input(
                &f,
                &bindings,
                &schedule_evidence,
                &quotas,
                None,
            )),
            Err(
                BatchPhysicalResourceAdmissionError::UnreferencedPeriodQuota(
                    "unused-quota".to_owned()
                )
            )
        );
    }

    #[test]
    fn output_is_deterministic_under_binding_and_evidence_order_permutation() {
        let f = fixture();
        let mut bindings = two_bindings((200, 300), (300, 400), 3, Some("daily-rail-quota"));
        let mut schedule_evidence =
            vec![evidence("schedule-evidence", "physical-rail-section-7", 10)];
        let mut quotas = vec![quota("daily-rail-quota", "physical-rail-section-7", 10)];
        let expected = validate_batch_physical_resource_plan(input(
            &f,
            &bindings,
            &schedule_evidence,
            &quotas,
            Some(&f.period_policy),
        ))
        .unwrap();
        bindings.reverse();
        schedule_evidence.reverse();
        quotas.reverse();
        let actual = validate_batch_physical_resource_plan(input(
            &f,
            &bindings,
            &schedule_evidence,
            &quotas,
            Some(&f.period_policy),
        ))
        .unwrap();
        assert_eq!(actual, expected);
    }
}
