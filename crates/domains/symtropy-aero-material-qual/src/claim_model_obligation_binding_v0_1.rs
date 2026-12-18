// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Source-bound model applicability, population-stratum and uncertainty obligations.
//!
//! This adapter consumes the exact evidence-class binding input and reruns that
//! pure adapter before it trusts a model-validation evidence record. It then
//! binds the exact ModelCredibilityCut to claim-spec strata, uncertainty method,
//! configuration, risk and operating-envelope context through an owner-approved
//! mapping receipt. It does not calculate VVUQ or establish physical truth.

use super::assurance_disposition_v0_1::ObligationKindV0_1;
use super::claim_obligation_evidence_binding_v0_1::{
    ClaimObligationEvidenceBindingDispositionV0_1, ClaimObligationEvidenceBindingInputV0_1,
    EvidenceBindingIntegrityStateV0_1, EvidenceEffectivityStateV0_1,
    EvidenceProducerAuthorityStateV0_1, EvidenceTemporalStateV0_1,
    bind_claim_obligation_evidence_v0_1,
};
use super::claim_obligation_profile_v0_1::{
    DerivedClaimObligationProfileV0_1, RegisteredClaimRequirementProfileV0_1,
    derive_claim_obligation_profile_v0_1,
};
use super::claim_specification_v0_1::ClaimSpecificationV0_1;
use super::decision_context_v0_1::DecisionContextV0_1;
use super::model_credibility_cut_v0_1::{
    MetricStratumStatus, ModelCredibilityCutV0_1, ModelDomainCoverageStatus, ModelPackageStatus,
    SplitIntegrityStatus, UncertaintyComponentKind, UncertaintyEvidenceStatus,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub const CLAIM_MODEL_OBLIGATION_BINDING_SCHEMA_V0_1: &str = "AeroClaimModelObligationBindingV0_1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ModelObligationReceiptStatusV0_1 {
    #[serde(rename = "VERIFIED")]
    Verified,
    #[serde(rename = "UNVERIFIED")]
    Unverified,
    #[serde(rename = "FAILED")]
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ModelObligationDispositionV0_1 {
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
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelMetricStratumMappingEntryV0_1 {
    /// Derived obligation ID: model-credibility:<claim-spec stratum ID>.
    pub obligation_id: String,
    pub requirement_source_ref: String,
    pub claim_stratum_id: String,
    /// Exact model-owner metric identifier.
    pub metric_id: String,
    /// Exact model-owner stratum reference; its mapping is owner-approved.
    pub model_stratum_ref: String,
    pub population_manifest_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelUncertaintyMappingEntryV0_1 {
    /// Derived obligation ID: model-uncertainty.
    pub obligation_id: String,
    pub requirement_source_ref: String,
    /// Exact method identifier in ClaimSpecificationV0_1.
    pub uncertainty_method_ref: String,
    pub component: UncertaintyComponentKind,
    /// Exact model-owner profile and report commitments.
    pub method_profile_sha256: String,
    pub report_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelApplicabilityMappingEntryV0_1 {
    /// Derived obligation ID: model-applicability.
    pub obligation_id: String,
    pub requirement_source_ref: String,
    pub model_ref: String,
    pub model_artifact_sha256: String,
    pub solver_configuration_sha256: String,
    pub operating_envelope_ref: String,
    pub applicability_profile_sha256: String,
    pub risk_classification_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimModelObligationMappingReceiptV0_1 {
    pub verification_status: ModelObligationReceiptStatusV0_1,
    pub owner_namespace: String,
    pub claim_id: String,
    pub decision_context_sha256: String,
    pub configuration_ref: String,
    pub claim_specification_semantic_sha256: String,
    pub obligation_profile_sha256: String,
    pub obligation_manifest_sha256: String,
    pub model_evidence_ref: String,
    pub model_evidence_record_sha256: String,
    pub model_credibility_cut_sha256: String,
    pub applicability_mapping_sha256: String,
    pub metric_strata_mapping_sha256: String,
    pub uncertainty_mapping_sha256: String,
    /// Exact uncertainty treatment and confidence from the claim specification.
    pub uncertainty_treatment: String,
    pub uncertainty_method_ref: String,
    pub uncertainty_confidence_level_ppm: Option<u32>,
    pub receipt_sha256: String,
    pub receiver_first_seen_at_unix_ms: u64,
    pub effective_from_unix_ms: u64,
    pub effective_until_unix_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimModelObligationBindingInputV0_1<'a> {
    pub schema: String,
    pub requirement_profile: RegisteredClaimRequirementProfileV0_1,
    pub evidence_binding_input: &'a ClaimObligationEvidenceBindingInputV0_1<'a>,
    pub model_credibility_cut: &'a ModelCredibilityCutV0_1,
    pub applicability_mapping: &'a ModelApplicabilityMappingEntryV0_1,
    pub metric_strata_mappings: &'a [ModelMetricStratumMappingEntryV0_1],
    pub uncertainty_mappings: &'a [ModelUncertaintyMappingEntryV0_1],
    pub mapping_receipt: Option<&'a ClaimModelObligationMappingReceiptV0_1>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoundMetricStratumV0_1 {
    pub obligation_id: String,
    pub claim_stratum_id: String,
    pub population_manifest_sha256: String,
    pub metric_id: String,
    pub model_stratum_ref: String,
    pub report_sha256: String,
    pub uncertainty_report_sha256: String,
    pub sample_count: u64,
    pub adverse_count: u64,
    pub status: String,
    pub disposition: ModelObligationDispositionV0_1,
    pub reason_codes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoundModelUncertaintyV0_1 {
    pub obligation_id: String,
    pub method_ref: String,
    pub treatment: String,
    pub confidence_level_ppm: Option<u32>,
    pub component: String,
    pub method_profile_sha256: String,
    pub report_sha256: String,
    pub status: String,
    pub disposition: ModelObligationDispositionV0_1,
    pub reason_codes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoundModelApplicabilityV0_1 {
    pub obligation_id: String,
    pub model_ref: String,
    pub model_artifact_sha256: String,
    pub solver_configuration_sha256: String,
    pub operating_envelope_ref: String,
    pub applicability_profile_sha256: String,
    pub risk_classification_sha256: String,
    pub domain_coverage_status: String,
    pub disposition: ModelObligationDispositionV0_1,
    pub reason_codes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClaimModelObligationBindingAssessmentV0_1 {
    pub disposition: ModelObligationDispositionV0_1,
    pub claim_id: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub claim_specification_semantic_sha256: String,
    pub obligation_profile_sha256: String,
    pub obligation_manifest_sha256: String,
    pub model_evidence_ref: String,
    pub model_evidence_record_sha256: String,
    pub model_credibility_cut_sha256: String,
    pub mapping_receipt_sha256: String,
    pub applicability: Option<BoundModelApplicabilityV0_1>,
    pub metric_strata: Vec<BoundMetricStratumV0_1>,
    pub uncertainty_components: Vec<BoundModelUncertaintyV0_1>,
    pub unassessed_obligation_ids: Vec<String>,
    pub complete_claim_assurance_state: bool,
    pub assurance_state_mutated: bool,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub physical_work_authorized: bool,
    pub reason_codes: Vec<String>,
}

#[derive(Serialize)]
struct ApplicabilityMappingEnvelopeV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    claim_id: &'a str,
    decision_context_sha256: &'a str,
    claim_specification_semantic_sha256: &'a str,
    obligation_profile_sha256: &'a str,
    obligation_manifest_sha256: &'a str,
    model_credibility_cut_sha256: &'a str,
    entry: &'a ModelApplicabilityMappingEntryV0_1,
}

#[derive(Serialize)]
struct MetricMappingManifestEnvelopeV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    claim_id: &'a str,
    decision_context_sha256: &'a str,
    claim_specification_semantic_sha256: &'a str,
    obligation_profile_sha256: &'a str,
    obligation_manifest_sha256: &'a str,
    model_credibility_cut_sha256: &'a str,
    entries: Vec<&'a ModelMetricStratumMappingEntryV0_1>,
}

#[derive(Serialize)]
struct UncertaintyMappingManifestEnvelopeV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    claim_id: &'a str,
    decision_context_sha256: &'a str,
    claim_specification_semantic_sha256: &'a str,
    obligation_profile_sha256: &'a str,
    obligation_manifest_sha256: &'a str,
    model_credibility_cut_sha256: &'a str,
    uncertainty_method_ref: &'a str,
    uncertainty_treatment: &'a str,
    confidence_level_ppm: Option<u32>,
    entries: Vec<&'a ModelUncertaintyMappingEntryV0_1>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

fn valid_identifier(value: &str) -> bool {
    !value.trim().is_empty()
        && value == value.trim()
        && value.bytes().all(|byte| byte.is_ascii_graphic())
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn uncertainty_component_name(component: UncertaintyComponentKind) -> &'static str {
    match component {
        UncertaintyComponentKind::ObservationNoise => "observation_noise",
        UncertaintyComponentKind::MeasurementUncertainty => "measurement_uncertainty",
        UncertaintyComponentKind::ParameterUncertainty => "parameter_uncertainty",
        UncertaintyComponentKind::StructuralModelDiscrepancy => "structural_model_discrepancy",
        UncertaintyComponentKind::EnvironmentalUncertainty => "environmental_uncertainty",
    }
}

fn domain_coverage_name(status: ModelDomainCoverageStatus) -> &'static str {
    match status {
        ModelDomainCoverageStatus::Covered => "covered",
        ModelDomainCoverageStatus::NotCovered => "not_covered",
        ModelDomainCoverageStatus::Indeterminate => "indeterminate",
        ModelDomainCoverageStatus::Unverified => "unverified",
    }
}

fn valid_interval(from: u64, until: u64) -> bool {
    from < until
}

fn interval_contains_instant(from: u64, until: u64, instant: u64) -> bool {
    valid_interval(from, until) && from <= instant && instant < until
}

fn find_obligation<'a>(
    profile: &'a DerivedClaimObligationProfileV0_1,
    obligation_id: &str,
) -> Option<&'a super::claim_obligation_profile_v0_1::DerivedClaimObligationV0_1> {
    profile
        .obligations
        .iter()
        .find(|item| item.obligation_id == obligation_id)
}

pub fn compute_model_applicability_mapping_sha256_v0_1(
    claim_id: &str,
    context_sha: &str,
    semantic_sha: &str,
    profile: &DerivedClaimObligationProfileV0_1,
    model_cut_sha: &str,
    entry: &ModelApplicabilityMappingEntryV0_1,
) -> Result<String, String> {
    let envelope = ApplicabilityMappingEnvelopeV0_1 {
        schema: "AeroModelApplicabilityMappingManifestV0_1",
        canonicalization_profile: "rust-serde-json-struct-order-v1",
        claim_id,
        decision_context_sha256: context_sha,
        claim_specification_semantic_sha256: semantic_sha,
        obligation_profile_sha256: &profile.profile_sha256,
        obligation_manifest_sha256: &profile.obligation_manifest_sha256,
        model_credibility_cut_sha256: model_cut_sha,
        entry,
    };
    serde_json::to_vec(&envelope)
        .map(|bytes| sha256_hex(&bytes))
        .map_err(|_| "MODEL_APPLICABILITY_MAPPING_SERIALIZATION_FAILED".to_owned())
}

pub fn compute_model_metric_strata_mapping_sha256_v0_1(
    claim_id: &str,
    context_sha: &str,
    semantic_sha: &str,
    profile: &DerivedClaimObligationProfileV0_1,
    model_cut_sha: &str,
    entries: &[ModelMetricStratumMappingEntryV0_1],
) -> Result<String, String> {
    let mut ordered = entries.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| {
        left.metric_id
            .cmp(&right.metric_id)
            .then_with(|| left.model_stratum_ref.cmp(&right.model_stratum_ref))
    });
    let envelope = MetricMappingManifestEnvelopeV0_1 {
        schema: "AeroModelMetricStrataMappingManifestV0_1",
        canonicalization_profile: "rust-serde-json-struct-order-v1",
        claim_id,
        decision_context_sha256: context_sha,
        claim_specification_semantic_sha256: semantic_sha,
        obligation_profile_sha256: &profile.profile_sha256,
        obligation_manifest_sha256: &profile.obligation_manifest_sha256,
        model_credibility_cut_sha256: model_cut_sha,
        entries: ordered,
    };
    serde_json::to_vec(&envelope)
        .map(|bytes| sha256_hex(&bytes))
        .map_err(|_| "MODEL_METRIC_STRATA_MAPPING_SERIALIZATION_FAILED".to_owned())
}

fn uncertainty_treatment_v0_1_as_str(
    treatment: super::claim_specification_v0_1::UncertaintyTreatmentV0_1,
) -> &'static str {
    use super::claim_specification_v0_1::UncertaintyTreatmentV0_1 as Treatment;
    match treatment {
        Treatment::PointEstimate => "point_estimate",
        Treatment::DeterministicUpperBound => "deterministic_upper_bound",
        Treatment::DeterministicLowerBound => "deterministic_lower_bound",
        Treatment::StatisticalUpperConfidenceBound => "statistical_upper_confidence_bound",
        Treatment::StatisticalLowerConfidenceBound => "statistical_lower_confidence_bound",
        Treatment::IntervalEnclosure => "interval_enclosure",
    }
}

pub fn compute_model_uncertainty_mapping_sha256_v0_1(
    claim_id: &str,
    context_sha: &str,
    semantic_sha: &str,
    profile: &DerivedClaimObligationProfileV0_1,
    model_cut_sha: &str,
    uncertainty_method_ref: &str,
    uncertainty_treatment: &str,
    confidence_level_ppm: Option<u32>,
    entries: &[ModelUncertaintyMappingEntryV0_1],
) -> Result<String, String> {
    let mut ordered = entries.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|entry| entry.component);
    let envelope = UncertaintyMappingManifestEnvelopeV0_1 {
        schema: "AeroModelUncertaintyMappingManifestV0_1",
        canonicalization_profile: "rust-serde-json-struct-order-v1",
        claim_id,
        decision_context_sha256: context_sha,
        claim_specification_semantic_sha256: semantic_sha,
        obligation_profile_sha256: &profile.profile_sha256,
        obligation_manifest_sha256: &profile.obligation_manifest_sha256,
        model_credibility_cut_sha256: model_cut_sha,
        uncertainty_method_ref,
        uncertainty_treatment,
        confidence_level_ppm,
        entries: ordered,
    };
    serde_json::to_vec(&envelope)
        .map(|bytes| sha256_hex(&bytes))
        .map_err(|_| "MODEL_UNCERTAINTY_MAPPING_SERIALIZATION_FAILED".to_owned())
}

