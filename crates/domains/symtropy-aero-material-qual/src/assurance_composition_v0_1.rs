// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Non-compensatory composition of independently typed AERO assurance receipts.
//!
//! A positive result means only that the registered evidence package is ready
//! for the responsible authority's review. It never means claim acceptance,
//! certification, physical truth, or authorization to perform physical work.
//! Evidence-acquisition recommendations are orthogonal and cannot mutate the
//! assurance state they were derived from.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "AeroAssuranceCompositionV0_1";
const CANON: &str = "rust-serde-json-struct-order-v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ComponentKind {
    ClaimObligationProfile,
    ClaimRelationManifest,
    QuerySemanticCoverage,
    SourceUniverseExecutionClosure,
    EvidenceBinding,
    ModelCredibility,
    ObserverTemporalCoverage,
    AssuranceDeltaImpact,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ComponentStatus {
    Satisfied,
    Incomplete,
    Unverified,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReceiptVerificationStatus {
    Verified,
    Unverified,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CompositionDisposition {
    ReadyForAuthorityReview,
    Incomplete,
    Unverified,
    Rejected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecommendationKind {
    EvidenceAcquisition,
    PhysicalWork,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PermissionDisposition {
    Permitted,
    NotPermitted,
    Unknown,
}

#[serde(deny_unknown_fields)]
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompositionScope {
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub trust_policy_sha256: String,
    pub as_known_at_unix_ms: u64,
}

#[serde(deny_unknown_fields)]
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComponentPredecessorCommitment {
    pub component_kind: ComponentKind,
    pub component_result_sha256: String,
}

#[serde(deny_unknown_fields)]
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComponentReceipt {
    pub component_kind: ComponentKind,
    pub proposition_ref: String,
    pub status: ComponentStatus,
    pub receipt_verification_status: ReceiptVerificationStatus,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub trust_policy_sha256: String,
    pub as_known_at_unix_ms: u64,
    pub authority_namespace: String,
    pub authority_role_ref: String,
    pub source_namespace: String,
    pub receiver_first_seen_at_unix_ms: u64,
    pub authority_effective_from_unix_ms: u64,
    pub authority_effective_until_unix_ms: u64,
    pub component_result_sha256: String,
    pub predecessor_commitments: Vec<ComponentPredecessorCommitment>,
    pub global_dependency_universe_proven: bool,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub physical_work_authorized: bool,
    pub receipt_sha256: String,
}

#[serde(deny_unknown_fields)]
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AcquisitionRecommendation {
    pub recommendation_ref: String,
    pub kind: RecommendationKind,
    pub permission: PermissionDisposition,
    pub decision_context_sha256: String,
    pub assurance_state_before_sha256: String,
    pub assurance_state_after_sha256: String,
    pub physical_work_authorized: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RecommendationDisposition {
    RecommendationOnlyStatePreserved,
    NotPermitted,
    Unverified,
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecommendationAssessment {
    pub recommendation_ref: String,
    pub disposition: RecommendationDisposition,
    pub assurance_state_before_sha256: String,
    pub assurance_state_after_sha256: String,
    pub assurance_state_mutated: bool,
    pub physical_work_authorized: bool,
    pub reason_codes: Vec<String>,
}

#[serde(deny_unknown_fields)]
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub schema: String,
    pub scope: CompositionScope,
    pub receipts: Vec<ComponentReceipt>,
    pub acquisition_recommendations: Vec<AcquisitionRecommendation>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComponentDispositionRecord {
    pub component_kind: ComponentKind,
    pub proposition_ref: String,
    pub status: ComponentStatus,
    pub component_result_sha256: String,
    pub receipt_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub disposition: CompositionDisposition,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub trust_policy_sha256: String,
    pub as_known_at_unix_ms: u64,
    pub composition_profile_sha256: String,
    pub assurance_state_sha256: String,
    pub component_dispositions: Vec<ComponentDispositionRecord>,
    pub missing_component_kinds: Vec<ComponentKind>,
    pub recommendation_assessments: Vec<RecommendationAssessment>,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub certification_granted: bool,
    pub physical_work_authorized: bool,
    pub assurance_state_mutated: bool,
    pub reason_codes: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct CompositionProfileCommitment {
    schema: &'static str,
    canonicalization_profile: &'static str,
    profile_id: &'static str,
    rules: Vec<ComponentRule>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct ComponentRule {
    component_kind: ComponentKind,
    proposition_ref: &'static str,
    mandatory: bool,
    hard_gate: bool,
    predecessors: Vec<ComponentKind>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct ComponentReceiptCommitment<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    component_kind: ComponentKind,
    proposition_ref: &'a str,
    status: ComponentStatus,
    receipt_verification_status: ReceiptVerificationStatus,
    claim_id: &'a str,
    subject_ref: &'a str,
    configuration_ref: &'a str,
    decision_context_sha256: &'a str,
    trust_policy_sha256: &'a str,
    as_known_at_unix_ms: u64,
    authority_namespace: &'a str,
    authority_role_ref: &'a str,
    source_namespace: &'a str,
    receiver_first_seen_at_unix_ms: u64,
    authority_effective_from_unix_ms: u64,
    authority_effective_until_unix_ms: u64,
    component_result_sha256: &'a str,
    predecessor_commitments: Vec<ComponentPredecessorCommitment>,
    global_dependency_universe_proven: bool,
    physical_truth_established: bool,
    engineering_acceptance_granted: bool,
    physical_work_authorized: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
struct AssuranceStateCommitment {
    schema: &'static str,
    canonicalization_profile: &'static str,
    profile_sha256: String,
    claim_id: String,
    subject_ref: String,
    configuration_ref: String,
    decision_context_sha256: String,
    trust_policy_sha256: String,
    as_known_at_unix_ms: u64,
    receipts: Vec<ComponentDispositionRecord>,
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    let value = Sha256::digest(bytes);
    let mut output = [0_u8; 32];
    output.copy_from_slice(&value);
    output
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join("")
}

fn hash<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|bytes| hex(&digest(&bytes)))
        .map_err(|_| "AERO_ASSURANCE_COMPOSITION_SERIALIZATION_FAILED".to_owned())
}

fn valid_id(value: &str) -> bool {
    !value.trim().is_empty()
        && value == value.trim()
        && value.bytes().all(|byte| byte.is_ascii_graphic())
}

fn valid_sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn component_rules() -> Vec<ComponentRule> {
    vec![
        ComponentRule {
            component_kind: ComponentKind::ClaimObligationProfile,
            proposition_ref: "CLAIM_OBLIGATION_UNIVERSE_DERIVED",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![],
        },
        ComponentRule {
            component_kind: ComponentKind::ClaimRelationManifest,
            proposition_ref: "MANDATORY_OBLIGATIONS_MAPPED_TO_SOURCE_RELATIONS",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![ComponentKind::ClaimObligationProfile],
        },
        ComponentRule {
            component_kind: ComponentKind::QuerySemanticCoverage,
            proposition_ref: "REQUIRED_RELATIONS_COVERED_BY_QUERY_IR",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![ComponentKind::ClaimRelationManifest],
        },
        ComponentRule {
            component_kind: ComponentKind::SourceUniverseExecutionClosure,
            proposition_ref: "DECLARED_QUERY_EXECUTION_CLOSED",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![ComponentKind::QuerySemanticCoverage],
        },
        ComponentRule {
            component_kind: ComponentKind::EvidenceBinding,
            proposition_ref: "EVIDENCE_BOUND_TO_CLAIM_OWNER_AND_CONFIGURATION",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![
                ComponentKind::ClaimObligationProfile,
                ComponentKind::SourceUniverseExecutionClosure,
            ],
        },
        ComponentRule {
            component_kind: ComponentKind::ModelCredibility,
            proposition_ref: "MODEL_APPLICABILITY_AND_UNCERTAINTY_VERIFIED",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![
                ComponentKind::ClaimObligationProfile,
                ComponentKind::EvidenceBinding,
            ],
        },
        ComponentRule {
            component_kind: ComponentKind::ObserverTemporalCoverage,
            proposition_ref: "OBSERVER_COVERAGE_AND_HISTORICAL_KNOWLEDGE_VERIFIED",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![ComponentKind::SourceUniverseExecutionClosure],
        },
        ComponentRule {
            component_kind: ComponentKind::AssuranceDeltaImpact,
            proposition_ref: "IMPACT_CLASSIFIED_OVER_DECLARED_DEPENDENCY_GRAPH",
            mandatory: true,
            hard_gate: true,
            predecessors: vec![
                ComponentKind::ClaimRelationManifest,
                ComponentKind::QuerySemanticCoverage,
                ComponentKind::SourceUniverseExecutionClosure,
            ],
        },
    ]
}

fn profile_commitment() -> CompositionProfileCommitment {
    CompositionProfileCommitment {
        schema: "AeroAssuranceCompositionProfileCommitmentV0_1",
        canonicalization_profile: CANON,
        profile_id: "aero-cross-system-engineering-assurance-v0.1",
        rules: component_rules(),
    }
}

pub fn composition_profile_sha256() -> Result<String, String> {
    hash(&profile_commitment())
}

pub fn component_receipt_sha256(receipt: &ComponentReceipt) -> Result<String, String> {
    let mut predecessors = receipt.predecessor_commitments.clone();
    predecessors.sort_by_key(|item| item.component_kind);
    hash(&ComponentReceiptCommitment {
        schema: "AeroAssuranceComponentReceiptCommitmentV0_1",
        canonicalization_profile: CANON,
        component_kind: receipt.component_kind,
        proposition_ref: &receipt.proposition_ref,
        status: receipt.status,
        receipt_verification_status: receipt.receipt_verification_status,
        claim_id: &receipt.claim_id,
        subject_ref: &receipt.subject_ref,
        configuration_ref: &receipt.configuration_ref,
        decision_context_sha256: &receipt.decision_context_sha256,
        trust_policy_sha256: &receipt.trust_policy_sha256,
        as_known_at_unix_ms: receipt.as_known_at_unix_ms,
        authority_namespace: &receipt.authority_namespace,
        authority_role_ref: &receipt.authority_role_ref,
        source_namespace: &receipt.source_namespace,
        receiver_first_seen_at_unix_ms: receipt.receiver_first_seen_at_unix_ms,
        authority_effective_from_unix_ms: receipt.authority_effective_from_unix_ms,
        authority_effective_until_unix_ms: receipt.authority_effective_until_unix_ms,
        component_result_sha256: &receipt.component_result_sha256,
        predecessor_commitments: predecessors,
        global_dependency_universe_proven: receipt.global_dependency_universe_proven,
        physical_truth_established: receipt.physical_truth_established,
        engineering_acceptance_granted: receipt.engineering_acceptance_granted,
        physical_work_authorized: receipt.physical_work_authorized,
    })
}

fn state_sha256(
    scope: &CompositionScope,
    profile_sha: &str,
    receipts: &[ComponentDispositionRecord],
) -> Result<String, String> {
    let mut ordered = receipts.to_vec();
    ordered.sort_by_key(|item| item.component_kind);
    hash(&AssuranceStateCommitment {
        schema: "AeroAssuranceStateCommitmentV0_1",
        canonicalization_profile: CANON,
        profile_sha256: profile_sha.to_owned(),
        claim_id: scope.claim_id.clone(),
        subject_ref: scope.subject_ref.clone(),
        configuration_ref: scope.configuration_ref.clone(),
        decision_context_sha256: scope.decision_context_sha256.clone(),
        trust_policy_sha256: scope.trust_policy_sha256.clone(),
        as_known_at_unix_ms: scope.as_known_at_unix_ms,
        receipts: ordered,
    })
}

fn assess_recommendation(
    recommendation: &AcquisitionRecommendation,
    scope: &CompositionScope,
    state_sha: &str,
) -> RecommendationAssessment {
    let mut reasons = BTreeSet::new();
    let disposition = if !valid_id(&recommendation.recommendation_ref)
        || !valid_sha(&recommendation.decision_context_sha256)
        || !valid_sha(&recommendation.assurance_state_before_sha256)
        || !valid_sha(&recommendation.assurance_state_after_sha256)
        || recommendation.decision_context_sha256 != scope.decision_context_sha256
        || recommendation.physical_work_authorized
        || recommendation.kind == RecommendationKind::PhysicalWork
    {
        reasons.insert("AERO_RECOMMENDATION_SCOPE_OR_AUTHORITY_INVALID".to_owned());
        RecommendationDisposition::Rejected
    } else if recommendation.permission == PermissionDisposition::NotPermitted {
        reasons.insert("AERO_RECOMMENDATION_NOT_PERMITTED".to_owned());
        RecommendationDisposition::NotPermitted
    } else if recommendation.permission == PermissionDisposition::Unknown {
        reasons.insert("AERO_RECOMMENDATION_PERMISSION_UNVERIFIED".to_owned());
        RecommendationDisposition::Unverified
    } else if recommendation.assurance_state_before_sha256 != state_sha
        || recommendation.assurance_state_after_sha256 != state_sha
    {
        reasons.insert("AERO_RECOMMENDATION_DOES_NOT_PRESERVE_ASSURANCE_STATE".to_owned());
        RecommendationDisposition::Rejected
    } else {
        RecommendationDisposition::RecommendationOnlyStatePreserved
    };

    RecommendationAssessment {
        recommendation_ref: recommendation.recommendation_ref.clone(),
        disposition,
        assurance_state_before_sha256: recommendation.assurance_state_before_sha256.clone(),
        assurance_state_after_sha256: recommendation.assurance_state_after_sha256.clone(),
        assurance_state_mutated: false,
        physical_work_authorized: false,
        reason_codes: reasons.into_iter().collect(),
    }
}

pub fn evaluate(input: &Input) -> Assessment {
    let mut reasons = BTreeSet::new();
    let mut rejected = false;
    let mut unverified = false;
    let mut incomplete = false;

    let profile_sha = match composition_profile_sha256() {
        Ok(value) => value,
        Err(_) => {
            reasons.insert("AERO_COMPOSITION_PROFILE_SERIALIZATION_FAILED".to_owned());
            String::new()
        }
    };

    if input.schema != SCHEMA {
        rejected = true;
        reasons.insert("AERO_COMPOSITION_SCHEMA_MISMATCH".to_owned());
    }
    if !valid_id(&input.scope.claim_id)
        || !valid_id(&input.scope.subject_ref)
        || !valid_id(&input.scope.configuration_ref)
        || !valid_sha(&input.scope.decision_context_sha256)
        || !valid_sha(&input.scope.trust_policy_sha256)
        || !valid_sha(&profile_sha)
    {
        rejected = true;
        reasons.insert("AERO_COMPOSITION_SCOPE_OR_PROFILE_INVALID".to_owned());
    }

    let rules = component_rules();
    let mut receipts_by_kind = BTreeMap::new();
    for receipt in &input.receipts {
        if receipts_by_kind.insert(receipt.component_kind, receipt).is_some() {
            rejected = true;
            reasons.insert("AERO_COMPOSITION_DUPLICATE_COMPONENT_RECEIPT".to_owned());
        }
    }

    let expected_kinds = rules.iter().map(|rule| rule.component_kind).collect::<BTreeSet<_>>();
    if receipts_by_kind.keys().any(|kind| !expected_kinds.contains(kind)) {
        rejected = true;
        reasons.insert("AERO_COMPOSITION_COMPONENT_SET_MISMATCH".to_owned());
    }

    let mut component_dispositions = Vec::new();
    let mut component_result_digests = BTreeMap::new();
    for rule in &rules {
        let Some(receipt) = receipts_by_kind.get(&rule.component_kind).copied() else {
            incomplete = true;
            reasons.insert("AERO_COMPOSITION_MANDATORY_COMPONENT_MISSING".to_owned());
            continue;
        };

        let receipt_digest = component_receipt_sha256(receipt);
        let receipt_commitment_mismatch = match receipt_digest {
            Ok(value) => value != receipt.receipt_sha256,
            Err(_) => true,
        };
        if receipt_commitment_mismatch {
            rejected = true;
            reasons.insert("AERO_COMPOSITION_COMPONENT_RECEIPT_COMMITMENT_MISMATCH".to_owned());
        }

        if receipt.proposition_ref != rule.proposition_ref
            || receipt.claim_id != input.scope.claim_id
            || receipt.subject_ref != input.scope.subject_ref
            || receipt.configuration_ref != input.scope.configuration_ref
            || receipt.decision_context_sha256 != input.scope.decision_context_sha256
            || receipt.trust_policy_sha256 != input.scope.trust_policy_sha256
            || receipt.as_known_at_unix_ms != input.scope.as_known_at_unix_ms
            || !valid_id(&receipt.authority_namespace)
            || !valid_id(&receipt.authority_role_ref)
            || !valid_id(&receipt.source_namespace)
            || !valid_sha(&receipt.component_result_sha256)
        {
            rejected = true;
            reasons.insert("AERO_COMPOSITION_COMPONENT_SCOPE_OR_PROVENANCE_MISMATCH".to_owned());
        }

        if receipt.global_dependency_universe_proven
            || receipt.physical_truth_established
            || receipt.engineering_acceptance_granted
            || receipt.physical_work_authorized
        {
            rejected = true;
            reasons.insert("AERO_COMPOSITION_COMPONENT_EXCEEDS_AUTHORITY_CEILING".to_owned());
        }

        if receipt.receipt_verification_status == ReceiptVerificationStatus::Failed
            || receipt.status == ComponentStatus::Failed
        {
            rejected = true;
            reasons.insert("AERO_COMPOSITION_COMPONENT_FAILED".to_owned());
        } else if receipt.receipt_verification_status == ReceiptVerificationStatus::Unverified
            || receipt.status == ComponentStatus::Unverified
        {
            unverified = true;
            reasons.insert("AERO_COMPOSITION_COMPONENT_UNVERIFIED".to_owned());
        } else if receipt.status == ComponentStatus::Incomplete {
            incomplete = true;
            reasons.insert("AERO_COMPOSITION_COMPONENT_INCOMPLETE".to_owned());
        }

        if receipt.receiver_first_seen_at_unix_ms > input.scope.as_known_at_unix_ms
            || !(receipt.authority_effective_from_unix_ms
                <= input.scope.as_known_at_unix_ms
                && input.scope.as_known_at_unix_ms
                    < receipt.authority_effective_until_unix_ms)
        {
            unverified = true;
            reasons.insert("AERO_COMPOSITION_RECEIPT_NOT_VALID_AT_CUTOFF".to_owned());
        }

        let mut predecessors = receipt.predecessor_commitments.clone();
        predecessors.sort_by_key(|item| item.component_kind);
        let mut seen_predecessors = BTreeSet::new();
        for predecessor in &predecessors {
            if !seen_predecessors.insert(predecessor.component_kind)
                || !valid_sha(&predecessor.component_result_sha256)
            {
                rejected = true;
                reasons.insert("AERO_COMPOSITION_PREDECESSOR_COMMITMENT_INVALID".to_owned());
            }
        }
        if predecessors.len() != rule.predecessors.len()
            || rule.predecessors.iter().any(|required| {
                !predecessors.iter().any(|provided| provided.component_kind == *required)
            })
        {
            rejected = true;
            reasons.insert("AERO_COMPOSITION_PREDECESSOR_SET_MISMATCH".to_owned());
        }

        component_result_digests.insert(rule.component_kind, receipt.component_result_sha256.clone());
        component_dispositions.push(ComponentDispositionRecord {
            component_kind: rule.component_kind,
            proposition_ref: receipt.proposition_ref.clone(),
            status: receipt.status,
            component_result_sha256: receipt.component_result_sha256.clone(),
            receipt_sha256: receipt.receipt_sha256.clone(),
        });
    }

    // Check predecessor digests only after all component outputs are indexed.
    for rule in &rules {
        let Some(receipt) = receipts_by_kind.get(&rule.component_kind).copied() else {
            continue;
        };
        for required in &rule.predecessors {
            let expected = component_result_digests.get(required);
            let provided = receipt.predecessor_commitments.iter()
                .find(|item| item.component_kind == *required)
                .map(|item| &item.component_result_sha256);
            if expected.is_none() || provided != expected {
                rejected = true;
                reasons.insert("AERO_COMPOSITION_PREDECESSOR_DIGEST_MISMATCH".to_owned());
            }
        }
    }

    component_dispositions.sort_by_key(|item| item.component_kind);
    let state_sha = match state_sha256(&input.scope, &profile_sha, &component_dispositions) {
        Ok(value) => value,
        Err(_) => {
            rejected = true;
            reasons.insert("AERO_COMPOSITION_STATE_SERIALIZATION_FAILED".to_owned());
            String::new()
        }
    };

    let mut recommendation_assessments = input.acquisition_recommendations.iter()
        .map(|item| assess_recommendation(item, &input.scope, &state_sha))
        .collect::<Vec<_>>();
    recommendation_assessments.sort_by(|left, right| {
        left.recommendation_ref.cmp(&right.recommendation_ref)
    });

    let disposition = if rejected {
        CompositionDisposition::Rejected
    } else if unverified {
        CompositionDisposition::Unverified
    } else if incomplete {
        CompositionDisposition::Incomplete
    } else {
        CompositionDisposition::ReadyForAuthorityReview
    };

    Assessment {
        disposition,
        claim_id: input.scope.claim_id.clone(),
        subject_ref: input.scope.subject_ref.clone(),
        configuration_ref: input.scope.configuration_ref.clone(),
        decision_context_sha256: input.scope.decision_context_sha256.clone(),
        trust_policy_sha256: input.scope.trust_policy_sha256.clone(),
        as_known_at_unix_ms: input.scope.as_known_at_unix_ms,
        composition_profile_sha256: profile_sha,
        assurance_state_sha256: state_sha,
        component_dispositions,
        missing_component_kinds: rules.iter()
            .filter(|rule| !receipts_by_kind.contains_key(&rule.component_kind))
            .map(|rule| rule.component_kind)
            .collect(),
        recommendation_assessments,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        certification_granted: false,
        physical_work_authorized: false,
        assurance_state_mutated: false,
        reason_codes: reasons.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha(label: &str) -> String {
        hex(&digest(label.as_bytes()))
    }

    fn valid_input() -> Input {
        let scope = CompositionScope {
            claim_id: "claim:wing-strength".to_owned(),
            subject_ref: "part:wing-panel".to_owned(),
            configuration_ref: "configuration:r17".to_owned(),
            decision_context_sha256: sha("decision-context"),
            trust_policy_sha256: sha("trust-policy"),
            as_known_at_unix_ms: 500,
        };
        let profile_sha = composition_profile_sha256().unwrap();
        let rules = component_rules();
        let mut result_by_kind = BTreeMap::new();
        let mut receipts = Vec::new();

        for rule in &rules {
            let predecessors = rule.predecessors.iter()
                .map(|kind| ComponentPredecessorCommitment {
                    component_kind: *kind,
                    component_result_sha256: result_by_kind.get(kind)
                        .expect("topological component order")
                        .clone(),
                })
                .collect::<Vec<_>>();
            let mut receipt = ComponentReceipt {
                component_kind: rule.component_kind,
                proposition_ref: rule.proposition_ref.to_owned(),
                status: ComponentStatus::Satisfied,
                receipt_verification_status: ReceiptVerificationStatus::Verified,
                claim_id: scope.claim_id.clone(),
                subject_ref: scope.subject_ref.clone(),
                configuration_ref: scope.configuration_ref.clone(),
                decision_context_sha256: scope.decision_context_sha256.clone(),
                trust_policy_sha256: scope.trust_policy_sha256.clone(),
                as_known_at_unix_ms: scope.as_known_at_unix_ms,
                authority_namespace: format!("authority:{:?}", rule.component_kind),
                authority_role_ref: "authority-role:assurance-review".to_owned(),
                source_namespace: format!("source:{:?}", rule.component_kind),
                receiver_first_seen_at_unix_ms: 490,
                authority_effective_from_unix_ms: 400,
                authority_effective_until_unix_ms: 600,
                component_result_sha256: sha(&format!("result:{:?}", rule.component_kind)),
                predecessor_commitments: predecessors,
                global_dependency_universe_proven: false,
                physical_truth_established: false,
                engineering_acceptance_granted: false,
                physical_work_authorized: false,
                receipt_sha256: String::new(),
            };
            receipt.receipt_sha256 = component_receipt_sha256(&receipt).unwrap();
            result_by_kind.insert(rule.component_kind, receipt.component_result_sha256.clone());
            receipts.push(receipt);
        }

        Input {
            schema: SCHEMA.to_owned(),
            scope,
            receipts,
            acquisition_recommendations: Vec::new(),
        }
    }

    #[test]
    fn complete_non_compensatory_package_is_ready_only_for_authority_review() {
        let result = evaluate(&valid_input());
        assert_eq!(result.disposition, CompositionDisposition::ReadyForAuthorityReview);
        assert!(!result.physical_truth_established);
        assert!(!result.engineering_acceptance_granted);
        assert!(!result.certification_granted);
        assert!(!result.physical_work_authorized);
        assert!(!result.assurance_state_mutated);
    }

    #[test]
    fn missing_component_is_incomplete_not_compensated_by_other_receipts() {
        let mut input = valid_input();
        input.receipts.retain(|item| item.component_kind != ComponentKind::ModelCredibility);
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Incomplete);
        assert!(result.missing_component_kinds.contains(&ComponentKind::ModelCredibility));
    }

    #[test]
    fn multiple_missing_components_remain_incomplete() {
        let mut input = valid_input();
        input.receipts.retain(|item| !matches!(
            item.component_kind,
            ComponentKind::ModelCredibility | ComponentKind::AssuranceDeltaImpact
        ));
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Incomplete);
        assert!(result.missing_component_kinds.contains(&ComponentKind::ModelCredibility));
        assert!(result.missing_component_kinds.contains(&ComponentKind::AssuranceDeltaImpact));
        assert!(result.reason_codes.iter().any(|code| {
            code == "AERO_COMPOSITION_MANDATORY_COMPONENT_MISSING"
        }));
    }

    #[test]
    fn missing_component_does_not_mask_a_failed_component() {
        let mut input = valid_input();
        input.receipts.retain(|item| item.component_kind != ComponentKind::ModelCredibility);
        let receipt = input.receipts.iter_mut()
            .find(|item| item.component_kind == ComponentKind::ClaimObligationProfile)
            .unwrap();
        receipt.status = ComponentStatus::Failed;
        receipt.receipt_sha256 = component_receipt_sha256(receipt).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Rejected);
        assert!(result.missing_component_kinds.contains(&ComponentKind::ModelCredibility));
    }

    #[test]
    fn missing_component_does_not_mask_unverified_receipt() {
        let mut input = valid_input();
        input.receipts.retain(|item| item.component_kind != ComponentKind::ModelCredibility);
        let receipt = input.receipts.iter_mut()
            .find(|item| item.component_kind == ComponentKind::ObserverTemporalCoverage)
            .unwrap();
        receipt.receiver_first_seen_at_unix_ms = 501;
        receipt.receipt_sha256 = component_receipt_sha256(receipt).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Unverified);
        assert!(result.missing_component_kinds.contains(&ComponentKind::ModelCredibility));
    }

    #[test]
    fn failed_hard_gate_rejects_even_if_every_other_component_is_satisfied() {
        let mut input = valid_input();
        let receipt = input.receipts.iter_mut()
            .find(|item| item.component_kind == ComponentKind::ModelCredibility)
            .unwrap();
        receipt.status = ComponentStatus::Failed;
        receipt.receipt_sha256 = component_receipt_sha256(receipt).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Rejected);
    }

    #[test]
    fn late_receipt_cannot_backfill_the_historical_cutoff() {
        let mut input = valid_input();
        let receipt = input.receipts.iter_mut()
            .find(|item| item.component_kind == ComponentKind::ObserverTemporalCoverage)
            .unwrap();
        receipt.receiver_first_seen_at_unix_ms = 501;
        receipt.receipt_sha256 = component_receipt_sha256(receipt).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Unverified);
    }

    #[test]
    fn shared_or_mismatched_predecessor_digest_rejects_composition() {
        let mut input = valid_input();
        let receipt = input.receipts.iter_mut()
            .find(|item| item.component_kind == ComponentKind::QuerySemanticCoverage)
            .unwrap();
        receipt.predecessor_commitments[0].component_result_sha256 = sha("different-claim-profile");
        receipt.receipt_sha256 = component_receipt_sha256(receipt).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Rejected);
    }

    #[test]
    fn caller_cannot_raise_authority_ceiling_of_a_component() {
        let mut input = valid_input();
        let receipt = input.receipts.iter_mut()
            .find(|item| item.component_kind == ComponentKind::EvidenceBinding)
            .unwrap();
        receipt.engineering_acceptance_granted = true;
        receipt.receipt_sha256 = component_receipt_sha256(receipt).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::Rejected);
        assert!(!result.engineering_acceptance_granted);
    }

    #[test]
    fn recommendation_preserves_assurance_state_and_never_authorizes_physical_work() {
        let mut input = valid_input();
        let state = evaluate(&input).assurance_state_sha256;
        input.acquisition_recommendations.push(AcquisitionRecommendation {
            recommendation_ref: "action:acquire-material-test".to_owned(),
            kind: RecommendationKind::EvidenceAcquisition,
            permission: PermissionDisposition::Permitted,
            decision_context_sha256: input.scope.decision_context_sha256.clone(),
            assurance_state_before_sha256: state.clone(),
            assurance_state_after_sha256: state,
            physical_work_authorized: false,
        });
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::ReadyForAuthorityReview);
        assert_eq!(
            result.recommendation_assessments[0].disposition,
            RecommendationDisposition::RecommendationOnlyStatePreserved
        );
        assert!(!result.recommendation_assessments[0].assurance_state_mutated);
        assert!(!result.recommendation_assessments[0].physical_work_authorized);
    }

    #[test]
    fn denied_and_unknown_acquisition_permissions_are_not_promoted() {
        let mut input = valid_input();
        let state = evaluate(&input).assurance_state_sha256;
        input.acquisition_recommendations = vec![
            AcquisitionRecommendation {
                recommendation_ref: "action:denied-acquisition".to_owned(),
                kind: RecommendationKind::EvidenceAcquisition,
                permission: PermissionDisposition::NotPermitted,
                decision_context_sha256: input.scope.decision_context_sha256.clone(),
                assurance_state_before_sha256: state.clone(),
                assurance_state_after_sha256: state.clone(),
                physical_work_authorized: false,
            },
            AcquisitionRecommendation {
                recommendation_ref: "action:unknown-acquisition".to_owned(),
                kind: RecommendationKind::EvidenceAcquisition,
                permission: PermissionDisposition::Unknown,
                decision_context_sha256: input.scope.decision_context_sha256.clone(),
                assurance_state_before_sha256: state.clone(),
                assurance_state_after_sha256: state,
                physical_work_authorized: false,
            },
        ];
        let result = evaluate(&input);
        assert_eq!(result.disposition, CompositionDisposition::ReadyForAuthorityReview);
        assert_eq!(
            result.recommendation_assessments[0].disposition,
            RecommendationDisposition::NotPermitted
        );
        assert_eq!(
            result.recommendation_assessments[1].disposition,
            RecommendationDisposition::Unverified
        );
        assert!(!result.assurance_state_mutated);
    }

    #[test]
    fn physical_work_recommendation_is_rejected_and_never_promoted() {
        let mut input = valid_input();
        let state = evaluate(&input).assurance_state_sha256;
        input.acquisition_recommendations.push(AcquisitionRecommendation {
            recommendation_ref: "action:build-wing".to_owned(),
            kind: RecommendationKind::PhysicalWork,
            permission: PermissionDisposition::Permitted,
            decision_context_sha256: input.scope.decision_context_sha256.clone(),
            assurance_state_before_sha256: state.clone(),
            assurance_state_after_sha256: state,
            physical_work_authorized: true,
        });
        let result = evaluate(&input);
        assert_eq!(
            result.recommendation_assessments[0].disposition,
            RecommendationDisposition::Rejected
        );
        assert!(!result.physical_work_authorized);
    }

    #[test]
    fn receipt_input_order_does_not_change_assurance_state() {
        let mut input = valid_input();
        let baseline = evaluate(&input);
        input.receipts.reverse();
        let reordered = evaluate(&input);
        assert_eq!(baseline.disposition, reordered.disposition);
        assert_eq!(baseline.assurance_state_sha256, reordered.assurance_state_sha256);
    }
}
