// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Owner-reviewed dispositions for assumptions and exclusions in a claim profile.
//!
//! These entries are advisory defeater records, not mandatory assurance gates.
//! The evaluator binds every declared assumption/exclusion to an explicit
//! review disposition and preserves OPEN items. It never upgrades an open
//! defeater, changes the claim gate, or grants engineering/physical authority.

use super::claim_obligation_evidence_binding_v0_1::{
    ClaimObligationEvidenceBindingAssessmentV0_1, ClaimObligationEvidenceBindingDispositionV0_1,
    ClaimObligationEvidenceBindingInputV0_1, EvidenceBindingIntegrityStateV0_1,
    EvidenceEffectivityStateV0_1, EvidenceProducerAuthorityStateV0_1, EvidenceTemporalStateV0_1,
    bind_claim_obligation_evidence_v0_1,
};
use super::claim_obligation_profile_v0_1::{
    DerivedClaimObligationProfileV0_1, RegisteredClaimRequirementProfileV0_1,
    derive_claim_obligation_profile_v0_1,
};
use super::claim_specification_v0_1::ClaimSpecificationV0_1;
use super::decision_context_v0_1::DecisionContextV0_1;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const CLAIM_DEFEATER_RESOLUTION_SCHEMA_V0_1: &str = "AeroClaimDefeaterResolutionV0_1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum DefeaterResolutionReceiptStatusV0_1 {
    #[serde(rename = "VERIFIED")]
    Verified,
    #[serde(rename = "UNVERIFIED")]
    Unverified,
    #[serde(rename = "FAILED")]
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub enum DefeaterResolutionStateV0_1 {
    #[serde(rename = "OPEN")]
    Open,
    #[serde(rename = "RESOLVED_WITH_EVIDENCE")]
    ResolvedWithEvidence,
    #[serde(rename = "ACCEPTED_AS_LIMITATION")]
    AcceptedAsLimitation,
    #[serde(rename = "NOT_APPLICABLE_WITH_JUSTIFICATION")]
    NotApplicableWithJustification,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DefeaterKindV0_1 {
    #[serde(rename = "ASSUMPTION")]
    Assumption,
    #[serde(rename = "EXCLUSION")]
    Exclusion,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DefeaterBindingDispositionV0_1 {
    #[serde(rename = "ALL_REVIEWED")]
    AllReviewed,
    #[serde(rename = "OPEN_ITEMS_REMAIN")]
    OpenItemsRemain,
    #[serde(rename = "UNVERIFIED")]
    Unverified,
    #[serde(rename = "REJECTED")]
    Rejected,
    #[serde(rename = "INVALID_INPUT")]
    InvalidInput,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimDefeaterResolutionReceiptV0_1 {
    pub verification_status: DefeaterResolutionReceiptStatusV0_1,
    pub reviewer_namespace: String,
    pub authority_holder_namespace: String,
    pub authority_role_ref: String,
    pub claim_id: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub claim_specification_semantic_sha256: String,
    pub obligation_profile_sha256: String,
    pub obligation_manifest_sha256: String,
    pub obligation_id: String,
    pub requirement_source_ref: String,
    pub defeater_kind: DefeaterKindV0_1,
    pub statement_sha256: String,
    pub state: DefeaterResolutionStateV0_1,
    pub supporting_evidence_refs: Vec<String>,
    pub supporting_evidence_manifest_sha256: String,
    pub rationale_sha256: Option<String>,
    pub receiver_first_seen_at_unix_ms: u64,
    pub effective_from_unix_ms: u64,
    pub effective_until_unix_ms: u64,
    pub receipt_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimDefeaterResolutionInputV0_1<'a> {
    pub schema: String,
    pub requirement_profile: RegisteredClaimRequirementProfileV0_1,
    /// The complete raw/typed claim, owner cut and per-record receipt input.
    /// Supporting evidence references are resolved only through this exact cut.
    pub evidence_binding_input: &'a ClaimObligationEvidenceBindingInputV0_1<'a>,
    pub receipts: &'a [ClaimDefeaterResolutionReceiptV0_1],
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BoundClaimDefeaterV0_1 {
    pub obligation_id: String,
    pub kind: DefeaterKindV0_1,
    pub statement_sha256: String,
    pub state: Option<DefeaterResolutionStateV0_1>,
    pub receipt_sha256: Option<String>,
    pub supporting_evidence_refs: Vec<String>,
    pub rationale_sha256: Option<String>,
    pub reviewed_by_namespace: Option<String>,
    pub reason_codes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClaimDefeaterResolutionAssessmentV0_1 {
    pub disposition: DefeaterBindingDispositionV0_1,
    pub claim_id: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub claim_specification_semantic_sha256: String,
    pub obligation_profile_sha256: String,
    pub obligation_manifest_sha256: String,
    pub defeaters: Vec<BoundClaimDefeaterV0_1>,
    pub open_obligation_ids: Vec<String>,
    /// Defeaters are advisory/non-compensatory annotations under the registered
    /// v0.1 profile. This adapter cannot alter their severity or the ClaimGate.
    pub advisory_nonblocking: bool,
    pub complete_claim_assurance_state: bool,
    pub assurance_state_mutated: bool,
    pub engineering_acceptance_granted: bool,
    pub physical_work_authorized: bool,
    pub reason_codes: Vec<String>,
}

#[derive(Serialize)]
struct SupportingEvidenceManifestV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    evidence_refs: Vec<&'a str>,
}

#[derive(Serialize)]
struct DefeaterResolutionManifestEntryV0_1<'a> {
    obligation_id: &'a str,
    requirement_source_ref: &'a str,
    kind: DefeaterKindV0_1,
    statement_sha256: &'a str,
    state: Option<DefeaterResolutionStateV0_1>,
    reviewer_namespace: Option<&'a str>,
    supporting_evidence_manifest_sha256: &'a str,
    rationale_sha256: Option<&'a str>,
    receipt_sha256: Option<&'a str>,
}

#[derive(Serialize)]
struct DefeaterResolutionManifestV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    claim_id: &'a str,
    decision_context_sha256: &'a str,
    claim_specification_semantic_sha256: &'a str,
    obligation_profile_sha256: &'a str,
    obligation_manifest_sha256: &'a str,
    entries: Vec<DefeaterResolutionManifestEntryV0_1<'a>>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

fn hash_serializable<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|bytes| sha256_hex(&bytes))
        .map_err(|_| "CLAIM_DEFEATER_CANONICAL_SERIALIZATION_FAILED".to_owned())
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

fn effective_at(from: u64, until: u64, cutoff: u64) -> bool {
    from < until && from <= cutoff && cutoff < until
}

fn supporting_evidence_reasons(
    binding: &ClaimObligationEvidenceBindingAssessmentV0_1,
    evidence_refs: &[String],
) -> BTreeSet<String> {
    let mut reasons = BTreeSet::new();
    if !evidence_refs.is_empty() {
        match binding.disposition {
            ClaimObligationEvidenceBindingDispositionV0_1::Bound => {}
            ClaimObligationEvidenceBindingDispositionV0_1::Incomplete => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_SOURCE_CUT_INCOMPLETE".to_owned());
            }
            ClaimObligationEvidenceBindingDispositionV0_1::Unverified => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_SOURCE_CUT_UNVERIFIED".to_owned());
            }
            ClaimObligationEvidenceBindingDispositionV0_1::Rejected => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_SOURCE_CUT_REJECTED".to_owned());
            }
        }
    }
    for evidence_ref in evidence_refs {
        let record = binding
            .evidence_class_obligations
            .iter()
            .flat_map(|obligation| obligation.evidence_records.iter())
            .find(|record| record.evidence_ref == *evidence_ref);
        let Some(record) = record else {
            reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_NOT_IN_CLAIM_CUT".to_owned());
            continue;
        };
        if record.admission_state != "ADMITTED" {
            reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_NOT_ADMITTED".to_owned());
        }
        match record.integrity_state {
            EvidenceBindingIntegrityStateV0_1::Verified => {}
            EvidenceBindingIntegrityStateV0_1::Unverified => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_INTEGRITY_UNVERIFIED".to_owned());
            }
            EvidenceBindingIntegrityStateV0_1::Failed => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_INTEGRITY_FAILED".to_owned());
            }
        }
        match record.producer_authority_state {
            EvidenceProducerAuthorityStateV0_1::Authorized => {}
            EvidenceProducerAuthorityStateV0_1::Unknown => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_AUTHORITY_UNKNOWN".to_owned());
            }
            EvidenceProducerAuthorityStateV0_1::Denied => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_AUTHORITY_DENIED".to_owned());
            }
        }
        match record.temporal_state {
            EvidenceTemporalStateV0_1::KnownAtCutoff => {}
            EvidenceTemporalStateV0_1::NotKnownAtCutoff => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_NOT_KNOWN_AT_CUTOFF".to_owned());
            }
            EvidenceTemporalStateV0_1::Conflict => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_TEMPORAL_CONFLICT".to_owned());
            }
            EvidenceTemporalStateV0_1::Invalid => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_TEMPORAL_INVALID".to_owned());
            }
        }
        match record.effectivity_state {
            EvidenceEffectivityStateV0_1::CoversAcquisitionInterval => {}
            EvidenceEffectivityStateV0_1::DoesNotCoverAcquisitionInterval => {
                reasons
                    .insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_DOES_NOT_COVER_INTERVAL".to_owned());
            }
            EvidenceEffectivityStateV0_1::InvalidInterval => {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_EFFECTIVITY_INVALID".to_owned());
            }
        }
        for source_reason in &record.reason_codes {
            if source_reason.contains("FAILED")
                || source_reason.contains("DENIED")
                || source_reason.contains("REVOKED")
                || source_reason.contains("WITHDRAWN")
            {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_SOURCE_REJECTED".to_owned());
            } else if source_reason.contains("UNVERIFIED")
                || source_reason.contains("NOT_KNOWN")
                || source_reason.contains("UNKNOWN")
                || source_reason.contains("CONFLICT")
                || source_reason.contains("DISPUTED")
            {
                reasons.insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_SOURCE_UNVERIFIED".to_owned());
            } else {
                reasons
                    .insert("CLAIM_DEFEATER_SUPPORT_EVIDENCE_SOURCE_HAS_OPEN_BLOCKERS".to_owned());
            }
        }
    }
    reasons
}