fn validate_model_receipt(
    receipt: Option<&ClaimModelObligationMappingReceiptV0_1>,
    owner_namespace: &str,
    spec: &ClaimSpecificationV0_1,
    profile: &DerivedClaimObligationProfileV0_1,
    model_cut: &ModelCredibilityCutV0_1,
    model_cut_sha: &str,
    context_sha: &str,
    semantic_sha: &str,
    applicability_sha: &str,
    metric_sha: &str,
    uncertainty_sha: &str,
    cutoff: u64,
) -> BTreeSet<String> {
    let mut errors = BTreeSet::new();
    let Some(receipt) = receipt else {
        errors.insert("MODEL_OBLIGATION_MAPPING_RECEIPT_MISSING".to_owned());
        return errors;
    };
    match receipt.verification_status {
        ModelObligationReceiptStatusV0_1::Verified => {}
        ModelObligationReceiptStatusV0_1::Unverified => {
            errors.insert("MODEL_OBLIGATION_MAPPING_RECEIPT_NOT_UPSTREAM_VERIFIED".to_owned());
        }
        ModelObligationReceiptStatusV0_1::Failed => {
            errors.insert("MODEL_OBLIGATION_MAPPING_RECEIPT_VERIFICATION_FAILED".to_owned());
        }
    }
    if !valid_identifier(&receipt.owner_namespace)
        || !valid_sha256(&receipt.receipt_sha256)
        || receipt.owner_namespace != owner_namespace
        || receipt.claim_id != spec.claim_id
        || receipt.configuration_ref != spec.configuration_ref
        || receipt.decision_context_sha256 != context_sha
        || receipt.claim_specification_semantic_sha256 != semantic_sha
        || receipt.obligation_profile_sha256 != profile.profile_sha256
        || receipt.obligation_manifest_sha256 != profile.obligation_manifest_sha256
        || receipt.model_evidence_ref != model_cut.evidence_ref
        || receipt.model_evidence_record_sha256 != model_cut_sha
        || receipt.model_credibility_cut_sha256 != model_cut_sha
        || receipt.applicability_mapping_sha256 != applicability_sha
        || receipt.metric_strata_mapping_sha256 != metric_sha
        || receipt.uncertainty_mapping_sha256 != uncertainty_sha
        || receipt.uncertainty_treatment
            != uncertainty_treatment_v0_1_as_str(spec.uncertainty.treatment)
        || receipt.uncertainty_method_ref != spec.uncertainty.method_ref
        || receipt.uncertainty_confidence_level_ppm != spec.uncertainty.confidence_level_ppm
    {
        errors.insert("MODEL_OBLIGATION_MAPPING_RECEIPT_SCOPE_OR_COMMITMENT_MISMATCH".to_owned());
    }
    if receipt.receiver_first_seen_at_unix_ms > cutoff {
        errors.insert("MODEL_OBLIGATION_MAPPING_RECEIPT_NOT_KNOWN_AT_CUTOFF".to_owned());
    }
    if !interval_contains_instant(
        receipt.effective_from_unix_ms,
        receipt.effective_until_unix_ms,
        cutoff,
    ) {
        errors.insert("MODEL_OBLIGATION_MAPPING_RECEIPT_NOT_EFFECTIVE_AT_CUTOFF".to_owned());
    }
    errors
}

