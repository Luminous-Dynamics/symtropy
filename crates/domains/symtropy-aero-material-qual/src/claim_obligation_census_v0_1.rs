// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Read-only census across the partial AERO source-bound obligation adapters.
//!
//! This module does not re-evaluate evidence or replace ClaimGate. It checks
//! that independently produced adapter assessments share one claim/context/
//! profile scope, then assembles their per-obligation dispositions into a
//! complete coverage inventory. It never turns coverage into engineering or
//! physical authority.

use super::assurance_disposition_v0_1::ObligationKindV0_1;
use super::claim_authority_observer_temporal_binding_v0_1::{
    ClaimAuthorityObserverTemporalBindingAssessmentV0_1,
    ClaimSourceObligationDispositionV0_1,
};
use super::claim_defeater_resolution_v0_1::{
    ClaimDefeaterResolutionAssessmentV0_1, DefeaterBindingDispositionV0_1,
};
use super::claim_model_obligation_binding_v0_1::{
    ClaimModelObligationBindingAssessmentV0_1, ModelObligationDispositionV0_1,
};
use super::claim_obligation_evidence_binding_v0_1::{
    ClaimObligationEvidenceBindingAssessmentV0_1,
    ClaimObligationEvidenceBindingDispositionV0_1,
};
use super::claim_obligation_profile_v0_1::{
    derive_claim_obligation_profile_v0_1, DerivedClaimObligationProfileV0_1,
    RegisteredClaimRequirementProfileV0_1,
};
use super::claim_specification_v0_1::ClaimSpecificationV0_1;
use super::decision_context_v0_1::DecisionContextV0_1;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const CLAIM_OBLIGATION_CENSUS_SCHEMA_V0_1: &str =
    "AeroClaimObligationCensusV0_1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum ObligationCoverageDispositionV0_1 {
    #[serde(rename = "BOUND")]
    Bound,
    #[serde(rename = "INCOMPLETE")]
    Incomplete,
    #[serde(rename = "UNVERIFIED")]
    Unverified,
    #[serde(rename = "OUT_OF_SCOPE")]
    OutOfScope,
    #[serde(rename = "REJECTED")]
    Rejected,
    #[serde(rename = "UNASSESSED")]
    Unassessed,
    #[serde(rename = "ADVISORY_ONLY")]
    AdvisoryOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AdvisoryDefeaterDispositionV0_1 {
    #[serde(rename = "ALL_REVIEWED")]
    AllReviewed,
    #[serde(rename = "OPEN_ITEMS_REMAIN")]
    OpenItemsRemain,
    #[serde(rename = "UNVERIFIED")]
    Unverified,
    #[serde(rename = "REJECTED")]
    Rejected,
    #[serde(rename = "NOT_PRESENT")]
    NotPresent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ClaimObligationCensusDispositionV0_1 {
    /// Every derived mandatory obligation has an adapter contribution whose
    /// disposition is BOUND. This is coverage only, not claim acceptance.
    #[serde(rename = "MANDATORY_OBLIGATIONS_BOUND")]
    MandatoryObligationsBound,
    #[serde(rename = "INCOMPLETE")]
    Incomplete,
    #[serde(rename = "UNVERIFIED")]
    Unverified,
    #[serde(rename = "OUT_OF_SCOPE")]
    OutOfScope,
    #[serde(rename = "REJECTED")]
    Rejected,
    #[serde(rename = "INVALID_INPUT")]
    InvalidInput,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObligationCoverageRowV0_1 {
    pub obligation_id: String,
    pub kind: ObligationKindV0_1,
    pub mandatory: bool,
    pub hard_gate: bool,
    pub requirement_source_ref: String,
    pub scoped_subject_ref: String,
    pub disposition: ObligationCoverageDispositionV0_1,
    /// Each source is a specific adapter output family, not a trust assertion.
    pub contributing_adapters: Vec<String>,
    pub contribution_count: usize,
    pub advisory_defeater_disposition: Option<AdvisoryDefeaterDispositionV0_1>,
    pub reason_codes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClaimObligationCensusAssessmentV0_1 {
    pub disposition: ClaimObligationCensusDispositionV0_1,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub claim_specification_semantic_sha256: String,
    pub obligation_profile_sha256: String,
    pub obligation_manifest_sha256: String,
    pub rows: Vec<ObligationCoverageRowV0_1>,
    pub unassessed_mandatory_obligation_ids: Vec<String>,
    pub open_advisory_defeater_ids: Vec<String>,
    pub all_derived_obligations_accounted_for: bool,
    pub mandatory_obligation_coverage_complete: bool,
    pub evidence_adapter_disposition: ObligationCoverageDispositionV0_1,
    pub model_adapter_disposition: ObligationCoverageDispositionV0_1,
    pub advisory_adapter_disposition: AdvisoryDefeaterDispositionV0_1,
    pub advisory_adapter_reason_codes: Vec<String>,
    /// ClaimGate differential parity is deliberately not asserted here.
    pub claim_gate_parity_verified: bool,
    pub complete_claim_assurance_state: bool,
    pub assurance_state_mutated: bool,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub physical_work_authorized: bool,
    pub reason_codes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimObligationCensusInputV0_1<'a> {
    pub schema: String,
    pub requirement_profile: RegisteredClaimRequirementProfileV0_1,
    pub claim_specification: &'a ClaimSpecificationV0_1,
    pub decision_context: &'a DecisionContextV0_1,
    pub evidence_binding: &'a ClaimObligationEvidenceBindingAssessmentV0_1,
    pub model_binding: &'a ClaimModelObligationBindingAssessmentV0_1,
    pub authority_observer_temporal_binding: &'a ClaimAuthorityObserverTemporalBindingAssessmentV0_1,
    pub defeater_resolution: &'a ClaimDefeaterResolutionAssessmentV0_1,
}

#[derive(Clone, Debug)]
struct ContributionV0_1 {
    adapter: &'static str,
    disposition: ObligationCoverageDispositionV0_1,
    reason_codes: Vec<String>,
}

fn map_evidence_disposition(
    value: ClaimObligationEvidenceBindingDispositionV0_1,
) -> ObligationCoverageDispositionV0_1 {
    match value {
        ClaimObligationEvidenceBindingDispositionV0_1::Bound => ObligationCoverageDispositionV0_1::Bound,
        ClaimObligationEvidenceBindingDispositionV0_1::Incomplete => ObligationCoverageDispositionV0_1::Incomplete,
        ClaimObligationEvidenceBindingDispositionV0_1::Unverified => ObligationCoverageDispositionV0_1::Unverified,
        ClaimObligationEvidenceBindingDispositionV0_1::Rejected => ObligationCoverageDispositionV0_1::Rejected,
    }
}

fn map_model_disposition(
    value: ModelObligationDispositionV0_1,
) -> ObligationCoverageDispositionV0_1 {
    match value {
        ModelObligationDispositionV0_1::Bound => ObligationCoverageDispositionV0_1::Bound,
        ModelObligationDispositionV0_1::Incomplete => ObligationCoverageDispositionV0_1::Incomplete,
        ModelObligationDispositionV0_1::Unverified => ObligationCoverageDispositionV0_1::Unverified,
        ModelObligationDispositionV0_1::OutOfScope => ObligationCoverageDispositionV0_1::OutOfScope,
        ModelObligationDispositionV0_1::Rejected => ObligationCoverageDispositionV0_1::Rejected,
    }
}

fn map_claim_source_disposition(
    value: ClaimSourceObligationDispositionV0_1,
) -> ObligationCoverageDispositionV0_1 {
    match value {
        ClaimSourceObligationDispositionV0_1::Bound => ObligationCoverageDispositionV0_1::Bound,
        ClaimSourceObligationDispositionV0_1::Incomplete => ObligationCoverageDispositionV0_1::Incomplete,
        ClaimSourceObligationDispositionV0_1::Unverified => ObligationCoverageDispositionV0_1::Unverified,
        ClaimSourceObligationDispositionV0_1::OutOfScope => ObligationCoverageDispositionV0_1::OutOfScope,
        ClaimSourceObligationDispositionV0_1::Rejected => ObligationCoverageDispositionV0_1::Rejected,
    }
}

fn disposition_rank(value: ObligationCoverageDispositionV0_1) -> u8 {
    match value {
        ObligationCoverageDispositionV0_1::Rejected => 6,
        ObligationCoverageDispositionV0_1::OutOfScope => 5,
        ObligationCoverageDispositionV0_1::Unverified => 4,
        ObligationCoverageDispositionV0_1::Incomplete => 3,
        ObligationCoverageDispositionV0_1::Unassessed => 2,
        ObligationCoverageDispositionV0_1::Bound => 1,
        ObligationCoverageDispositionV0_1::AdvisoryOnly => 0,
    }
}

fn combine_contributions(
    values: &[ContributionV0_1],
) -> (ObligationCoverageDispositionV0_1, Vec<String>, Vec<String>) {
    let disposition = values
        .iter()
        .map(|item| item.disposition)
        .max_by_key(|value| disposition_rank(*value))
        .unwrap_or(ObligationCoverageDispositionV0_1::Unassessed);
    let adapters = values
        .iter()
        .map(|item| item.adapter.to_owned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let reasons = values
        .iter()
        .flat_map(|item| item.reason_codes.iter().cloned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    (disposition, adapters, reasons)
}

fn advisory_disposition(
    item: &super::claim_defeater_resolution_v0_1::BoundClaimDefeaterV0_1,
) -> AdvisoryDefeaterDispositionV0_1 {
    let rejected = item.reason_codes.iter().any(|reason| {
        reason.contains("MISMATCH")
            || reason.contains("INVALID")
            || reason.contains("FAILED")
            || reason.contains("DENIED")
            || reason.contains("REJECTED")
    });
    if rejected {
        return AdvisoryDefeaterDispositionV0_1::Rejected;
    }
    let unverified = item.reason_codes.iter().any(|reason| {
        reason.contains("UNVERIFIED")
            || reason.contains("NOT_KNOWN")
            || reason.contains("UNKNOWN")
            || reason.contains("CONFLICT")
    });
    if unverified {
        return AdvisoryDefeaterDispositionV0_1::Unverified;
    }
    if item.state.is_none()
        || item.state
            == Some(super::claim_defeater_resolution_v0_1::DefeaterResolutionStateV0_1::Open)
        || !item.reason_codes.is_empty()
    {
        return AdvisoryDefeaterDispositionV0_1::OpenItemsRemain;
    }
    AdvisoryDefeaterDispositionV0_1::AllReviewed
}

fn map_defeater_global_disposition(
    value: DefeaterBindingDispositionV0_1,
) -> AdvisoryDefeaterDispositionV0_1 {
    match value {
        DefeaterBindingDispositionV0_1::AllReviewed => AdvisoryDefeaterDispositionV0_1::AllReviewed,
        DefeaterBindingDispositionV0_1::OpenItemsRemain => AdvisoryDefeaterDispositionV0_1::OpenItemsRemain,
        DefeaterBindingDispositionV0_1::Unverified => AdvisoryDefeaterDispositionV0_1::Unverified,
        DefeaterBindingDispositionV0_1::Rejected | DefeaterBindingDispositionV0_1::InvalidInput => {
            AdvisoryDefeaterDispositionV0_1::Rejected
        }
    }
}

fn invalid_assessment(
    input: &ClaimObligationCensusInputV0_1<'_>,
    reason: &str,
) -> ClaimObligationCensusAssessmentV0_1 {
    ClaimObligationCensusAssessmentV0_1 {
        disposition: ClaimObligationCensusDispositionV0_1::InvalidInput,
        claim_id: input.claim_specification.claim_id.clone(),
        subject_ref: input.claim_specification.subject_ref.clone(),
        configuration_ref: input.claim_specification.configuration_ref.clone(),
        decision_context_sha256: String::new(),
        claim_specification_semantic_sha256: String::new(),
        obligation_profile_sha256: String::new(),
        obligation_manifest_sha256: String::new(),
        rows: Vec::new(),
        unassessed_mandatory_obligation_ids: Vec::new(),
        open_advisory_defeater_ids: Vec::new(),
        all_derived_obligations_accounted_for: false,
        mandatory_obligation_coverage_complete: false,
        evidence_adapter_disposition: ObligationCoverageDispositionV0_1::Unassessed,
        model_adapter_disposition: ObligationCoverageDispositionV0_1::Unassessed,
        advisory_adapter_disposition: AdvisoryDefeaterDispositionV0_1::NotPresent,
        advisory_adapter_reason_codes: Vec::new(),
        claim_gate_parity_verified: false,
        complete_claim_assurance_state: false,
        assurance_state_mutated: false,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        reason_codes: vec![reason.to_owned()],
    }
}

fn all_authority_flags_false(input: &ClaimObligationCensusInputV0_1<'_>) -> bool {
    !input.evidence_binding.complete_claim_assurance_state
        && !input.evidence_binding.assurance_state_mutated
        && !input.evidence_binding.physical_truth_established
        && !input.evidence_binding.engineering_acceptance_granted
        && !input.evidence_binding.physical_work_authorized
        && !input.model_binding.complete_claim_assurance_state
        && !input.model_binding.assurance_state_mutated
        && !input.model_binding.physical_truth_established
        && !input.model_binding.engineering_acceptance_granted
        && !input.model_binding.physical_work_authorized
        && !input.authority_observer_temporal_binding.complete_claim_assurance_state
        && !input.authority_observer_temporal_binding.assurance_state_mutated
        && !input.authority_observer_temporal_binding.physical_truth_established
        && !input.authority_observer_temporal_binding.engineering_acceptance_granted
        && !input.authority_observer_temporal_binding.physical_work_authorized
        && !input.defeater_resolution.complete_claim_assurance_state
        && input.defeater_resolution.advisory_nonblocking
        && !input.defeater_resolution.assurance_state_mutated
        && !input.defeater_resolution.engineering_acceptance_granted
        && !input.defeater_resolution.physical_work_authorized
}

fn assessments_share_scope(
    input: &ClaimObligationCensusInputV0_1<'_>,
    semantic_sha: &str,
    context_sha: &str,
    profile: &DerivedClaimObligationProfileV0_1,
) -> bool {
    let spec = input.claim_specification;
    let evidence = input.evidence_binding;
    let model = input.model_binding;
    let authority = input.authority_observer_temporal_binding;
    let defeater = input.defeater_resolution;
    evidence.claim_id == spec.claim_id
        && evidence.configuration_ref == spec.configuration_ref
        && evidence.claim_specification_semantic_sha256 == semantic_sha
        && evidence.decision_context_sha256 == context_sha
        && evidence.obligation_profile_sha256 == profile.profile_sha256
        && evidence.obligation_manifest_sha256 == profile.obligation_manifest_sha256
        && model.claim_id == spec.claim_id
        && model.configuration_ref == spec.configuration_ref
        && model.claim_specification_semantic_sha256 == semantic_sha
        && model.decision_context_sha256 == context_sha
        && model.obligation_profile_sha256 == profile.profile_sha256
        && model.obligation_manifest_sha256 == profile.obligation_manifest_sha256
        && authority.claim_id == spec.claim_id
        && authority.configuration_ref == spec.configuration_ref
        && authority.claim_specification_semantic_sha256 == semantic_sha
        && authority.decision_context_sha256 == context_sha
        && authority.obligation_profile_sha256 == profile.profile_sha256
        && authority.obligation_manifest_sha256 == profile.obligation_manifest_sha256
        && defeater.claim_id == spec.claim_id
        && defeater.configuration_ref == spec.configuration_ref
        && defeater.claim_specification_semantic_sha256 == semantic_sha
        && defeater.decision_context_sha256 == context_sha
        && defeater.obligation_profile_sha256 == profile.profile_sha256
        && defeater.obligation_manifest_sha256 == profile.obligation_manifest_sha256
}

/// Assemble the exact coverage census from the four source-bound adapter
/// outputs. This is intentionally not a fifth evidence evaluator: it validates
/// common scope, inventories every derived obligation, retains per-source
/// dispositions/reasons, and exposes uncovered obligations. It cannot confer
/// ClaimGate parity or engineering/physical authority.
pub fn census_claim_obligation_coverage_v0_1(
    input: ClaimObligationCensusInputV0_1<'_>,
) -> ClaimObligationCensusAssessmentV0_1 {
    let spec = input.claim_specification;
    let context = input.decision_context;
    if input.schema != CLAIM_OBLIGATION_CENSUS_SCHEMA_V0_1
        || input.requirement_profile
            != RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1
        || input.evidence_binding.claim_id != spec.claim_id
        || input.evidence_binding.configuration_ref != spec.configuration_ref
        || input.evidence_binding.as_known_at_unix_ms != context.as_known_at_unix_ms
        || input.authority_observer_temporal_binding.as_known_at_unix_ms != context.as_known_at_unix_ms
        || input.defeater_resolution.disposition == DefeaterBindingDispositionV0_1::InvalidInput
        || context.claim_id != spec.claim_id
        || context.subject_ref != spec.subject_ref
        || context.configuration_ref != spec.configuration_ref
        || context.operating_envelope_ref != spec.operating_envelope_ref
        || !all_authority_flags_false(&input)
    {
        return invalid_assessment(&input, "CLAIM_OBLIGATION_CENSUS_INPUT_SCOPE_OR_AUTHORITY_INVALID");
    }
    let semantic_sha = match spec.compute_semantic_sha256() {
        Ok(value) => value,
        Err(_) => return invalid_assessment(&input, "CLAIM_OBLIGATION_CENSUS_SPECIFICATION_INVALID"),
    };
    let context_sha = match context.compute_sha256() {
        Ok(value) => value,
        Err(_) => return invalid_assessment(&input, "CLAIM_OBLIGATION_CENSUS_CONTEXT_INVALID"),
    };
    let profile_assessment =
        derive_claim_obligation_profile_v0_1(spec, input.requirement_profile);
    let Some(profile) = profile_assessment.profile else {
        return invalid_assessment(&input, "CLAIM_OBLIGATION_CENSUS_PROFILE_NOT_DERIVED");
    };
    if profile.claim_specification_semantic_sha256 != semantic_sha
        || profile.physical_truth_established
        || profile.engineering_acceptance_granted
        || profile.execution_authority_granted
        || !assessments_share_scope(&input, &semantic_sha, &context_sha, &profile)
    {
        return invalid_assessment(&input, "CLAIM_OBLIGATION_CENSUS_ASSESSMENT_SCOPE_MISMATCH");
    }

    let profile_ids = profile
        .obligations
        .iter()
        .map(|item| item.obligation_id.as_str())
        .collect::<BTreeSet<_>>();
    let mut contributions: BTreeMap<String, Vec<ContributionV0_1>> = BTreeMap::new();
    let mut reasons = BTreeSet::new();

    let mut add = |obligation_id: &str,
                   adapter: &'static str,
                   disposition: ObligationCoverageDispositionV0_1,
                   reason_codes: &[String]| {
        if !profile_ids.contains(obligation_id) {
            reasons.insert(format!("CENSUS_SOURCE_REFERENCES_UNDERIVED_OBLIGATION:{obligation_id}"));
            return;
        }
        contributions
            .entry(obligation_id.to_owned())
            .or_default()
            .push(ContributionV0_1 {
                adapter,
                disposition,
                reason_codes: reason_codes.to_vec(),
            });
    };

    for obligation in &input.evidence_binding.evidence_class_obligations {
        add(
            &obligation.obligation_id,
            "claim_obligation_evidence_binding",
            map_evidence_disposition(obligation.disposition),
            &obligation.reason_codes,
        );
    }

    if let Some(applicability) = &input.model_binding.applicability {
        add(
            &applicability.obligation_id,
            "claim_model_applicability",
            map_model_disposition(applicability.disposition),
            &applicability.reason_codes,
        );
    }
    for metric in &input.model_binding.metric_strata {
        add(
            &metric.obligation_id,
            "claim_model_metric_strata",
            map_model_disposition(metric.disposition),
            &metric.reason_codes,
        );
    }
    for uncertainty in &input.model_binding.uncertainty_components {
        add(
            &uncertainty.obligation_id,
            "claim_model_uncertainty",
            map_model_disposition(uncertainty.disposition),
            &uncertainty.reason_codes,
        );
    }

    for obligation in &input.authority_observer_temporal_binding.obligations {
        add(
            &obligation.obligation_id,
            "claim_authority_observer_temporal",
            map_claim_source_disposition(obligation.disposition),
            &obligation.reason_codes,
        );
    }

    let defeater_entries = &input.defeater_resolution.defeaters;
    let defeaters = defeater_entries
        .iter()
        .map(|item| (item.obligation_id.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    if defeaters.len() != defeater_entries.len()
        || defeaters
            .keys()
            .any(|obligation_id| !profile_ids.contains(*obligation_id))
    {
        reasons.insert("CENSUS_DEFEATER_ENTRY_SET_INVALID".to_owned());
    }
    let mut rows = Vec::with_capacity(profile.obligations.len());
    let mut unassessed_mandatory = Vec::new();
    let mut open_advisory = Vec::new();
    let mut all_accounted = true;
    for obligation in &profile.obligations {
        if obligation.kind == ObligationKindV0_1::DefeaterResolution {
            let advisory = defeaters
                .get(obligation.obligation_id.as_str())
                .map(|item| advisory_disposition(item))
                .unwrap_or(AdvisoryDefeaterDispositionV0_1::NotPresent);
            if advisory != AdvisoryDefeaterDispositionV0_1::AllReviewed {
                open_advisory.push(obligation.obligation_id.clone());
            }
            if advisory == AdvisoryDefeaterDispositionV0_1::NotPresent {
                all_accounted = false;
            }
            let item = defeaters.get(obligation.obligation_id.as_str());
            let (adapters, item_reasons) = item
                .map(|item| (
                    vec!["claim_defeater_resolution".to_owned()],
                    item.reason_codes.clone(),
                ))
                .unwrap_or_else(|| (Vec::new(), Vec::new()));
            rows.push(ObligationCoverageRowV0_1 {
                obligation_id: obligation.obligation_id.clone(),
                kind: obligation.kind,
                mandatory: obligation.mandatory,
                hard_gate: obligation.hard_gate,
                requirement_source_ref: obligation.requirement_source_ref.clone(),
                scoped_subject_ref: obligation.scoped_subject_ref.clone(),
                disposition: ObligationCoverageDispositionV0_1::AdvisoryOnly,
                contributing_adapters: adapters,
                contribution_count: if item.is_some() { 1 } else { 0 },
                advisory_defeater_disposition: Some(advisory),
                reason_codes: item_reasons,
            });
            continue;
        }

        let values = contributions
            .get(&obligation.obligation_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let (mut disposition, adapters, item_reasons) = combine_contributions(values);
        if values.is_empty() {
            disposition = ObligationCoverageDispositionV0_1::Unassessed;
        }
        if obligation.mandatory && disposition == ObligationCoverageDispositionV0_1::Unassessed {
            unassessed_mandatory.push(obligation.obligation_id.clone());
        }
        rows.push(ObligationCoverageRowV0_1 {
            obligation_id: obligation.obligation_id.clone(),
            kind: obligation.kind,
            mandatory: obligation.mandatory,
            hard_gate: obligation.hard_gate,
            requirement_source_ref: obligation.requirement_source_ref.clone(),
            scoped_subject_ref: obligation.scoped_subject_ref.clone(),
            disposition,
            contributing_adapters: adapters,
            contribution_count: values.len(),
            advisory_defeater_disposition: None,
            reason_codes: item_reasons,
        });
    }

    rows.sort_by(|left, right| left.obligation_id.cmp(&right.obligation_id));
    unassessed_mandatory.sort();
    open_advisory.sort();

    if !reasons.is_empty() {
        return invalid_assessment(
            &input,
            "CLAIM_OBLIGATION_CENSUS_REFERENCES_UNDERIVED_OBLIGATIONS",
        );
    }

    let mandatory_rows = rows
        .iter()
        .filter(|row| row.mandatory)
        .collect::<Vec<_>>();
    let mandatory_complete = mandatory_rows.iter().all(|row| {
        row.disposition == ObligationCoverageDispositionV0_1::Bound
    });
    all_accounted &= rows.iter().all(|row| {
        row.disposition != ObligationCoverageDispositionV0_1::Unassessed
    });
    let row_disposition = mandatory_rows
        .iter()
        .map(|row| row.disposition)
        .max_by_key(|value| disposition_rank(*value))
        .unwrap_or(ObligationCoverageDispositionV0_1::Bound);
    let evidence_adapter_disposition =
        map_evidence_disposition(input.evidence_binding.disposition);
    let model_adapter_disposition =
        map_model_disposition(input.model_binding.disposition);
    let mandatory_disposition = [row_disposition, evidence_adapter_disposition, model_adapter_disposition]
        .into_iter()
        .max_by_key(|value| disposition_rank(*value))
        .unwrap_or(ObligationCoverageDispositionV0_1::Unassessed);
    let disposition = match mandatory_disposition {
        ObligationCoverageDispositionV0_1::Rejected => ClaimObligationCensusDispositionV0_1::Rejected,
        ObligationCoverageDispositionV0_1::OutOfScope => ClaimObligationCensusDispositionV0_1::OutOfScope,
        ObligationCoverageDispositionV0_1::Unverified => ClaimObligationCensusDispositionV0_1::Unverified,
        ObligationCoverageDispositionV0_1::Incomplete
        | ObligationCoverageDispositionV0_1::Unassessed => ClaimObligationCensusDispositionV0_1::Incomplete,
        ObligationCoverageDispositionV0_1::Bound
        | ObligationCoverageDispositionV0_1::AdvisoryOnly => ClaimObligationCensusDispositionV0_1::MandatoryObligationsBound,
    };

    ClaimObligationCensusAssessmentV0_1 {
        disposition,
        claim_id: spec.claim_id.clone(),
        subject_ref: spec.subject_ref.clone(),
        configuration_ref: spec.configuration_ref.clone(),
        decision_context_sha256: context_sha,
        claim_specification_semantic_sha256: semantic_sha,
        obligation_profile_sha256: profile.profile_sha256,
        obligation_manifest_sha256: profile.obligation_manifest_sha256,
        rows,
        unassessed_mandatory_obligation_ids: unassessed_mandatory,
        open_advisory_defeater_ids: open_advisory,
        all_derived_obligations_accounted_for: all_accounted,
        mandatory_obligation_coverage_complete: mandatory_complete
            && evidence_adapter_disposition == ObligationCoverageDispositionV0_1::Bound
            && model_adapter_disposition == ObligationCoverageDispositionV0_1::Bound,
        evidence_adapter_disposition,
        model_adapter_disposition,
        advisory_adapter_disposition: map_defeater_global_disposition(
            input.defeater_resolution.disposition,
        ),
        advisory_adapter_reason_codes: input.defeater_resolution.reason_codes.clone(),
        claim_gate_parity_verified: false,
        complete_claim_assurance_state: false,
        assurance_state_mutated: false,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        reason_codes: input
            .evidence_binding
            .reason_codes
            .iter()
            .chain(input.model_binding.reason_codes.iter())
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim_authority_observer_temporal_binding_v0_1::tests::bound_assessment_for_census as authority_fixture;
    use crate::claim_defeater_resolution_v0_1::tests::all_reviewed_assessment_for_census as defeater_fixture;
    use crate::claim_model_obligation_binding_v0_1::tests::bound_assessment_for_census as model_fixture;
    use crate::claim_obligation_evidence_binding_v0_1::tests::bound_assessment_for_census as evidence_fixture;

    fn complete_case() -> (
        ClaimSpecificationV0_1,
        DecisionContextV0_1,
        ClaimObligationEvidenceBindingAssessmentV0_1,
        ClaimModelObligationBindingAssessmentV0_1,
        ClaimAuthorityObserverTemporalBindingAssessmentV0_1,
        ClaimDefeaterResolutionAssessmentV0_1,
    ) {
        let (spec, context, mut evidence) = evidence_fixture();
        let mut model = model_fixture();
        let mut authority = authority_fixture();
        let mut defeater = defeater_fixture();

        // These independent synthetic adapter fixtures use distinct generated
        // owner-cut digests. The census tests its aggregation contract using
        // one common claim/context cut; each adapter's own test suite covers
        // its source-level digest and receipt validation.
        let canonical_context_sha = context.compute_sha256().expect("canonical fixture context");
        evidence.decision_context_sha256 = canonical_context_sha.clone();
        model.decision_context_sha256 = canonical_context_sha.clone();
        authority.decision_context_sha256 = canonical_context_sha.clone();
        defeater.decision_context_sha256 = canonical_context_sha;

        (
            spec,
            context,
            evidence,
            model,
            authority,
            defeater,
        )
    }

    fn evaluate(
        spec: &ClaimSpecificationV0_1,
        context: &DecisionContextV0_1,
        evidence: &ClaimObligationEvidenceBindingAssessmentV0_1,
        model: &ClaimModelObligationBindingAssessmentV0_1,
        authority: &ClaimAuthorityObserverTemporalBindingAssessmentV0_1,
        defeater: &ClaimDefeaterResolutionAssessmentV0_1,
    ) -> ClaimObligationCensusAssessmentV0_1 {
        census_claim_obligation_coverage_v0_1(ClaimObligationCensusInputV0_1 {
            schema: CLAIM_OBLIGATION_CENSUS_SCHEMA_V0_1.to_owned(),
            requirement_profile: RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: spec,
            decision_context: context,
            evidence_binding: evidence,
            model_binding: model,
            authority_observer_temporal_binding: authority,
            defeater_resolution: defeater,
        })
    }

    #[test]
    fn complete_mandatory_adapter_coverage_is_reported_without_claim_acceptance() {
        let (spec, context, evidence, model, authority, defeater) = complete_case();
        assert_eq!(evidence.disposition, ClaimObligationEvidenceBindingDispositionV0_1::Bound);
        assert_eq!(model.disposition, ModelObligationDispositionV0_1::Bound);
        let result = evaluate(&spec, &context, &evidence, &model, &authority, &defeater);
        assert_eq!(
            result.disposition,
            ClaimObligationCensusDispositionV0_1::MandatoryObligationsBound
        );
        let profile = derive_claim_obligation_profile_v0_1(
            &spec,
            RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
        )
        .profile
        .expect("derived profile");
        assert_eq!(result.rows.len(), profile.obligations.len());
        assert!(result.all_derived_obligations_accounted_for);
        assert!(result.mandatory_obligation_coverage_complete);
        assert!(result.unassessed_mandatory_obligation_ids.is_empty());
        assert!(result.open_advisory_defeater_ids.is_empty());
        assert!(!result.claim_gate_parity_verified);
        assert!(!result.complete_claim_assurance_state);
        assert!(!result.assurance_state_mutated);
        assert!(!result.physical_truth_established);
        assert!(!result.engineering_acceptance_granted);
        assert!(!result.physical_work_authorized);
    }

    #[test]
    fn missing_metric_contribution_leaves_derived_mandatory_obligations_unassessed() {
        let (spec, context, evidence, mut model, authority, defeater) = complete_case();
        model.metric_strata.pop();
        let result = evaluate(&spec, &context, &evidence, &model, &authority, &defeater);
        assert_eq!(result.disposition, ClaimObligationCensusDispositionV0_1::Incomplete);
        assert!(!result.mandatory_obligation_coverage_complete);
        assert!(!result.unassessed_mandatory_obligation_ids.is_empty());
        assert!(result.unassessed_mandatory_obligation_ids.iter().any(|id| {
            id.starts_with("model-credibility:")
        }));
    }

    #[test]
    fn an_open_advisory_defeater_does_not_downgrade_bound_mandatory_coverage() {
        let (spec, context, evidence, model, authority, mut defeater) = complete_case();
        defeater.disposition = DefeaterBindingDispositionV0_1::OpenItemsRemain;
        defeater.open_obligation_ids = vec![
            "assumption-defeater:assumption:synthetic-boundary-conditions".to_owned()
        ];
        let target = defeater
            .defeaters
            .iter_mut()
            .next()
            .expect("at least one declared defeater");
        target.state = Some(
            super::super::claim_defeater_resolution_v0_1::DefeaterResolutionStateV0_1::Open
        );
        let result = evaluate(&spec, &context, &evidence, &model, &authority, &defeater);
        assert_eq!(
            result.disposition,
            ClaimObligationCensusDispositionV0_1::MandatoryObligationsBound
        );
        assert!(result.mandatory_obligation_coverage_complete);
        assert_eq!(
            result.advisory_adapter_disposition,
            AdvisoryDefeaterDispositionV0_1::OpenItemsRemain
        );
        assert!(!result.open_advisory_defeater_ids.is_empty());
    }

    #[test]
    fn context_mismatch_between_adapter_assessments_is_invalid_input() {
        let (spec, context, evidence, mut model, authority, defeater) = complete_case();
        model.decision_context_sha256 = "0".repeat(64);
        let result = evaluate(&spec, &context, &evidence, &model, &authority, &defeater);
        assert_eq!(result.disposition, ClaimObligationCensusDispositionV0_1::InvalidInput);
        assert!(!result.claim_gate_parity_verified);
        assert!(!result.complete_claim_assurance_state);
    }

    #[test]
    fn model_adapter_level_rejection_cannot_be_masked_by_green_rows() {
        let (spec, context, evidence, mut model, authority, defeater) = complete_case();
        model.disposition = ModelObligationDispositionV0_1::Rejected;
        let result = evaluate(&spec, &context, &evidence, &model, &authority, &defeater);
        assert_eq!(result.disposition, ClaimObligationCensusDispositionV0_1::Rejected);
        assert!(!result.mandatory_obligation_coverage_complete);
    }
}