fn defeater_specs(
    spec: &ClaimSpecificationV0_1,
    profile: &DerivedClaimObligationProfileV0_1,
) -> Vec<(String, String, DefeaterKindV0_1, String)> {
    let mut result = Vec::new();
    for statement in &spec.assumptions {
        let id = format!("assumption-defeater:{statement}");
        if let Some(obligation) = profile
            .obligations
            .iter()
            .find(|item| item.obligation_id == id)
        {
            result.push((
                id,
                obligation.requirement_source_ref.clone(),
                DefeaterKindV0_1::Assumption,
                sha256_hex(statement.as_bytes()),
            ));
        }
    }
    for statement in &spec.exclusions {
        let id = format!("exclusion-defeater:{statement}");
        if let Some(obligation) = profile
            .obligations
            .iter()
            .find(|item| item.obligation_id == id)
        {
            result.push((
                id,
                obligation.requirement_source_ref.clone(),
                DefeaterKindV0_1::Exclusion,
                sha256_hex(statement.as_bytes()),
            ));
        }
    }
    result.sort_by(|left, right| left.0.cmp(&right.0));
    result
}

pub fn compute_defeater_supporting_evidence_manifest_sha256_v0_1(
    evidence_refs: &[String],
) -> Result<String, String> {
    let mut ordered = evidence_refs.iter().map(String::as_str).collect::<Vec<_>>();
    ordered.sort_unstable();
    if ordered.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("CLAIM_DEFEATER_SUPPORTING_EVIDENCE_DUPLICATE".to_owned());
    }
    hash_serializable(&SupportingEvidenceManifestV0_1 {
        schema: "AeroDefeaterSupportingEvidenceManifestV0_1",
        canonicalization_profile: "rust-serde-json-struct-order-v1",
        evidence_refs: ordered,
    })
}