fn classify_metric_status(
    status: MetricStratumStatus,
) -> (ModelObligationDispositionV0_1, &'static str) {
    match status {
        MetricStratumStatus::WithinDeclaredProfile => (
            ModelObligationDispositionV0_1::Bound,
            "METRIC_STRATUM_WITHIN_DECLARED_PROFILE",
        ),
        MetricStratumStatus::OutsideDeclaredProfile => (
            ModelObligationDispositionV0_1::OutOfScope,
            "METRIC_STRATUM_OUTSIDE_DECLARED_PROFILE",
        ),
        MetricStratumStatus::Indeterminate => (
            ModelObligationDispositionV0_1::Incomplete,
            "METRIC_STRATUM_INDETERMINATE",
        ),
        MetricStratumStatus::Unverified => (
            ModelObligationDispositionV0_1::Unverified,
            "METRIC_STRATUM_UNVERIFIED",
        ),
    }
}

fn classify_uncertainty_status(
    status: UncertaintyEvidenceStatus,
) -> (ModelObligationDispositionV0_1, &'static str) {
    match status {
        UncertaintyEvidenceStatus::Characterized => (
            ModelObligationDispositionV0_1::Bound,
            "UNCERTAINTY_COMPONENT_CHARACTERIZED",
        ),
        UncertaintyEvidenceStatus::Uncharacterized => (
            ModelObligationDispositionV0_1::Incomplete,
            "UNCERTAINTY_COMPONENT_UNCHARACTERIZED",
        ),
        UncertaintyEvidenceStatus::Unverified => (
            ModelObligationDispositionV0_1::Unverified,
            "UNCERTAINTY_COMPONENT_UNVERIFIED",
        ),
    }
}

