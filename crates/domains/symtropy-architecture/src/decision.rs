// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Decision-focused evaluation query contracts and Pareto selection.
//!
//! This module does not implement Bayesian optimization or calculate information
//! gain. It validates estimates supplied by an acquisition model and selects an
//! auditable next evaluation without collapsing decision relevance, information
//! gain, cost and hard-gate authority into one weighted score.

use crate::{ArtifactRef, EvidenceStatus};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimLevel {
    Hard,
    Soft,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryClass {
    Screening,
    Qualification,
    Objective,
    Diagnostic,
    ProfessionalReview,
    UserOrCommunityInquiry,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvaluationFidelity {
    F0,
    F1,
    F2,
    F3,
    F4,
    F5,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvaluationCost {
    /// Comparable normalized cost units, only comparable within cost_basis.
    pub estimated_cost_units: f64,
    /// Identifier for the normalization method and resource budget.
    pub cost_basis: String,
    pub wall_time_seconds: Option<f64>,
    pub compute_core_hours: Option<f64>,
    pub human_review_minutes: Option<f64>,
}

impl EvaluationCost {
    fn validate(&self) -> Result<(), DecisionValidationIssue> {
        if !self.estimated_cost_units.is_finite() || self.estimated_cost_units <= 0.0 {
            return Err(DecisionValidationIssue::new(
                "invalid_query_cost",
                "cost.estimated_cost_units",
                "normalized query cost must be finite and greater than zero",
            ));
        }
        if self.cost_basis.trim().is_empty() {
            return Err(DecisionValidationIssue::new(
                "missing_cost_basis",
                "cost.cost_basis",
                "query cost must identify its normalization basis",
            ));
        }

        for (value, path) in [
            (self.wall_time_seconds, "cost.wall_time_seconds"),
            (self.compute_core_hours, "cost.compute_core_hours"),
            (self.human_review_minutes, "cost.human_review_minutes"),
        ] {
            if value.is_some_and(|number| !number.is_finite() || number < 0.0) {
                return Err(DecisionValidationIssue::new(
                    "invalid_cost_breakdown",
                    path,
                    "itemized cost values must be finite and non-negative",
                ));
            }
        }

        Ok(())
    }
}

/// One possible evaluation action for one exact candidate and claim.
///
/// Information gain and decision relevance are estimates supplied by an
/// acquisition model or expert. This module validates their shape; it does not
/// claim that those estimates are calibrated or correct.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvaluationQuery {
    pub id: String,
    pub subject: ArtifactRef,
    pub claim_id: String,
    pub claim_level: ClaimLevel,
    pub current_status: EvidenceStatus,
    pub query_class: QueryClass,
    pub evaluator: String,
    pub evaluator_version: String,
    pub fidelity: EvaluationFidelity,
    pub minimum_fidelity_to_close: EvaluationFidelity,
    /// Host-resolved reference to an approved qualification policy.
    ///
    /// Presence alone does not authenticate the policy. The caller must resolve
    /// this reference against its trusted policy registry before constructing
    /// a query that is permitted to close a hard gate.
    pub authorization_policy_ref: Option<String>,
    pub estimated_information_gain_bits: f64,
    pub expected_decision_relevance: f64,
    pub cost: EvaluationCost,
}

impl EvaluationQuery {
    pub fn validate(&self) -> Result<(), DecisionValidationIssue> {
        for (value, path) in [
            (self.id.as_str(), "query.id"),
            (self.claim_id.as_str(), "query.claim_id"),
            (self.evaluator.as_str(), "query.evaluator"),
            (self.evaluator_version.as_str(), "query.evaluator_version"),
        ] {
            if value.trim().is_empty() {
                return Err(DecisionValidationIssue::new(
                    "missing_query_identity",
                    path,
                    "query identity fields must be non-empty",
                ));
            }
        }

        self.subject
            .validate()
            .map_err(|_| DecisionValidationIssue::new(
                "invalid_query_subject",
                "query.subject",
                "query subject must be a valid immutable artifact reference",
            ))?;
        self.cost.validate()?;

        if !matches!(
            self.current_status,
            EvidenceStatus::Unknown | EvidenceStatus::NotRun
        ) {
            return Err(DecisionValidationIssue::new(
                "query_for_resolved_claim",
                "query.current_status",
                "new evaluation queries must target UNKNOWN or NOT_RUN claims",
            ));
        }

        if !self.estimated_information_gain_bits.is_finite()
            || self.estimated_information_gain_bits < 0.0
        {
            return Err(DecisionValidationIssue::new(
                "invalid_information_gain",
                "query.estimated_information_gain_bits",
                "estimated information gain must be finite and non-negative",
            ));
        }

        if !self.expected_decision_relevance.is_finite()
            || !(0.0..=1.0).contains(&self.expected_decision_relevance)
        {
            return Err(DecisionValidationIssue::new(
                "invalid_decision_relevance",
                "query.expected_decision_relevance",
                "decision relevance must be finite and in the range zero to one",
            ));
        }

        if let Some(policy_ref) = &self.authorization_policy_ref {
            if policy_ref.trim().is_empty()
                || self.claim_level != ClaimLevel::Hard
                || self.query_class != QueryClass::Qualification
                || self.fidelity < self.minimum_fidelity_to_close
            {
                return Err(DecisionValidationIssue::new(
                    "invalid_qualification_policy_reference",
                    "query.authorization_policy_ref",
                    "qualification policy references are valid only for sufficiently faithful hard-claim qualification queries",
                ));
            }
        }

        Ok(())
    }

    /// Whether this query carries the minimum declared authority and fidelity
    /// metadata required to close a hard gate. The host must still resolve and
    /// authenticate authorization_policy_ref against its trusted policy registry.
    pub fn can_close_hard_gate(&self) -> bool {
        self.claim_level == ClaimLevel::Hard
            && self.query_class == QueryClass::Qualification
            && self.fidelity >= self.minimum_fidelity_to_close
            && self.authorization_policy_ref.is_some()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionTier {
    UnresolvedHardClaim,
    SoftObjective,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvaluationSelectionReceipt {
    pub selected_query_id: String,
    pub pareto_frontier_query_ids: Vec<String>,
    pub tier: SelectionTier,
    pub selected_claim_level: ClaimLevel,
    pub selected_fidelity: EvaluationFidelity,
    pub can_close_hard_gate: bool,
    pub reasons: Vec<String>,
}

/// Select one next evaluation using a hard-gate-first, Pareto-based policy.
///
/// Hard-claim queries are considered before soft-objective queries. Within the
/// selected tier, a query is removed only if another query is no worse in all
/// three estimated dimensions (information gain, decision relevance, cost) and
/// is strictly better in at least one, or has greater hard-gate authority with
/// no worse values on the other dimensions.
///
/// The final deterministic tie-break prefers hard-gate-closing authority,
/// decision relevance, information gain, lower cost, then lexical query ID.
/// No weighted scalar score is constructed.
pub fn select_next_evaluation(
    queries: &[EvaluationQuery],
) -> Result<EvaluationSelectionReceipt, DecisionValidationIssue> {
    if queries.is_empty() {
        return Err(DecisionValidationIssue::new(
            "empty_query_queue",
            "queries",
            "at least one unresolved evaluation query is required",
        ));
    }

    let mut query_ids = BTreeSet::new();
    let cost_basis = queries[0].cost.cost_basis.as_str();

    for query in queries {
        query.validate()?;
        if !query_ids.insert(query.id.as_str()) {
            return Err(DecisionValidationIssue::new(
                "duplicate_query_id",
                "queries.id",
                "query IDs must be unique",
            ));
        }
        if query.cost.cost_basis.as_str() != cost_basis {
            return Err(DecisionValidationIssue::new(
                "incomparable_query_cost_bases",
                "queries.cost.cost_basis",
                "queries must use the same normalized cost basis for Pareto comparison",
            ));
        }
    }

    let hard_queries: Vec<&EvaluationQuery> = queries
        .iter()
        .filter(|query| query.claim_level == ClaimLevel::Hard)
        .collect();

    let (tier, candidates): (SelectionTier, Vec<&EvaluationQuery>) =
        if hard_queries.is_empty() {
            (
                SelectionTier::SoftObjective,
                queries.iter().collect(),
            )
        } else {
            (SelectionTier::UnresolvedHardClaim, hard_queries)
        };

    let frontier: Vec<&EvaluationQuery> = candidates
        .iter()
        .copied()
        .filter(|candidate| {
            !candidates
                .iter()
                .copied()
                .any(|other| other.id != candidate.id && dominates(other, candidate))
        })
        .collect();

    let mut ordered_frontier = frontier.clone();
    ordered_frontier.sort_by(compare_queries);
    let selected = ordered_frontier[0];

    let mut frontier_ids: Vec<String> = frontier
        .iter()
        .map(|query| query.id.clone())
        .collect();
    frontier_ids.sort();

    let mut reasons = vec![
        "selected_from_non_dominated_query_frontier".to_owned(),
        "no_weighted_scalar_score_used".to_owned(),
    ];
    match tier {
        SelectionTier::UnresolvedHardClaim => {
            reasons.push("unresolved_hard_claims_precede_soft_objectives".to_owned());
        }
        SelectionTier::SoftObjective => {
            reasons.push("no_unresolved_hard_claim_query_was_available".to_owned());
        }
    }
    reasons.push(if selected.can_close_hard_gate() {
        "selected_query_has_sufficient_fidelity_and_authority_to_close_its_hard_gate".to_owned()
    } else if selected.claim_level == ClaimLevel::Hard {
        "selected_query_is_informative_but_cannot_close_its_hard_gate".to_owned()
    } else {
        "selected_query_targets_a_soft_objective_not_a_hard_gate".to_owned()
    });

    Ok(EvaluationSelectionReceipt {
        selected_query_id: selected.id.clone(),
        pareto_frontier_query_ids: frontier_ids,
        tier,
        selected_claim_level: selected.claim_level,
        selected_fidelity: selected.fidelity,
        can_close_hard_gate: selected.can_close_hard_gate(),
        reasons,
    })
}

fn dominates(left: &EvaluationQuery, right: &EvaluationQuery) -> bool {
    let no_worse = left.estimated_information_gain_bits >= right.estimated_information_gain_bits
        && left.expected_decision_relevance >= right.expected_decision_relevance
        && left.cost.estimated_cost_units <= right.cost.estimated_cost_units
        && left.can_close_hard_gate() >= right.can_close_hard_gate();

    let strictly_better = left.estimated_information_gain_bits > right.estimated_information_gain_bits
        || left.expected_decision_relevance > right.expected_decision_relevance
        || left.cost.estimated_cost_units < right.cost.estimated_cost_units
        || left.can_close_hard_gate() > right.can_close_hard_gate();

    no_worse && strictly_better
}

fn compare_queries(left: &&EvaluationQuery, right: &&EvaluationQuery) -> Ordering {
    right
        .can_close_hard_gate()
        .cmp(&left.can_close_hard_gate())
        .then_with(|| {
            right
                .expected_decision_relevance
                .total_cmp(&left.expected_decision_relevance)
        })
        .then_with(|| {
            right
                .estimated_information_gain_bits
                .total_cmp(&left.estimated_information_gain_bits)
        })
        .then_with(|| {
            left.cost
                .estimated_cost_units
                .total_cmp(&right.cost.estimated_cost_units)
        })
        .then_with(|| left.id.cmp(&right.id))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecisionValidationIssue {
    pub code: &'static str,
    pub path: &'static str,
    pub message: &'static str,
}

impl DecisionValidationIssue {
    fn new(code: &'static str, path: &'static str, message: &'static str) -> Self {
        Self { code, path, message }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ArtifactDigest, DigestAlgorithm, GeometryKind};

    fn subject() -> ArtifactRef {
        ArtifactRef {
            id: "candidate-001".to_owned(),
            kind: GeometryKind::CivicEnclosure,
            digest: ArtifactDigest {
                algorithm: DigestAlgorithm::Sha256,
                value: "a".repeat(64),
            },
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn query(
        id: &str,
        level: ClaimLevel,
        class: QueryClass,
        fidelity: EvaluationFidelity,
        can_close: bool,
        information_gain: f64,
        decision_relevance: f64,
        cost: f64,
    ) -> EvaluationQuery {
        EvaluationQuery {
            id: id.to_owned(),
            subject: subject(),
            claim_id: format!("claim-{id}"),
            claim_level: level,
            current_status: EvidenceStatus::Unknown,
            query_class: class,
            evaluator: "fixture-evaluator".to_owned(),
            evaluator_version: "0.1.0".to_owned(),
            fidelity,
            minimum_fidelity_to_close: EvaluationFidelity::F3,
            authorization_policy_ref: can_close
                .then_some("fixture-qualification-policy-v1".to_owned()),
            estimated_information_gain_bits: information_gain,
            expected_decision_relevance: decision_relevance,
            cost: EvaluationCost {
                estimated_cost_units: cost,
                cost_basis: "fixture-resource-unit-v1".to_owned(),
                wall_time_seconds: Some(cost * 60.0),
                compute_core_hours: None,
                human_review_minutes: None,
            },
        }
    }

    #[test]
    fn hard_claim_query_precedes_more_attractive_soft_objective() {
        let hard = query(
            "hard-egress",
            ClaimLevel::Hard,
            QueryClass::Qualification,
            EvaluationFidelity::F3,
            true,
            0.1,
            0.3,
            20.0,
        );
        let soft = query(
            "soft-daylight",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F3,
            false,
            20.0,
            1.0,
            1.0,
        );

        let receipt = select_next_evaluation(&[soft, hard]).expect("valid query queue");
        assert_eq!(receipt.selected_query_id, "hard-egress");
        assert_eq!(receipt.tier, SelectionTier::UnresolvedHardClaim);
        assert!(receipt.can_close_hard_gate);
    }

    #[test]
    fn screening_query_is_never_marked_as_closing_a_hard_gate() {
        let screening = query(
            "screening",
            ClaimLevel::Hard,
            QueryClass::Screening,
            EvaluationFidelity::F1,
            false,
            2.0,
            0.8,
            1.0,
        );

        let receipt = select_next_evaluation(&[screening]).expect("valid screening query");
        assert_eq!(receipt.selected_query_id, "screening");
        assert!(!receipt.can_close_hard_gate);
        assert!(receipt.reasons.iter().any(|reason| {
            reason == "selected_query_is_informative_but_cannot_close_its_hard_gate"
        }));
    }

    #[test]
    fn missing_qualification_policy_reference_cannot_close_hard_gate() {
        let mut query = query(
            "unapproved-qualification",
            ClaimLevel::Hard,
            QueryClass::Qualification,
            EvaluationFidelity::F3,
            true,
            1.0,
            0.8,
            2.0,
        );
        query.authorization_policy_ref = None;

        let receipt = select_next_evaluation(&[query]).expect("query remains useful");
        assert!(!receipt.can_close_hard_gate);
    }

    #[test]
    fn invalid_qualification_policy_reference_is_rejected() {
        let mut query = query(
            "blank-policy",
            ClaimLevel::Hard,
            QueryClass::Qualification,
            EvaluationFidelity::F3,
            true,
            1.0,
            0.8,
            2.0,
        );
        query.authorization_policy_ref = Some("  ".to_owned());

        let issue = select_next_evaluation(&[query])
            .expect_err("blank policy reference must fail");
        assert_eq!(issue.code, "invalid_qualification_policy_reference");
    }

    #[test]
    fn insufficient_fidelity_cannot_be_declared_hard_gate_qualification() {
        let invalid = query(
            "low-fidelity-qualification",
            ClaimLevel::Hard,
            QueryClass::Qualification,
            EvaluationFidelity::F1,
            true,
            1.0,
            0.8,
            2.0,
        );

        let issue = select_next_evaluation(&[invalid])
            .expect_err("insufficient fidelity cannot close hard gate");
        assert_eq!(issue.code, "invalid_qualification_policy_reference");
    }

    #[test]
    fn pareto_dominated_query_is_removed_from_frontier() {
        let best = query(
            "best",
            ClaimLevel::Hard,
            QueryClass::Qualification,
            EvaluationFidelity::F3,
            true,
            3.0,
            0.9,
            2.0,
        );
        let dominated = query(
            "dominated",
            ClaimLevel::Hard,
            QueryClass::Screening,
            EvaluationFidelity::F1,
            false,
            1.0,
            0.4,
            4.0,
        );

        let receipt = select_next_evaluation(&[dominated, best]).expect("valid query queue");
        assert_eq!(receipt.pareto_frontier_query_ids, vec!["best"]);
        assert_eq!(receipt.selected_query_id, "best");
    }

    #[test]
    fn non_dominated_cost_information_tradeoffs_remain_visible() {
        let cheaper = query(
            "cheap",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F2,
            false,
            1.0,
            0.6,
            1.0,
        );
        let more_informative = query(
            "informative",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F3,
            false,
            4.0,
            0.9,
            5.0,
        );

        let receipt =
            select_next_evaluation(&[cheaper, more_informative]).expect("valid query queue");
        assert_eq!(receipt.pareto_frontier_query_ids, vec!["cheap", "informative"]);
        assert_eq!(receipt.selected_query_id, "informative");
        assert_eq!(receipt.tier, SelectionTier::SoftObjective);
    }

    #[test]
    fn mixed_cost_bases_are_rejected_as_incomparable() {
        let mut first = query(
            "first",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F2,
            false,
            1.0,
            0.5,
            1.0,
        );
        let second = query(
            "second",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F2,
            false,
            1.0,
            0.5,
            1.0,
        );
        first.cost.cost_basis = "currency-usd".to_owned();

        let issue =
            select_next_evaluation(&[first, second]).expect_err("cost bases cannot be mixed");
        assert_eq!(issue.code, "incomparable_query_cost_bases");
    }

    #[test]
    fn pass_and_fail_claims_are_not_queued_as_unresolved_queries() {
        let mut resolved = query(
            "resolved",
            ClaimLevel::Hard,
            QueryClass::Qualification,
            EvaluationFidelity::F3,
            true,
            1.0,
            0.5,
            1.0,
        );
        resolved.current_status = EvidenceStatus::Pass;

        let issue = select_next_evaluation(&[resolved])
            .expect_err("resolved claim should not be queried again");
        assert_eq!(issue.code, "query_for_resolved_claim");
    }

    #[test]
    fn duplicate_query_ids_are_rejected() {
        let first = query(
            "same",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F2,
            false,
            1.0,
            0.5,
            1.0,
        );
        let second = first.clone();

        let issue = select_next_evaluation(&[first, second])
            .expect_err("duplicate query identifiers must fail");
        assert_eq!(issue.code, "duplicate_query_id");
    }

    #[test]
    fn deterministic_tie_break_prefers_lexical_query_id() {
        let a = query(
            "a-query",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F2,
            false,
            2.0,
            0.7,
            2.0,
        );
        let b = query(
            "b-query",
            ClaimLevel::Soft,
            QueryClass::Objective,
            EvaluationFidelity::F2,
            false,
            2.0,
            0.7,
            2.0,
        );

        let first = select_next_evaluation(&[b.clone(), a.clone()]).expect("valid queue");
        let second = select_next_evaluation(&[a, b]).expect("valid queue");
        assert_eq!(first.selected_query_id, "a-query");
        assert_eq!(first, second);
    }

    #[test]
    fn checked_in_decision_queue_fixture_selects_authorized_hard_qualification() {
        let queries: Vec<EvaluationQuery> = serde_json::from_str(include_str!(
            "../fixtures/decision_query_queue.json"
        ))
        .expect("decision query fixture must match the typed query model");

        let receipt = select_next_evaluation(&queries)
            .expect("checked-in query fixture should form a valid evaluation queue");

        assert_eq!(
            receipt.selected_query_id,
            "hard-egress-qualification"
        );
        assert_eq!(receipt.tier, SelectionTier::UnresolvedHardClaim);
        assert!(receipt.can_close_hard_gate);
        assert_eq!(
            receipt.pareto_frontier_query_ids,
            vec![
                "hard-egress-qualification".to_owned(),
                "hard-egress-screening".to_owned()
            ]
        );
    }

    #[test]
    fn empty_query_queue_is_rejected() {
        let issue = select_next_evaluation(&[]).expect_err("empty queue must fail");
        assert_eq!(issue.code, "empty_query_queue");
    }
}