pub fn compute_claim_defeater_resolution_manifest_sha256_v0_1(
    claim_id: &str,
    context_sha: &str,
    semantic_sha: &str,
    profile: &DerivedClaimObligationProfileV0_1,
    entries: &[ClaimDefeaterResolutionReceiptV0_1],
) -> Result<String, String> {
    let mut ordered = entries.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.obligation_id.cmp(&right.obligation_id));
    let manifest_entries = ordered
        .into_iter()
        .map(|entry| DefeaterResolutionManifestEntryV0_1 {
            obligation_id: &entry.obligation_id,
            requirement_source_ref: &entry.requirement_source_ref,
            kind: entry.defeater_kind,
            statement_sha256: &entry.statement_sha256,
            state: Some(entry.state),
            reviewer_namespace: Some(&entry.reviewer_namespace),
            supporting_evidence_manifest_sha256: &entry.supporting_evidence_manifest_sha256,
            rationale_sha256: entry.rationale_sha256.as_deref(),
            receipt_sha256: Some(&entry.receipt_sha256),
        })
        .collect();
    hash_serializable(&DefeaterResolutionManifestV0_1 {
        schema: "AeroClaimDefeaterResolutionManifestV0_1",
        canonicalization_profile: "rust-serde-json-struct-order-v1",
        claim_id,
        decision_context_sha256: context_sha,
        claim_specification_semantic_sha256: semantic_sha,
        obligation_profile_sha256: &profile.profile_sha256,
        obligation_manifest_sha256: &profile.obligation_manifest_sha256,
        entries: manifest_entries,
    })
}

fn invalid_assessment(
    input: &ClaimDefeaterResolutionInputV0_1<'_>,
    reason: &str,
) -> ClaimDefeaterResolutionAssessmentV0_1 {
    ClaimDefeaterResolutionAssessmentV0_1 {
        disposition: DefeaterBindingDispositionV0_1::InvalidInput,
        claim_id: input
            .evidence_binding_input
            .claim_specification
            .claim_id
            .clone(),
        configuration_ref: input
            .evidence_binding_input
            .claim_specification
            .configuration_ref
            .clone(),
        decision_context_sha256: String::new(),
        claim_specification_semantic_sha256: String::new(),
        obligation_profile_sha256: String::new(),
        obligation_manifest_sha256: String::new(),
        defeaters: Vec::new(),
        open_obligation_ids: Vec::new(),
        advisory_nonblocking: true,
        complete_claim_assurance_state: false,
        assurance_state_mutated: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        reason_codes: vec![reason.to_owned()],
    }
}