/// Bind one ModelCredibilityCut to the exact model-validation evidence record
/// already established by the source-bound evidence-class adapter.
pub fn bind_claim_model_obligations_v0_1(
    input: ClaimModelObligationBindingInputV0_1<'_>,
) -> ClaimModelObligationBindingAssessmentV0_1 {
    let spec = input.evidence_binding_input.claim_specification;
    let context = input.evidence_binding_input.decision_context;
    let model = input.model_credibility_cut;
    let reject = |reason: &str| ClaimModelObligationBindingAssessmentV0_1 {
        disposition: ModelObligationDispositionV0_1::Rejected,
        claim_id: spec.claim_id.clone(),
        configuration_ref: spec.configuration_ref.clone(),
        decision_context_sha256: String::new(),
        claim_specification_semantic_sha256: String::new(),
        obligation_profile_sha256: String::new(),
        obligation_manifest_sha256: String::new(),
        model_evidence_ref: model.evidence_ref.clone(),
        model_evidence_record_sha256: String::new(),
        model_credibility_cut_sha256: String::new(),
        mapping_receipt_sha256: input
            .mapping_receipt
            .map(|r| r.receipt_sha256.clone())
            .unwrap_or_default(),
        applicability: None,
        metric_strata: Vec::new(),
        uncertainty_components: Vec::new(),
        unassessed_obligation_ids: Vec::new(),
        complete_claim_assurance_state: false,
        assurance_state_mutated: false,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        reason_codes: vec![reason.to_owned()],
    };

    if input.schema != CLAIM_MODEL_OBLIGATION_BINDING_SCHEMA_V0_1 {
        return reject("MODEL_OBLIGATION_BINDING_SCHEMA_INVALID");
    }
    if input.requirement_profile != input.evidence_binding_input.requirement_profile {
        return reject("MODEL_OBLIGATION_REQUIREMENT_PROFILE_MISMATCH");
    }

    let evidence_binding =
        bind_claim_obligation_evidence_v0_1(input.evidence_binding_input.clone());
    if evidence_binding.disposition != ClaimObligationEvidenceBindingDispositionV0_1::Bound {
        return reject("MODEL_OBLIGATION_UPSTREAM_EVIDENCE_BINDING_NOT_BOUND");
    }

    let semantic_sha = match spec.compute_semantic_sha256() {
        Ok(value) => value,
        Err(_) => return reject("MODEL_OBLIGATION_CLAIM_SPECIFICATION_INVALID"),
    };
    let context_sha = match context.compute_sha256() {
        Ok(value) => value,
        Err(_) => return reject("MODEL_OBLIGATION_DECISION_CONTEXT_INVALID"),
    };
    if evidence_binding.claim_specification_semantic_sha256 != semantic_sha
        || evidence_binding.decision_context_sha256 != context_sha
    {
        return reject("MODEL_OBLIGATION_UPSTREAM_BINDING_SCOPE_MISMATCH");
    }

    let profile_assessment = derive_claim_obligation_profile_v0_1(spec, input.requirement_profile);
    let Some(profile) = profile_assessment.profile else {
        return reject("MODEL_OBLIGATION_PROFILE_NOT_DERIVED");
    };

    let model_cut_sha = match model.compute_sha256() {
        Ok(value) => value,
        Err(_) => return reject("MODEL_OBLIGATION_MODEL_CUT_INVALID"),
    };
    let mut reasons = BTreeSet::new();
    if model.package_status == ModelPackageStatus::Rejected {
        reasons.insert("MODEL_CREDIBILITY_PACKAGE_REJECTED".to_owned());
    }
    if model.split_integrity_status == SplitIntegrityStatus::LeakageDetected {
        reasons.insert("MODEL_CREDIBILITY_CONFIRMATORY_SPLIT_LEAKAGE_REJECTED".to_owned());
    } else if model.split_integrity_status == SplitIntegrityStatus::Unverified {
        reasons.insert("MODEL_CREDIBILITY_CONFIRMATORY_SPLIT_UNVERIFIED".to_owned());
    }
    for (code, condition) in [
        (
            "MODEL_OBLIGATION_CLAIM_ID_MISMATCH",
            model.claim_id != spec.claim_id,
        ),
        (
            "MODEL_OBLIGATION_CONFIGURATION_MISMATCH",
            model.configuration_ref != context.configuration_ref,
        ),
        (
            "MODEL_OBLIGATION_OPERATING_ENVELOPE_MISMATCH",
            model.operating_envelope_ref != context.operating_envelope_ref,
        ),
        (
            "MODEL_OBLIGATION_APPLICABILITY_PROFILE_MISMATCH",
            model.applicability_profile_sha256 != context.model_applicability_profile_sha256,
        ),
        (
            "MODEL_OBLIGATION_RISK_CLASSIFICATION_MISMATCH",
            model.risk_classification_sha256 != context.risk_classification_sha256,
        ),
    ] {
        if condition {
            reasons.insert(code.to_owned());
        }
    }

    let evidence_record = evidence_binding
        .evidence_class_obligations
        .iter()
        .find(|obligation| obligation.evidence_class == "evidence-class:model-validation")
        .and_then(|obligation| {
            obligation
                .evidence_records
                .iter()
                .find(|record| record.evidence_ref == model.evidence_ref)
        });
    let Some(evidence_record) = evidence_record else {
        reasons.insert(
            "MODEL_OBLIGATION_SOURCE_RECORD_NOT_BOUND_AS_MODEL_VALIDATION_EVIDENCE".to_owned(),
        );
        return reject("MODEL_OBLIGATION_SOURCE_RECORD_NOT_BOUND_AS_MODEL_VALIDATION_EVIDENCE");
    };
    if evidence_record.evidence_record_sha256 != model_cut_sha {
        reasons.insert("MODEL_OBLIGATION_MODEL_CUT_DIGEST_DIFFERS_FROM_SOURCE_RECORD".to_owned());
    }
    if evidence_record.admission_state != "ADMITTED"
        || evidence_record.integrity_state != EvidenceBindingIntegrityStateV0_1::Verified
        || evidence_record.producer_authority_state
            != EvidenceProducerAuthorityStateV0_1::Authorized
        || evidence_record.temporal_state != EvidenceTemporalStateV0_1::KnownAtCutoff
        || evidence_record.effectivity_state
            != EvidenceEffectivityStateV0_1::CoversAcquisitionInterval
        || !evidence_record.reason_codes.is_empty()
    {
        reasons.insert("MODEL_OBLIGATION_SOURCE_RECORD_NOT_ADMITTED".to_owned());
    }

    let applicability_obligation = match find_obligation(&profile, "model-applicability") {
        Some(value) => value,
        None => return reject("MODEL_OBLIGATION_APPLICABILITY_REQUIREMENT_NOT_DERIVED"),
    };
    let applicability_entry = input.applicability_mapping;
    if applicability_entry.obligation_id != applicability_obligation.obligation_id
        || applicability_entry.requirement_source_ref
            != applicability_obligation.requirement_source_ref
        || applicability_entry.model_ref != model.model_ref
        || applicability_entry.model_artifact_sha256 != model.model_artifact_sha256
        || applicability_entry.solver_configuration_sha256 != model.solver_configuration_sha256
        || applicability_entry.operating_envelope_ref != spec.operating_envelope_ref
        || applicability_entry.applicability_profile_sha256
            != context.model_applicability_profile_sha256
        || applicability_entry.risk_classification_sha256 != context.risk_classification_sha256
    {
        reasons.insert("MODEL_APPLICABILITY_MAPPING_SCOPE_MISMATCH".to_owned());
    }

    let metric_sha = compute_model_metric_strata_mapping_sha256_v0_1(
        &spec.claim_id,
        &context_sha,
        &semantic_sha,
        &profile,
        &model_cut_sha,
        input.metric_strata_mappings,
    )
    .unwrap_or_default();
    let uncertainty_sha = compute_model_uncertainty_mapping_sha256_v0_1(
        &spec.claim_id,
        &context_sha,
        &semantic_sha,
        &profile,
        &model_cut_sha,
        &spec.uncertainty.method_ref,
        uncertainty_treatment_v0_1_as_str(spec.uncertainty.treatment),
        spec.uncertainty.confidence_level_ppm,
        input.uncertainty_mappings,
    )
    .unwrap_or_default();

    let mut metric_entries = Vec::new();
    let mut seen_metric_pairs = BTreeSet::new();
    let required_model_pairs = model
        .required_metric_strata
        .iter()
        .map(|pair| (pair.metric_id.as_str(), pair.stratum_ref.as_str()))
        .collect::<BTreeSet<_>>();
    let mut claim_strata_covered = BTreeSet::new();
    let mut metric_dispositions = Vec::new();
    for entry in input.metric_strata_mappings {
        let Some(obligation) = find_obligation(&profile, &entry.obligation_id) else {
            reasons.insert("MODEL_METRIC_MAPPING_OBLIGATION_NOT_DERIVED".to_owned());
            continue;
        };
        if obligation.kind != ObligationKindV0_1::ModelCredibility
            || obligation.requirement_source_ref != entry.requirement_source_ref
            || !entry.obligation_id.starts_with("model-credibility:")
        {
            reasons.insert("MODEL_METRIC_MAPPING_REQUIREMENT_SOURCE_MISMATCH".to_owned());
            continue;
        }
        let Some(stratum) = spec
            .population
            .required_strata
            .iter()
            .find(|s| s.stratum_id == entry.claim_stratum_id)
        else {
            reasons.insert("MODEL_METRIC_MAPPING_CLAIM_STRATUM_UNKNOWN".to_owned());
            continue;
        };
        let expected_scoped_ref = format!(
            "{}|{}|{}",
            spec.population.population_ref, stratum.dimension_ref, stratum.level_ref
        );
        if entry.obligation_id != format!("model-credibility:{}", stratum.stratum_id)
            || entry.population_manifest_sha256 != spec.population.population_manifest_sha256
            || !required_model_pairs
                .contains(&(entry.metric_id.as_str(), entry.model_stratum_ref.as_str()))
            || !seen_metric_pairs
                .insert((entry.metric_id.as_str(), entry.model_stratum_ref.as_str()))
            || obligation.scoped_subject_ref != expected_scoped_ref
        {
            reasons.insert("MODEL_METRIC_MAPPING_SCOPE_OR_DUPLICATE_MISMATCH".to_owned());
        } else {
            claim_strata_covered.insert(stratum.stratum_id.as_str());
        }
        let report = model
            .metric_stratum_reports
            .iter()
            .find(|r| r.metric_id == entry.metric_id && r.stratum_ref == entry.model_stratum_ref);
        match report {
            None => {
                reasons.insert("MODEL_METRIC_MAPPING_REPORT_MISSING".to_owned());
            }
            Some(report) => {
                if report.population_manifest_sha256 != spec.population.population_manifest_sha256 {
                    reasons.insert("MODEL_METRIC_REPORT_POPULATION_MANIFEST_MISMATCH".to_owned());
                }
                let (disposition, reason) = classify_metric_status(report.status);
                metric_dispositions.push(disposition);
                metric_entries.push(BoundMetricStratumV0_1 {
                    obligation_id: entry.obligation_id.clone(),
                    claim_stratum_id: entry.claim_stratum_id.clone(),
                    population_manifest_sha256: report.population_manifest_sha256.clone(),
                    metric_id: report.metric_id.clone(),
                    model_stratum_ref: report.stratum_ref.clone(),
                    report_sha256: report.report_sha256.clone(),
                    uncertainty_report_sha256: report.uncertainty_report_sha256.clone(),
                    sample_count: report.sample_count,
                    adverse_count: report.adverse_count,
                    status: format!("{:?}", report.status),
                    disposition,
                    reason_codes: vec![reason.to_owned()],
                });
            }
        }
    }
    if seen_metric_pairs != required_model_pairs
        || claim_strata_covered.len() != spec.population.required_strata.len()
    {
        reasons.insert("MODEL_METRIC_MAPPING_DERIVED_STRATA_SET_INCOMPLETE".to_owned());
    }

    let mut uncertainty_entries = Vec::new();
    let mut seen_uncertainty = BTreeSet::new();
    let required_uncertainty = model
        .required_uncertainty_components
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    let uncertainty_obligation = match find_obligation(&profile, "model-uncertainty") {
        Some(value) => value,
        None => return reject("MODEL_OBLIGATION_UNCERTAINTY_REQUIREMENT_NOT_DERIVED"),
    };
    for entry in input.uncertainty_mappings {
        if entry.obligation_id != uncertainty_obligation.obligation_id
            || entry.requirement_source_ref != uncertainty_obligation.requirement_source_ref
            || entry.uncertainty_method_ref != spec.uncertainty.method_ref
            || !required_uncertainty.contains(&entry.component)
            || !seen_uncertainty.insert(entry.component)
        {
            reasons.insert("MODEL_UNCERTAINTY_MAPPING_SCOPE_OR_DUPLICATE_MISMATCH".to_owned());
            continue;
        }
        let component = model
            .uncertainty_components
            .iter()
            .find(|item| item.component == entry.component);
        match component {
            None => {
                reasons.insert("MODEL_UNCERTAINTY_MAPPING_COMPONENT_MISSING".to_owned());
            }
            Some(component) => {
                if component.method_profile_sha256 != entry.method_profile_sha256
                    || component.report_sha256 != entry.report_sha256
                {
                    reasons.insert("MODEL_UNCERTAINTY_MAPPING_REPORT_MISMATCH".to_owned());
                }
                let (disposition, reason) = classify_uncertainty_status(component.status);
                uncertainty_entries.push(BoundModelUncertaintyV0_1 {
                    obligation_id: entry.obligation_id.clone(),
                    method_ref: spec.uncertainty.method_ref.clone(),
                    treatment: uncertainty_treatment_v0_1_as_str(spec.uncertainty.treatment)
                        .to_owned(),
                    confidence_level_ppm: spec.uncertainty.confidence_level_ppm,
                    component: uncertainty_component_name(component.component).to_owned(),
                    method_profile_sha256: component.method_profile_sha256.clone(),
                    report_sha256: component.report_sha256.clone(),
                    status: format!("{:?}", component.status),
                    disposition,
                    reason_codes: vec![reason.to_owned()],
                });
            }
        }
    }
    if seen_uncertainty != required_uncertainty {
        reasons.insert("MODEL_UNCERTAINTY_MAPPING_REQUIRED_COMPONENT_SET_INCOMPLETE".to_owned());
    }

    metric_entries.sort_by(|left, right| {
        left.metric_id
            .cmp(&right.metric_id)
            .then_with(|| left.model_stratum_ref.cmp(&right.model_stratum_ref))
    });
    uncertainty_entries.sort_by(|left, right| left.component.cmp(&right.component));

    let applicability_disposition = match model.domain_coverage_status {
        ModelDomainCoverageStatus::Covered => ModelObligationDispositionV0_1::Bound,
        ModelDomainCoverageStatus::NotCovered => ModelObligationDispositionV0_1::OutOfScope,
        ModelDomainCoverageStatus::Indeterminate => ModelObligationDispositionV0_1::Incomplete,
        ModelDomainCoverageStatus::Unverified => ModelObligationDispositionV0_1::Unverified,
    };
    let mut applicability_reasons = Vec::new();
    if applicability_disposition != ModelObligationDispositionV0_1::Bound {
        applicability_reasons.push(format!(
            "MODEL_DOMAIN_COVERAGE_{}",
            model.domain_coverage_status.as_str().to_ascii_uppercase()
        ));
    }
    let applicability_result = BoundModelApplicabilityV0_1 {
        obligation_id: applicability_obligation.obligation_id.clone(),
        model_ref: model.model_ref.clone(),
        model_artifact_sha256: model.model_artifact_sha256.clone(),
        solver_configuration_sha256: model.solver_configuration_sha256.clone(),
        operating_envelope_ref: model.operating_envelope_ref.clone(),
        applicability_profile_sha256: model.applicability_profile_sha256.clone(),
        risk_classification_sha256: model.risk_classification_sha256.clone(),
        domain_coverage_status: domain_coverage_name(model.domain_coverage_status).to_owned(),
        disposition: applicability_disposition,
        reason_codes: applicability_reasons,
    };

    let reasons_from_model = model.reviewability_blockers();
    reasons.extend(reasons_from_model);

    let applicability_sha = compute_model_applicability_mapping_sha256_v0_1(
        &spec.claim_id,
        &context_sha,
        &semantic_sha,
        &profile,
        &model_cut_sha,
        applicability_entry,
    )
    .unwrap_or_default();
    let receipt_errors = validate_model_receipt(
        input.mapping_receipt,
        evidence_record.owner_namespace.as_str(),
        spec,
        &profile,
        model,
        &model_cut_sha,
        &context_sha,
        &semantic_sha,
        &applicability_sha,
        &metric_sha,
        &uncertainty_sha,
        context.as_known_at_unix_ms,
    );
    reasons.extend(receipt_errors.iter().cloned());

    let mut unassessed = profile
        .obligations
        .iter()
        .filter(|obligation| {
            !matches!(
                obligation.kind,
                ObligationKindV0_1::EvidenceIntegrity
                    | ObligationKindV0_1::ModelCredibility
                    | ObligationKindV0_1::ModelApplicability
            )
        })
        .map(|obligation| obligation.obligation_id.clone())
        .collect::<Vec<_>>();
    unassessed.sort();

    let mut dispositions = Vec::new();
    dispositions.push(applicability_disposition);
    dispositions.extend(metric_dispositions);
    dispositions.extend(uncertainty_entries.iter().map(|entry| entry.disposition));
    let has_rejecting_reason = reasons.iter().any(|reason| {
        reason.contains("MISMATCH")
            || reason.contains("INVALID")
            || reason.contains("DUPLICATE")
            || reason.contains("NOT_DERIVED")
            || reason.contains("FAILED")
            || reason.contains("REJECTED")
    });
    let has_unverified_reason = reasons.iter().any(|reason| {
        reason.contains("UNVERIFIED") || reason.contains("NOT_KNOWN") || reason.contains("UNKNOWN")
    });
    let overall = if has_rejecting_reason
        || dispositions.contains(&ModelObligationDispositionV0_1::Rejected)
    {
        ModelObligationDispositionV0_1::Rejected
    } else if dispositions.contains(&ModelObligationDispositionV0_1::OutOfScope) {
        ModelObligationDispositionV0_1::OutOfScope
    } else if has_unverified_reason
        || dispositions.contains(&ModelObligationDispositionV0_1::Unverified)
    {
        ModelObligationDispositionV0_1::Unverified
    } else if reasons.len() > 0
        || dispositions.contains(&ModelObligationDispositionV0_1::Incomplete)
    {
        ModelObligationDispositionV0_1::Incomplete
    } else {
        ModelObligationDispositionV0_1::Bound
    };

    ClaimModelObligationBindingAssessmentV0_1 {
        disposition: overall,
        claim_id: spec.claim_id.clone(),
        configuration_ref: spec.configuration_ref.clone(),
        decision_context_sha256: context_sha,
        claim_specification_semantic_sha256: semantic_sha,
        obligation_profile_sha256: profile.profile_sha256,
        obligation_manifest_sha256: profile.obligation_manifest_sha256,
        model_evidence_ref: model.evidence_ref.clone(),
        model_evidence_record_sha256: evidence_record.evidence_record_sha256.clone(),
        model_credibility_cut_sha256: model_cut_sha,
        mapping_receipt_sha256: input
            .mapping_receipt
            .map(|r| r.receipt_sha256.clone())
            .unwrap_or_default(),
        applicability: Some(applicability_result),
        metric_strata: metric_entries,
        uncertainty_components: uncertainty_entries,
        unassessed_obligation_ids: unassessed,
        complete_claim_assurance_state: false,
        assurance_state_mutated: false,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        reason_codes: reasons.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim_assurance_gate_v0_1::RequiredEvidenceAdmission;
    use crate::claim_obligation_evidence_binding_v0_1::{
        ClaimObligationEvidenceBindingInputV0_1, compute_evidence_mapping_manifest_sha256_v0_1,
        compute_owner_evidence_source_receipt_manifest_sha256_v0_1,
    };
    use crate::decision_context_v0_1::compute_required_evidence_manifest_sha256;
    use crate::owner_evidence_cut_v0_1::OwnerEvidenceCutV0_1;
    use sha2::{Digest, Sha256};

    const SPECIFICATION_FIXTURE: &str = include_str!(
        "../../../../docs/research/aviation/examples/aero_claim_specification_v0_1.json"
    );

    #[derive(Clone)]
    struct Case {
        raw: Vec<u8>,
        spec: ClaimSpecificationV0_1,
        context: DecisionContextV0_1,
        owner_cut: OwnerEvidenceCutV0_1,
        admissions: Vec<RequiredEvidenceAdmission>,
        evidence_mapping_entries: Vec<super::super::claim_obligation_evidence_binding_v0_1::ClaimObligationEvidenceMappingEntryV0_1>,
        evidence_mapping_receipt: super::super::claim_obligation_evidence_binding_v0_1::ClaimObligationEvidenceMappingReceiptV0_1,
        source_receipts: Vec<super::super::claim_obligation_evidence_binding_v0_1::OwnerEvidenceSourceReceiptV0_1>,
        model: ModelCredibilityCutV0_1,
        applicability_mapping: ModelApplicabilityMappingEntryV0_1,
        metric_mappings: Vec<ModelMetricStratumMappingEntryV0_1>,
        uncertainty_mappings: Vec<ModelUncertaintyMappingEntryV0_1>,
        model_mapping_receipt: ClaimModelObligationMappingReceiptV0_1,
    }

    fn sha256(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .join("")
    }

    fn build_case(
        metric_status: MetricStratumStatus,
        uncertainty_status: UncertaintyEvidenceStatus,
        domain_status: ModelDomainCoverageStatus,
        package_status: ModelPackageStatus,
        split_status: SplitIntegrityStatus,
    ) -> Case {
        let (
            raw,
            spec,
            mut context,
            mut owner_cut,
            mut admissions,
            evidence_mapping_entries,
            mut evidence_mapping_receipt,
            mut source_receipts,
        ) = crate::claim_obligation_evidence_binding_v0_1::tests::build_case();

        let mut model = crate::model_credibility_cut_v0_1::tests::fixture();
        model.claim_id = spec.claim_id.clone();
        model.configuration_ref = spec.configuration_ref.clone();
        model.operating_envelope_ref = spec.operating_envelope_ref.clone();
        model.applicability_profile_sha256 = context.model_applicability_profile_sha256.clone();
        model.risk_classification_sha256 = context.risk_classification_sha256.clone();
        model.package_status = package_status;
        model.split_integrity_status = split_status;
        model.domain_coverage_status = domain_status;

        let model_evidence_ref = evidence_mapping_entries
            .iter()
            .find(|entry| entry.evidence_class == "evidence-class:model-validation")
            .and_then(|entry| entry.evidence_refs.first())
            .expect("claim requires model-validation evidence")
            .clone();
        model.evidence_ref = model_evidence_ref.clone();

        let owner_stratum_refs = [
            "owner-stratum:temperature-ambient",
            "owner-stratum:limit-load",
        ];
        for (index, required) in model.required_metric_strata.iter_mut().enumerate() {
            required.stratum_ref = owner_stratum_refs[index].to_owned();
        }
        for report in &mut model.metric_stratum_reports {
            report.stratum_ref = match report.metric_id.as_str() {
                "prediction_interval_coverage" => owner_stratum_refs[0].to_owned(),
                "out_of_domain_recall" => owner_stratum_refs[1].to_owned(),
                _ => unreachable!("frozen model fixture metric"),
            };
            report.population_manifest_sha256 = spec.population.population_manifest_sha256.clone();
            report.status = metric_status;
        }
        for uncertainty in &mut model.uncertainty_components {
            uncertainty.status = uncertainty_status;
        }
        let model_cut_sha = model.compute_sha256().expect("model cut remains valid");

        let owner_record = owner_cut
            .evidence_records
            .iter_mut()
            .find(|record| record.evidence_ref == model_evidence_ref)
            .expect("model validation source record in owner cut");
        owner_record.record_sha256 = model_cut_sha.clone();
        let source_receipt = source_receipts
            .iter_mut()
            .find(|receipt| receipt.evidence_ref == model_evidence_ref)
            .expect("model validation source receipt");
        source_receipt.evidence_record_sha256 = model_cut_sha.clone();
        owner_cut.receiver_receipt_manifest_sha256 =
            compute_owner_evidence_source_receipt_manifest_sha256_v0_1(&source_receipts)
                .expect("source receipt manifest");
        let owner_cut_sha = owner_cut.compute_sha256().expect("owner cut digest");
        context.evidence_knowledge_cut_sha256 = owner_cut_sha.clone();
        let context_sha = context.compute_sha256().expect("decision context digest");
        for admission in &mut admissions {
            admission.decision_context_sha256 = context_sha.clone();
        }

        let profile = derive_claim_obligation_profile_v0_1(
            &spec,
            RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
        )
        .profile
        .expect("claim obligation profile");
        let semantic_sha = spec
            .compute_semantic_sha256()
            .expect("claim semantic digest");
        let required_refs = admissions
            .iter()
            .map(|admission| admission.evidence_ref.clone())
            .collect::<Vec<_>>();
        let required_manifest_sha = compute_required_evidence_manifest_sha256(&required_refs)
            .expect("required evidence digest");
        let evidence_mapping_sha = compute_evidence_mapping_manifest_sha256_v0_1(
            &spec.claim_id,
            &context_sha,
            &semantic_sha,
            &profile,
            &required_manifest_sha,
            &owner_cut_sha,
            &context.trust_policy_sha256,
            &evidence_mapping_entries,
        )
        .expect("evidence mapping digest");
        evidence_mapping_receipt.decision_context_sha256 = context_sha.clone();
        evidence_mapping_receipt.owner_evidence_cut_sha256 = owner_cut_sha.clone();
        evidence_mapping_receipt.mapping_manifest_sha256 = evidence_mapping_sha;
        evidence_mapping_receipt.claim_specification_semantic_sha256 = semantic_sha.clone();
        evidence_mapping_receipt.obligation_profile_sha256 = profile.profile_sha256.clone();
        evidence_mapping_receipt.obligation_manifest_sha256 =
            profile.obligation_manifest_sha256.clone();

        let applicability_obligation = find_obligation(&profile, "model-applicability")
            .expect("model applicability obligation");
        let applicability_mapping = ModelApplicabilityMappingEntryV0_1 {
            obligation_id: applicability_obligation.obligation_id.clone(),
            requirement_source_ref: applicability_obligation.requirement_source_ref.clone(),
            model_ref: model.model_ref.clone(),
            model_artifact_sha256: model.model_artifact_sha256.clone(),
            solver_configuration_sha256: model.solver_configuration_sha256.clone(),
            operating_envelope_ref: spec.operating_envelope_ref.clone(),
            applicability_profile_sha256: context.model_applicability_profile_sha256.clone(),
            risk_classification_sha256: context.risk_classification_sha256.clone(),
        };

        let metric_mappings = model
            .required_metric_strata
            .iter()
            .map(|metric| {
                let report_index = model
                    .required_metric_strata
                    .iter()
                    .position(|item| item == metric)
                    .expect("metric index");
                let claim_stratum = &spec.population.required_strata[report_index];
                let obligation_id = format!("model-credibility:{}", claim_stratum.stratum_id);
                let obligation = find_obligation(&profile, &obligation_id)
                    .expect("derived model credibility stratum obligation");
                ModelMetricStratumMappingEntryV0_1 {
                    obligation_id,
                    requirement_source_ref: obligation.requirement_source_ref.clone(),
                    claim_stratum_id: claim_stratum.stratum_id.clone(),
                    metric_id: metric.metric_id.clone(),
                    model_stratum_ref: metric.stratum_ref.clone(),
                    population_manifest_sha256: spec.population.population_manifest_sha256.clone(),
                }
            })
            .collect::<Vec<_>>();

        let uncertainty_obligation =
            find_obligation(&profile, "model-uncertainty").expect("model uncertainty obligation");
        let uncertainty_mappings = model
            .required_uncertainty_components
            .iter()
            .map(|component| {
                let evidence = model
                    .uncertainty_components
                    .iter()
                    .find(|item| item.component == *component)
                    .expect("required uncertainty evidence");
                ModelUncertaintyMappingEntryV0_1 {
                    obligation_id: uncertainty_obligation.obligation_id.clone(),
                    requirement_source_ref: uncertainty_obligation.requirement_source_ref.clone(),
                    uncertainty_method_ref: spec.uncertainty.method_ref.clone(),
                    component: *component,
                    method_profile_sha256: evidence.method_profile_sha256.clone(),
                    report_sha256: evidence.report_sha256.clone(),
                }
            })
            .collect::<Vec<_>>();

        let applicability_sha = compute_model_applicability_mapping_sha256_v0_1(
            &spec.claim_id,
            &context_sha,
            &semantic_sha,
            &profile,
            &model_cut_sha,
            &applicability_mapping,
        )
        .expect("applicability mapping digest");
        let metric_sha = compute_model_metric_strata_mapping_sha256_v0_1(
            &spec.claim_id,
            &context_sha,
            &semantic_sha,
            &profile,
            &model_cut_sha,
            &metric_mappings,
        )
        .expect("metric mapping digest");
        let uncertainty_sha = compute_model_uncertainty_mapping_sha256_v0_1(
            &spec.claim_id,
            &context_sha,
            &semantic_sha,
            &profile,
            &model_cut_sha,
            &spec.uncertainty.method_ref,
            uncertainty_treatment_v0_1_as_str(spec.uncertainty.treatment),
            spec.uncertainty.confidence_level_ppm,
            &uncertainty_mappings,
        )
        .expect("uncertainty mapping digest");
        let model_mapping_receipt = ClaimModelObligationMappingReceiptV0_1 {
            verification_status: ModelObligationReceiptStatusV0_1::Verified,
            owner_namespace: owner_cut.owner_namespace.clone(),
            claim_id: spec.claim_id.clone(),
            decision_context_sha256: context_sha,
            configuration_ref: spec.configuration_ref.clone(),
            claim_specification_semantic_sha256: semantic_sha,
            obligation_profile_sha256: profile.profile_sha256,
            obligation_manifest_sha256: profile.obligation_manifest_sha256,
            model_evidence_ref: model.evidence_ref.clone(),
            model_evidence_record_sha256: model_cut_sha.clone(),
            model_credibility_cut_sha256: model_cut_sha,
            applicability_mapping_sha256: applicability_sha,
            metric_strata_mapping_sha256: metric_sha,
            uncertainty_mapping_sha256: uncertainty_sha,
            uncertainty_treatment: uncertainty_treatment_v0_1_as_str(spec.uncertainty.treatment)
                .to_owned(),
            uncertainty_method_ref: spec.uncertainty.method_ref.clone(),
            uncertainty_confidence_level_ppm: spec.uncertainty.confidence_level_ppm,
            receipt_sha256: "8".repeat(64),
            receiver_first_seen_at_unix_ms: context.as_known_at_unix_ms - 100,
            effective_from_unix_ms: context.as_known_at_unix_ms - 200,
            effective_until_unix_ms: context.as_known_at_unix_ms + 200,
        };

        Case {
            raw,
            spec,
            context,
            owner_cut,
            admissions,
            evidence_mapping_entries,
            evidence_mapping_receipt,
            source_receipts,
            model,
            applicability_mapping,
            metric_mappings,
            uncertainty_mappings,
            model_mapping_receipt,
        }
    }

    impl Case {
        fn evaluate(&self) -> ClaimModelObligationBindingAssessmentV0_1 {
            let raw_sha = sha256(&self.raw);
            let evidence_input = ClaimObligationEvidenceBindingInputV0_1 {
                schema: super::super::claim_obligation_evidence_binding_v0_1::CLAIM_OBLIGATION_EVIDENCE_BINDING_SCHEMA_V0_1.to_owned(),
                raw_claim_specification_payload: &self.raw,
                expected_raw_claim_specification_sha256: &raw_sha,
                claim_specification: &self.spec,
                decision_context: &self.context,
                requirement_profile: RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
                owner_evidence_cut: &self.owner_cut,
                required_evidence_admissions: &self.admissions,
                mapping_entries: &self.evidence_mapping_entries,
                mapping_receipt: Some(&self.evidence_mapping_receipt),
                source_receipts: &self.source_receipts,
            };
            bind_claim_model_obligations_v0_1(ClaimModelObligationBindingInputV0_1 {
                schema: CLAIM_MODEL_OBLIGATION_BINDING_SCHEMA_V0_1.to_owned(),
                requirement_profile:
                    RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
                evidence_binding_input: &evidence_input,
                model_credibility_cut: &self.model,
                applicability_mapping: &self.applicability_mapping,
                metric_strata_mappings: &self.metric_mappings,
                uncertainty_mappings: &self.uncertainty_mappings,
                mapping_receipt: Some(&self.model_mapping_receipt),
            })
        }
    }

    #[test]
    fn uncertainty_treatment_mapping_covers_every_v0_1_variant() {
        use super::super::claim_specification_v0_1::UncertaintyTreatmentV0_1 as Treatment;
        let cases = [
            (Treatment::PointEstimate, "point_estimate"),
            (
                Treatment::DeterministicUpperBound,
                "deterministic_upper_bound",
            ),
            (
                Treatment::DeterministicLowerBound,
                "deterministic_lower_bound",
            ),
            (
                Treatment::StatisticalUpperConfidenceBound,
                "statistical_upper_confidence_bound",
            ),
            (
                Treatment::StatisticalLowerConfidenceBound,
                "statistical_lower_confidence_bound",
            ),
            (Treatment::IntervalEnclosure, "interval_enclosure"),
        ];
        for (treatment, expected) in cases {
            assert_eq!(uncertainty_treatment_v0_1_as_str(treatment), expected);
        }
    }

    #[test]
    fn binds_all_claim_strata_model_cut_and_uncertainty_components_without_completing_claim() {
        let case = build_case(
            MetricStratumStatus::WithinDeclaredProfile,
            UncertaintyEvidenceStatus::Characterized,
            ModelDomainCoverageStatus::Covered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        let result = case.evaluate();
        assert_eq!(result.disposition, ModelObligationDispositionV0_1::Bound);
        assert_eq!(
            result.metric_strata.len(),
            case.spec.population.required_strata.len()
        );
        assert_eq!(
            result.uncertainty_components.len(),
            case.model.required_uncertainty_components.len()
        );
        assert_eq!(
            result.applicability.as_ref().unwrap().disposition,
            ModelObligationDispositionV0_1::Bound
        );
        assert!(!result.unassessed_obligation_ids.is_empty());
        assert!(!result.complete_claim_assurance_state);
        assert!(!result.assurance_state_mutated);
        assert!(!result.physical_truth_established);
        assert!(!result.engineering_acceptance_granted);
        assert!(!result.physical_work_authorized);
    }

    #[test]
    fn out_of_profile_metric_stratum_remains_non_compensatory() {
        let case = build_case(
            MetricStratumStatus::OutsideDeclaredProfile,
            UncertaintyEvidenceStatus::Characterized,
            ModelDomainCoverageStatus::Covered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        let result = case.evaluate();
        assert_eq!(
            result.disposition,
            ModelObligationDispositionV0_1::OutOfScope
        );
        assert!(
            result
                .metric_strata
                .iter()
                .any(|item| { item.disposition == ModelObligationDispositionV0_1::OutOfScope })
        );
    }

    #[test]
    fn unverified_uncertainty_component_remains_unverified() {
        let case = build_case(
            MetricStratumStatus::WithinDeclaredProfile,
            UncertaintyEvidenceStatus::Unverified,
            ModelDomainCoverageStatus::Covered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        let result = case.evaluate();
        assert_eq!(
            result.disposition,
            ModelObligationDispositionV0_1::Unverified
        );
        assert!(
            result
                .uncertainty_components
                .iter()
                .any(|item| { item.disposition == ModelObligationDispositionV0_1::Unverified })
        );
    }

    #[test]
    fn uncharacterized_uncertainty_component_is_incomplete() {
        let case = build_case(
            MetricStratumStatus::WithinDeclaredProfile,
            UncertaintyEvidenceStatus::Uncharacterized,
            ModelDomainCoverageStatus::Covered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        let result = case.evaluate();
        assert_eq!(
            result.disposition,
            ModelObligationDispositionV0_1::Incomplete
        );
    }

    #[test]
    fn model_outside_validated_domain_is_out_of_scope_not_qualified() {
        let case = build_case(
            MetricStratumStatus::WithinDeclaredProfile,
            UncertaintyEvidenceStatus::Characterized,
            ModelDomainCoverageStatus::NotCovered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        let result = case.evaluate();
        assert_eq!(
            result.disposition,
            ModelObligationDispositionV0_1::OutOfScope
        );
    }

    #[test]
    fn validation_package_rejection_and_split_leakage_are_hard_rejections() {
        for (package, split) in [
            (
                ModelPackageStatus::Rejected,
                SplitIntegrityStatus::DisjointByIndependentUnit,
            ),
            (
                ModelPackageStatus::StructurallyComplete,
                SplitIntegrityStatus::LeakageDetected,
            ),
        ] {
            let case = build_case(
                MetricStratumStatus::WithinDeclaredProfile,
                UncertaintyEvidenceStatus::Characterized,
                ModelDomainCoverageStatus::Covered,
                package,
                split,
            );
            let result = case.evaluate();
            assert_eq!(result.disposition, ModelObligationDispositionV0_1::Rejected);
        }
    }

    #[test]
    fn stale_model_mapping_receipt_is_rejected() {
        let mut case = build_case(
            MetricStratumStatus::WithinDeclaredProfile,
            UncertaintyEvidenceStatus::Characterized,
            ModelDomainCoverageStatus::Covered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        case.metric_mappings.pop();
        let result = case.evaluate();
        assert_eq!(result.disposition, ModelObligationDispositionV0_1::Rejected);
    }

    #[test]
    fn late_model_mapping_receipt_cannot_backfill_historical_knowledge() {
        let mut case = build_case(
            MetricStratumStatus::WithinDeclaredProfile,
            UncertaintyEvidenceStatus::Characterized,
            ModelDomainCoverageStatus::Covered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        case.model_mapping_receipt.receiver_first_seen_at_unix_ms =
            case.context.as_known_at_unix_ms + 1;
        let result = case.evaluate();
        assert_eq!(
            result.disposition,
            ModelObligationDispositionV0_1::Unverified
        );
        assert!(
            result
                .reason_codes
                .contains(&"MODEL_OBLIGATION_MAPPING_RECEIPT_NOT_KNOWN_AT_CUTOFF".to_owned())
        );
    }

    #[test]
    fn mapping_order_permutation_preserves_complete_result() {
        let baseline_case = build_case(
            MetricStratumStatus::WithinDeclaredProfile,
            UncertaintyEvidenceStatus::Characterized,
            ModelDomainCoverageStatus::Covered,
            ModelPackageStatus::StructurallyComplete,
            SplitIntegrityStatus::DisjointByIndependentUnit,
        );
        let baseline = baseline_case.evaluate();
        let mut permuted = baseline_case;
        permuted.metric_mappings.reverse();
        permuted.uncertainty_mappings.reverse();
        let result = permuted.evaluate();
        assert_eq!(baseline, result);
    }
}