/// Resolve the claim's exact declared assumption/exclusion defeater universe.
/// Every derived defeater must have one owner-reviewed receipt. OPEN is a
/// preserved state and does not rewrite the registered nonblocking severity.
pub fn bind_claim_defeater_resolutions_v0_1(
    input: ClaimDefeaterResolutionInputV0_1<'_>,
) -> ClaimDefeaterResolutionAssessmentV0_1 {
    let evidence_input = input.evidence_binding_input;
    let spec = evidence_input.claim_specification;
    let context = evidence_input.decision_context;
    if input.schema != CLAIM_DEFEATER_RESOLUTION_SCHEMA_V0_1
        || input.requirement_profile
            != RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1
        || evidence_input.requirement_profile != input.requirement_profile
        || context.claim_id != spec.claim_id
        || context.subject_ref != spec.subject_ref
        || context.configuration_ref != spec.configuration_ref
        || context.operating_envelope_ref != spec.operating_envelope_ref
    {
        return invalid_assessment(&input, "CLAIM_DEFEATER_INPUT_SCOPE_OR_PROFILE_INVALID");
    }
    let semantic_sha = match spec.compute_semantic_sha256() {
        Ok(value) => value,
        Err(_) => return invalid_assessment(&input, "CLAIM_DEFEATER_CLAIM_SPECIFICATION_INVALID"),
    };
    let context_sha = match context.compute_sha256() {
        Ok(value) => value,
        Err(_) => return invalid_assessment(&input, "CLAIM_DEFEATER_DECISION_CONTEXT_INVALID"),
    };
    let evidence_binding = bind_claim_obligation_evidence_v0_1(evidence_input.clone());
    if evidence_binding.claim_specification_semantic_sha256 != semantic_sha
        || evidence_binding.decision_context_sha256 != context_sha
    {
        return invalid_assessment(
            &input,
            "CLAIM_DEFEATER_UPSTREAM_EVIDENCE_BINDING_SCOPE_MISMATCH",
        );
    }
    let profile = derive_claim_obligation_profile_v0_1(spec, input.requirement_profile);
    let Some(profile) = profile.profile else {
        return invalid_assessment(&input, "CLAIM_DEFEATER_OBLIGATION_PROFILE_NOT_DERIVED");
    };
    let expected = defeater_specs(spec, &profile);
    let mut errors = BTreeSet::new();
    let mut receipt_map = BTreeMap::new();
    for receipt in input.receipts {
        if receipt_map
            .insert(receipt.obligation_id.as_str(), receipt)
            .is_some()
        {
            errors.insert("CLAIM_DEFEATER_DUPLICATE_RESOLUTION_RECEIPT".to_owned());
        }
    }
    let expected_ids = expected
        .iter()
        .map(|item| item.0.as_str())
        .collect::<BTreeSet<_>>();
    let supplied_ids = receipt_map.keys().copied().collect::<BTreeSet<_>>();
    if supplied_ids.difference(&expected_ids).next().is_some() {
        errors.insert("CLAIM_DEFEATER_RECEIPT_FOR_UNDECLARED_OBLIGATION".to_owned());
    }

    let mut output = Vec::new();
    let mut open_ids = Vec::new();
    let mut has_unverified = false;
    let mut has_rejected = !errors.is_empty();

    for (obligation_id, source_ref, kind, statement_sha) in &expected {
        let Some(receipt) = receipt_map.get(obligation_id.as_str()).copied() else {
            open_ids.push(obligation_id.clone());
            output.push(BoundClaimDefeaterV0_1 {
                obligation_id: obligation_id.clone(),
                kind: *kind,
                statement_sha256: statement_sha.clone(),
                state: None,
                receipt_sha256: None,
                supporting_evidence_refs: Vec::new(),
                rationale_sha256: None,
                reviewed_by_namespace: None,
                reason_codes: vec!["CLAIM_DEFEATER_REVIEW_RECEIPT_MISSING".to_owned()],
            });
            continue;
        };

        let expected_support_sha = compute_defeater_supporting_evidence_manifest_sha256_v0_1(
            &receipt.supporting_evidence_refs,
        );
        let support_manifest_matches = expected_support_sha
            .as_ref()
            .is_ok_and(|digest| digest == &receipt.supporting_evidence_manifest_sha256);
        let mut reasons = BTreeSet::new();
        if !valid_identifier(&receipt.reviewer_namespace)
            || !valid_identifier(&receipt.authority_holder_namespace)
            || !valid_identifier(&receipt.authority_role_ref)
            || !valid_sha256(&receipt.receipt_sha256)
            || receipt.claim_id != spec.claim_id
            || receipt.configuration_ref != spec.configuration_ref
            || receipt.decision_context_sha256 != context_sha
            || receipt.claim_specification_semantic_sha256 != semantic_sha
            || receipt.obligation_profile_sha256 != profile.profile_sha256
            || receipt.obligation_manifest_sha256 != profile.obligation_manifest_sha256
            || receipt.obligation_id != *obligation_id
            || receipt.requirement_source_ref != *source_ref
            || receipt.defeater_kind != *kind
            || receipt.statement_sha256 != *statement_sha
            || receipt.authority_role_ref != spec.acceptance_authority_role_ref
            || !support_manifest_matches
        {
            reasons.insert("CLAIM_DEFEATER_RECEIPT_SCOPE_OR_COMMITMENT_MISMATCH".to_owned());
        }
        if receipt
            .supporting_evidence_refs
            .iter()
            .any(|reference| !valid_identifier(reference))
        {
            reasons.insert("CLAIM_DEFEATER_SUPPORTING_EVIDENCE_REFERENCE_INVALID".to_owned());
        }
        if let Some(rationale) = &receipt.rationale_sha256 {
            if !valid_sha256(rationale) {
                reasons.insert("CLAIM_DEFEATER_RATIONALE_DIGEST_INVALID".to_owned());
            }
        }
        if receipt.state == DefeaterResolutionStateV0_1::ResolvedWithEvidence {
            reasons.extend(supporting_evidence_reasons(
                &evidence_binding,
                &receipt.supporting_evidence_refs,
            ));
        }
        match receipt.state {
            DefeaterResolutionStateV0_1::Open => {}
            DefeaterResolutionStateV0_1::ResolvedWithEvidence => {
                if receipt.supporting_evidence_refs.is_empty() {
                    reasons
                        .insert("CLAIM_DEFEATER_RESOLVED_WITHOUT_SUPPORTING_EVIDENCE".to_owned());
                }
            }
            DefeaterResolutionStateV0_1::AcceptedAsLimitation
            | DefeaterResolutionStateV0_1::NotApplicableWithJustification => {
                if receipt.rationale_sha256.is_none() {
                    reasons.insert("CLAIM_DEFEATER_JUSTIFICATION_MISSING".to_owned());
                }
            }
        }
        if receipt.receiver_first_seen_at_unix_ms > context.as_known_at_unix_ms
            || !effective_at(
                receipt.effective_from_unix_ms,
                receipt.effective_until_unix_ms,
                context.as_known_at_unix_ms,
            )
        {
            reasons.insert("CLAIM_DEFEATER_RECEIPT_NOT_KNOWN_OR_EFFECTIVE_AT_CUTOFF".to_owned());
        }
        match receipt.verification_status {
            DefeaterResolutionReceiptStatusV0_1::Verified => {}
            DefeaterResolutionReceiptStatusV0_1::Unverified => {
                reasons.insert("CLAIM_DEFEATER_RECEIPT_UNVERIFIED".to_owned());
            }
            DefeaterResolutionReceiptStatusV0_1::Failed => {
                reasons.insert("CLAIM_DEFEATER_RECEIPT_VERIFICATION_FAILED".to_owned());
            }
        }

        let rejected = reasons.iter().any(|reason| {
            reason.contains("MISMATCH")
                || reason.contains("INVALID")
                || reason.contains("WITHOUT_SUPPORTING")
                || reason.contains("JUSTIFICATION_MISSING")
                || reason.contains("VERIFICATION_FAILED")
                || reason.contains("NOT_IN_CLAIM_CUT")
                || reason.contains("INTEGRITY_FAILED")
                || reason.contains("AUTHORITY_DENIED")
                || reason.contains("SOURCE_REJECTED")
                || reason.contains("SOURCE_CUT_REJECTED")
        });
        let unverified = reasons.iter().any(|reason| {
            reason.contains("UNVERIFIED")
                || reason.contains("NOT_KNOWN_OR_EFFECTIVE")
                || reason.contains("NOT_KNOWN_AT_CUTOFF")
                || reason.contains("AUTHORITY_UNKNOWN")
                || reason.contains("TEMPORAL_CONFLICT")
                || reason.contains("SOURCE_CUT_UNVERIFIED")
        });
        if rejected {
            has_rejected = true;
        }
        if unverified {
            has_unverified = true;
        }
        let support_incomplete = reasons.iter().any(|reason| {
            reason.contains("NOT_ADMITTED")
                || reason.contains("DOES_NOT_COVER_INTERVAL")
                || reason.contains("SOURCE_HAS_OPEN_BLOCKERS")
                || reason.contains("EFFECTIVITY_INVALID")
                || reason.contains("SOURCE_CUT_INCOMPLETE")
        });
        if receipt.state == DefeaterResolutionStateV0_1::Open
            || rejected
            || unverified
            || support_incomplete
        {
            open_ids.push(obligation_id.clone());
        }
        output.push(BoundClaimDefeaterV0_1 {
            obligation_id: obligation_id.clone(),
            kind: *kind,
            statement_sha256: statement_sha.clone(),
            state: Some(receipt.state),
            receipt_sha256: Some(receipt.receipt_sha256.clone()),
            supporting_evidence_refs: receipt.supporting_evidence_refs.clone(),
            rationale_sha256: receipt.rationale_sha256.clone(),
            reviewed_by_namespace: Some(receipt.reviewer_namespace.clone()),
            reason_codes: reasons.into_iter().collect(),
        });
    }
    output.sort_by(|left, right| left.obligation_id.cmp(&right.obligation_id));
    open_ids.sort();
    let disposition = if has_rejected {
        DefeaterBindingDispositionV0_1::Rejected
    } else if has_unverified {
        DefeaterBindingDispositionV0_1::Unverified
    } else if !open_ids.is_empty() {
        DefeaterBindingDispositionV0_1::OpenItemsRemain
    } else {
        DefeaterBindingDispositionV0_1::AllReviewed
    };
    let reason_codes = if open_ids.is_empty() {
        Vec::new()
    } else {
        vec!["CLAIM_DEFEATER_ITEMS_REMAIN_OPEN_OR_UNVERIFIED".to_owned()]
    };
    ClaimDefeaterResolutionAssessmentV0_1 {
        disposition,
        claim_id: spec.claim_id.clone(),
        configuration_ref: spec.configuration_ref.clone(),
        decision_context_sha256: context_sha,
        claim_specification_semantic_sha256: semantic_sha,
        obligation_profile_sha256: profile.profile_sha256,
        obligation_manifest_sha256: profile.obligation_manifest_sha256,
        defeaters: output,
        open_obligation_ids: open_ids,
        advisory_nonblocking: true,
        complete_claim_assurance_state: false,
        assurance_state_mutated: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        reason_codes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim_obligation_evidence_binding_v0_1::{
        CLAIM_OBLIGATION_EVIDENCE_BINDING_SCHEMA_V0_1, ClaimObligationEvidenceBindingInputV0_1,
        tests::build_case,
    };

    fn receipts_for_case(
        spec: &ClaimSpecificationV0_1,
        context: &DecisionContextV0_1,
        states: &[DefeaterResolutionStateV0_1],
    ) -> Vec<ClaimDefeaterResolutionReceiptV0_1> {
        let profile = derive_claim_obligation_profile_v0_1(
            spec,
            RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
        )
        .profile
        .expect("registered profile");
        let expected = defeater_specs(spec, &profile);
        assert_eq!(expected.len(), states.len());
        expected
            .iter()
            .zip(states)
            .enumerate()
            .map(
                |(index, ((obligation_id, source_ref, kind, statement_sha), state))| {
                    let evidence_refs =
                        if *state == DefeaterResolutionStateV0_1::ResolvedWithEvidence {
                            vec!["evidence:evidence-class-material-characterization".to_owned()]
                        } else {
                            Vec::new()
                        };
                    let evidence_manifest =
                        compute_defeater_supporting_evidence_manifest_sha256_v0_1(&evidence_refs)
                            .expect("evidence manifest");
                    ClaimDefeaterResolutionReceiptV0_1 {
                        verification_status: DefeaterResolutionReceiptStatusV0_1::Verified,
                        reviewer_namespace: "reviewer:structures-board".to_owned(),
                        authority_holder_namespace: "authority:independent-structures-reviewer"
                            .to_owned(),
                        authority_role_ref: spec.acceptance_authority_role_ref.clone(),
                        claim_id: spec.claim_id.clone(),
                        configuration_ref: spec.configuration_ref.clone(),
                        decision_context_sha256: context.compute_sha256().expect("context digest"),
                        claim_specification_semantic_sha256: spec
                            .compute_semantic_sha256()
                            .expect("semantic digest"),
                        obligation_profile_sha256: profile.profile_sha256.clone(),
                        obligation_manifest_sha256: profile.obligation_manifest_sha256.clone(),
                        obligation_id: obligation_id.clone(),
                        requirement_source_ref: source_ref.clone(),
                        defeater_kind: *kind,
                        statement_sha256: statement_sha.clone(),
                        state: *state,
                        supporting_evidence_refs: evidence_refs,
                        supporting_evidence_manifest_sha256: evidence_manifest,
                        rationale_sha256: if matches!(
                            state,
                            DefeaterResolutionStateV0_1::AcceptedAsLimitation
                                | DefeaterResolutionStateV0_1::NotApplicableWithJustification
                        ) {
                            Some(format!("{:064x}", index + 1))
                        } else {
                            None
                        },
                        receiver_first_seen_at_unix_ms: context.as_known_at_unix_ms - 100,
                        effective_from_unix_ms: context.as_known_at_unix_ms - 200,
                        effective_until_unix_ms: context.as_known_at_unix_ms + 200,
                        receipt_sha256: format!("{:064x}", index + 10),
                    }
                },
            )
            .collect()
    }

    fn evaluate_case(
        receipts: &[ClaimDefeaterResolutionReceiptV0_1],
    ) -> ClaimDefeaterResolutionAssessmentV0_1 {
        let (
            raw,
            spec,
            context,
            owner_cut,
            admissions,
            mapping_entries,
            mapping_receipt,
            source_receipts,
        ) = build_case();
        let raw_sha = sha256_hex(&raw);
        let evidence_input = ClaimObligationEvidenceBindingInputV0_1 {
            schema: CLAIM_OBLIGATION_EVIDENCE_BINDING_SCHEMA_V0_1.to_owned(),
            raw_claim_specification_payload: &raw,
            expected_raw_claim_specification_sha256: &raw_sha,
            claim_specification: &spec,
            decision_context: &context,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            owner_evidence_cut: &owner_cut,
            required_evidence_admissions: &admissions,
            mapping_entries: &mapping_entries,
            mapping_receipt: Some(&mapping_receipt),
            source_receipts: &source_receipts,
        };
        bind_claim_defeater_resolutions_v0_1(ClaimDefeaterResolutionInputV0_1 {
            schema: CLAIM_DEFEATER_RESOLUTION_SCHEMA_V0_1.to_owned(),
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            evidence_binding_input: &evidence_input,
            receipts,
        })
    }

    #[test]
    fn all_declared_assumption_and_exclusion_defeaters_are_explicitly_reviewed() {
        let (_, spec, context, ..) = build_case();
        let states = (0..(spec.assumptions.len() + spec.exclusions.len()))
            .map(|index| match index % 3 {
                0 => DefeaterResolutionStateV0_1::ResolvedWithEvidence,
                1 => DefeaterResolutionStateV0_1::AcceptedAsLimitation,
                _ => DefeaterResolutionStateV0_1::NotApplicableWithJustification,
            })
            .collect::<Vec<_>>();
        let receipts = receipts_for_case(&spec, &context, &states);
        let result = evaluate_case(&receipts);
        assert_eq!(
            result.disposition,
            DefeaterBindingDispositionV0_1::AllReviewed
        );
        assert!(result.open_obligation_ids.is_empty());
        assert_eq!(result.defeaters.len(), states.len());
        assert!(result.advisory_nonblocking);
        assert!(!result.complete_claim_assurance_state);
        assert!(!result.assurance_state_mutated);
        assert!(!result.engineering_acceptance_granted);
        assert!(!result.physical_work_authorized);
    }

    #[test]
    fn open_defeater_remains_open_and_does_not_upgrade_or_downgrade_claim_gate() {
        let (_, spec, context, ..) = build_case();
        let mut states = vec![
            DefeaterResolutionStateV0_1::ResolvedWithEvidence;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        states[0] = DefeaterResolutionStateV0_1::Open;
        let receipts = receipts_for_case(&spec, &context, &states);
        let result = evaluate_case(&receipts);
        assert_eq!(
            result.disposition,
            DefeaterBindingDispositionV0_1::OpenItemsRemain
        );
        assert_eq!(result.open_obligation_ids.len(), 1);
        assert!(result.advisory_nonblocking);
        assert!(!result.complete_claim_assurance_state);
    }

    #[test]
    fn missing_receipt_is_preserved_as_open_not_assumed_resolved() {
        let (_, spec, context, ..) = build_case();
        let states = vec![
            DefeaterResolutionStateV0_1::ResolvedWithEvidence;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let mut receipts = receipts_for_case(&spec, &context, &states);
        receipts.pop();
        let result = evaluate_case(&receipts);
        assert_eq!(
            result.disposition,
            DefeaterBindingDispositionV0_1::OpenItemsRemain
        );
        assert_eq!(result.open_obligation_ids.len(), 1);
        assert!(result.defeaters.iter().any(|item| {
            item.state.is_none()
                && item
                    .reason_codes
                    .contains(&"CLAIM_DEFEATER_REVIEW_RECEIPT_MISSING".to_owned())
        }));
    }

    #[test]
    fn receipt_for_an_undeclared_defeater_is_rejected() {
        let (_, spec, context, ..) = build_case();
        let states = vec![
            DefeaterResolutionStateV0_1::ResolvedWithEvidence;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let mut receipts = receipts_for_case(&spec, &context, &states);
        let mut extra = receipts[0].clone();
        extra.obligation_id = "assumption-defeater:assumption:not-in-claim".to_owned();
        receipts.push(extra);
        let result = evaluate_case(&receipts);
        assert_eq!(result.disposition, DefeaterBindingDispositionV0_1::Rejected);
    }

    #[test]
    fn supporting_evidence_is_required_for_resolved_state() {
        let (_, spec, context, ..) = build_case();
        let mut states = vec![
            DefeaterResolutionStateV0_1::ResolvedWithEvidence;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let mut receipts = receipts_for_case(&spec, &context, &states);
        receipts[0].supporting_evidence_refs.clear();
        receipts[0].supporting_evidence_manifest_sha256 =
            compute_defeater_supporting_evidence_manifest_sha256_v0_1(&[])
                .expect("empty evidence manifest");
        let result = evaluate_case(&receipts);
        assert_eq!(result.disposition, DefeaterBindingDispositionV0_1::Rejected);
    }

    #[test]
    fn limitation_or_non_applicability_requires_a_rationale_digest() {
        let (_, spec, context, ..) = build_case();
        let mut states = vec![
            DefeaterResolutionStateV0_1::AcceptedAsLimitation;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        states[0] = DefeaterResolutionStateV0_1::NotApplicableWithJustification;
        let mut receipts = receipts_for_case(&spec, &context, &states);
        receipts[0].rationale_sha256 = None;
        let result = evaluate_case(&receipts);
        assert_eq!(result.disposition, DefeaterBindingDispositionV0_1::Rejected);
    }

    #[test]
    fn late_resolution_receipt_cannot_backfill_historical_review() {
        let (_, spec, context, ..) = build_case();
        let states = vec![
            DefeaterResolutionStateV0_1::ResolvedWithEvidence;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let mut receipts = receipts_for_case(&spec, &context, &states);
        receipts[0].receiver_first_seen_at_unix_ms = context.as_known_at_unix_ms + 1;
        let result = evaluate_case(&receipts);
        assert_eq!(
            result.disposition,
            DefeaterBindingDispositionV0_1::Unverified
        );
    }

    #[test]
    fn reviewer_cannot_change_the_registered_acceptance_role() {
        let (_, spec, context, ..) = build_case();
        let states = vec![
            DefeaterResolutionStateV0_1::ResolvedWithEvidence;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let mut receipts = receipts_for_case(&spec, &context, &states);
        receipts[0].authority_role_ref = "role:unrelated".to_owned();
        let result = evaluate_case(&receipts);
        assert_eq!(result.disposition, DefeaterBindingDispositionV0_1::Rejected);
    }

    #[test]
    fn resolved_defeater_cannot_cite_a_record_outside_the_owner_evidence_cut() {
        let (_, spec, context, ..) = build_case();
        let states = vec![
            DefeaterResolutionStateV0_1::ResolvedWithEvidence;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let mut receipts = receipts_for_case(&spec, &context, &states);
        receipts[0].supporting_evidence_refs = vec!["evidence:not-in-owner-cut".to_owned()];
        receipts[0].supporting_evidence_manifest_sha256 =
            compute_defeater_supporting_evidence_manifest_sha256_v0_1(
                &receipts[0].supporting_evidence_refs,
            )
            .expect("canonical unknown-reference manifest");
        let result = evaluate_case(&receipts);
        assert_eq!(result.disposition, DefeaterBindingDispositionV0_1::Rejected);
        assert!(result.defeaters.iter().any(|item| {
            item.reason_codes
                .contains(&"CLAIM_DEFEATER_SUPPORT_EVIDENCE_NOT_IN_CLAIM_CUT".to_owned())
        }));
    }

    #[test]
    fn resolution_manifest_is_order_invariant_and_mutation_sensitive() {
        let (_, spec, context, ..) = build_case();
        let states = vec![
            DefeaterResolutionStateV0_1::AcceptedAsLimitation;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let mut receipts = receipts_for_case(&spec, &context, &states);
        let profile = derive_claim_obligation_profile_v0_1(
            &spec,
            RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
        )
        .profile
        .expect("registered profile");
        let semantic_sha = spec.compute_semantic_sha256().expect("semantic digest");
        let context_sha = context.compute_sha256().expect("context digest");
        let baseline = compute_claim_defeater_resolution_manifest_sha256_v0_1(
            &spec.claim_id,
            &context_sha,
            &semantic_sha,
            &profile,
            &receipts,
        )
        .expect("resolution manifest");
        receipts.reverse();
        let permuted = compute_claim_defeater_resolution_manifest_sha256_v0_1(
            &spec.claim_id,
            &context_sha,
            &semantic_sha,
            &profile,
            &receipts,
        )
        .expect("permuted resolution manifest");
        assert_eq!(baseline, permuted);
        receipts[0].rationale_sha256 = Some("9".repeat(64));
        let changed = compute_claim_defeater_resolution_manifest_sha256_v0_1(
            &spec.claim_id,
            &context_sha,
            &semantic_sha,
            &profile,
            &receipts,
        )
        .expect("changed resolution manifest");
        assert_ne!(baseline, changed);
    }

    #[test]
    fn receipt_order_permutation_preserves_the_complete_assessment() {
        let (_, spec, context, ..) = build_case();
        let states = vec![
            DefeaterResolutionStateV0_1::AcceptedAsLimitation;
            spec.assumptions.len() + spec.exclusions.len()
        ];
        let receipts = receipts_for_case(&spec, &context, &states);
        let baseline = evaluate_case(&receipts);
        let mut permuted = receipts;
        permuted.reverse();
        assert_eq!(baseline, evaluate_case(&permuted));
    }
}
