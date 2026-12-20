// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Compile the complete claim-derived obligation profile into source-relation obligations.
//!
//! Mandatory and hard-gate semantics come only from the closed registered
//! claim-obligation profile. The source relation policy can map obligations;
//! it cannot add, remove, downgrade or reclassify them. A successful result
//! proves only policy-complete mapping to a declared source catalogue.

use super::claim_obligation_profile_v0_1::{
    ClaimObligationProfileDispositionV0_1, RegisteredClaimRequirementProfileV0_1,
    derive_claim_obligation_profile_v0_1,
};
use super::claim_specification_v0_1::{ClaimSpecificationDispositionV0_1, ClaimSpecificationV0_1};
use super::decision_context_v0_1::{
    DecisionContextV0_1, compute_required_evidence_manifest_sha256,
};
use super::source_query_semantic_coverage_v0_1::{
    RequiredRelationManifest, RequiredRelationObligation, SourceCatalogue, VerificationStatus,
    catalogue_commitment_sha256, required_relation_manifest_sha256,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "AeroClaimRelationObligationCompilerV0_1";
const CANON: &str = "rust-serde-json-struct-order-v1";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClaimRelationBindingRule {
    pub obligation_id: String,
    pub relation_family_ref: String,
    pub additional_required_projection_field_refs: Vec<String>,
    pub allowed_exclusion_rule_refs: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClaimRelationBindingPolicy {
    pub schema: String,
    pub policy_ref: String,
    pub owner_namespace: String,
    pub authority_role_ref: String,
    pub claim_id: String,
    pub source_system_ref: String,
    pub decision_context_sha256: String,
    pub trust_policy_sha256: String,
    pub catalogue_sha256: String,
    pub requirement_profile_id: String,
    pub requirement_profile_sha256: String,
    pub obligation_manifest_sha256: String,
    pub verification_status: VerificationStatus,
    pub receiver_first_seen_at_unix_ms: u64,
    pub authority_effective_from_unix_ms: u64,
    pub authority_effective_until_unix_ms: u64,
    pub allowed_exclusion_rule_refs: Vec<String>,
    pub rules: Vec<ClaimRelationBindingRule>,
    pub policy_sha256: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Disposition {
    Compiled,
    Incomplete,
    Unverified,
    Rejected,
    UnsupportedProfile,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub disposition: Disposition,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub decision_context_sha256: String,
    pub source_system_ref: String,
    pub catalogue_sha256: String,
    pub requirement_profile_id: String,
    pub requirement_profile_sha256: String,
    pub obligation_manifest_sha256: String,
    pub relation_binding_policy_sha256: String,
    pub mapped_mandatory_obligation_ids: Vec<String>,
    pub unmapped_mandatory_obligation_ids: Vec<String>,
    pub relation_manifest: Option<RequiredRelationManifest>,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub physical_work_authorized: bool,
    pub assurance_state_mutated: bool,
    pub reason_codes: Vec<String>,
}

#[derive(Serialize)]
struct PolicyCommitment {
    schema: &'static str,
    canonicalization_profile: &'static str,
    policy_ref: String,
    owner_namespace: String,
    authority_role_ref: String,
    claim_id: String,
    source_system_ref: String,
    decision_context_sha256: String,
    trust_policy_sha256: String,
    catalogue_sha256: String,
    requirement_profile_id: String,
    requirement_profile_sha256: String,
    obligation_manifest_sha256: String,
    verification_status: VerificationStatus,
    receiver_first_seen_at_unix_ms: u64,
    authority_effective_from_unix_ms: u64,
    authority_effective_until_unix_ms: u64,
    allowed_exclusion_rule_refs: Vec<String>,
    rules: Vec<ClaimRelationBindingRule>,
}

pub struct Input<'a> {
    pub schema: &'a str,
    pub requirement_profile: RegisteredClaimRequirementProfileV0_1,
    pub claim_specification: &'a ClaimSpecificationV0_1,
    pub decision_context: &'a DecisionContextV0_1,
    pub source_catalogue: &'a SourceCatalogue,
    pub binding_policy: &'a ClaimRelationBindingPolicy,
}

fn digest(bytes: &[u8]) -> [u8; 32] {
    let value = Sha256::digest(bytes);
    let mut output = [0_u8; 32];
    output.copy_from_slice(&value);
    output
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hash<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_vec(value)
        .map(|bytes| hex(&digest(&bytes)))
        .map_err(|_| "AERO_RELATION_COMPILER_SERIALIZATION_FAILED".to_owned())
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

fn canonicalize_policy(policy: &ClaimRelationBindingPolicy) -> PolicyCommitment {
    let mut exclusions = policy.allowed_exclusion_rule_refs.clone();
    exclusions.sort();
    let mut rules = policy.rules.clone();
    for rule in &mut rules {
        rule.additional_required_projection_field_refs.sort();
        rule.allowed_exclusion_rule_refs.sort();
    }
    rules.sort_by(|left, right| {
        (
            left.obligation_id.as_str(),
            left.relation_family_ref.as_str(),
        )
            .cmp(&(
                right.obligation_id.as_str(),
                right.relation_family_ref.as_str(),
            ))
    });
    PolicyCommitment {
        schema: "AeroClaimRelationBindingPolicyCommitmentV0_1",
        canonicalization_profile: CANON,
        policy_ref: policy.policy_ref.clone(),
        owner_namespace: policy.owner_namespace.clone(),
        authority_role_ref: policy.authority_role_ref.clone(),
        claim_id: policy.claim_id.clone(),
        source_system_ref: policy.source_system_ref.clone(),
        decision_context_sha256: policy.decision_context_sha256.clone(),
        trust_policy_sha256: policy.trust_policy_sha256.clone(),
        catalogue_sha256: policy.catalogue_sha256.clone(),
        requirement_profile_id: policy.requirement_profile_id.clone(),
        requirement_profile_sha256: policy.requirement_profile_sha256.clone(),
        obligation_manifest_sha256: policy.obligation_manifest_sha256.clone(),
        verification_status: policy.verification_status,
        receiver_first_seen_at_unix_ms: policy.receiver_first_seen_at_unix_ms,
        authority_effective_from_unix_ms: policy.authority_effective_from_unix_ms,
        authority_effective_until_unix_ms: policy.authority_effective_until_unix_ms,
        allowed_exclusion_rule_refs: exclusions,
        rules,
    }
}

pub fn binding_policy_sha256(policy: &ClaimRelationBindingPolicy) -> Result<String, String> {
    hash(&canonicalize_policy(policy))
}

fn empty_assessment(
    input: &Input<'_>,
    disposition: Disposition,
    reasons: BTreeSet<String>,
    profile_sha: String,
    obligation_sha: String,
    catalogue_sha: String,
    policy_sha: String,
) -> Assessment {
    Assessment {
        disposition,
        claim_id: input.claim_specification.claim_id.clone(),
        subject_ref: input.claim_specification.subject_ref.clone(),
        configuration_ref: input.claim_specification.configuration_ref.clone(),
        decision_context_sha256: input.decision_context.compute_sha256().unwrap_or_default(),
        source_system_ref: input.source_catalogue.source_system_ref.clone(),
        catalogue_sha256: catalogue_sha,
        requirement_profile_id: input.requirement_profile.profile_id().to_owned(),
        requirement_profile_sha256: profile_sha,
        obligation_manifest_sha256: obligation_sha,
        relation_binding_policy_sha256: policy_sha,
        mapped_mandatory_obligation_ids: Vec::new(),
        unmapped_mandatory_obligation_ids: Vec::new(),
        relation_manifest: None,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        assurance_state_mutated: false,
        reason_codes: reasons.into_iter().collect(),
    }
}

pub fn compile(input: &Input<'_>) -> Assessment {
    let mut reasons = BTreeSet::new();
    if input.schema != SCHEMA {
        reasons.insert("RELATION_COMPILER_SCHEMA_MISMATCH".to_owned());
        return empty_assessment(
            input,
            Disposition::Rejected,
            reasons,
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        );
    }

    let claim_assessment = input.claim_specification.assess();
    match claim_assessment.disposition {
        ClaimSpecificationDispositionV0_1::FormallyWellSpecified => {}
        ClaimSpecificationDispositionV0_1::Incomplete => {
            reasons.extend(claim_assessment.reason_codes);
            return empty_assessment(
                input,
                Disposition::Incomplete,
                reasons,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            );
        }
        ClaimSpecificationDispositionV0_1::UnsupportedProfile => {
            reasons.extend(claim_assessment.reason_codes);
            return empty_assessment(
                input,
                Disposition::UnsupportedProfile,
                reasons,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            );
        }
        ClaimSpecificationDispositionV0_1::Rejected => {
            reasons.extend(claim_assessment.reason_codes);
            return empty_assessment(
                input,
                Disposition::Rejected,
                reasons,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            );
        }
    }

    let context = input.decision_context;
    let context_sha = match context.compute_sha256() {
        Ok(value) => value,
        Err(errors) => {
            reasons.extend(errors);
            return empty_assessment(
                input,
                Disposition::Rejected,
                reasons,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            );
        }
    };
    let semantic_sha = match input.claim_specification.compute_semantic_sha256() {
        Ok(value) => value,
        Err(errors) => {
            reasons.extend(errors);
            return empty_assessment(
                input,
                Disposition::Rejected,
                reasons,
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            );
        }
    };
    let required_evidence_manifest_sha = match compute_required_evidence_manifest_sha256(
        &input.claim_specification.required_evidence_classes,
    ) {
        Ok(value) => value,
        Err(_) => {
            reasons.insert("RELATION_COMPILER_REQUIRED_EVIDENCE_MANIFEST_INVALID".to_owned());
            String::new()
        }
    };
    if required_evidence_manifest_sha.is_empty()
        || context.required_evidence_manifest_sha256 != required_evidence_manifest_sha
    {
        reasons.insert("RELATION_COMPILER_REQUIRED_EVIDENCE_MANIFEST_MISMATCH".to_owned());
    }
    if context.claim_id != input.claim_specification.claim_id
        || context.subject_ref != input.claim_specification.subject_ref
        || context.configuration_ref != input.claim_specification.configuration_ref
        || context.claim_specification_sha256 != semantic_sha
        || context.acquisition_time_earliest_unix_ms
            < input.claim_specification.validity.effective_from_unix_ms
        || context.acquisition_time_latest_unix_ms
            >= input.claim_specification.validity.effective_until_unix_ms
        || context.acquisition_time_earliest_unix_ms >= context.acquisition_time_latest_unix_ms
    {
        reasons.insert("RELATION_COMPILER_DECISION_CONTEXT_SCOPE_MISMATCH".to_owned());
        return empty_assessment(
            input,
            Disposition::Rejected,
            reasons,
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        );
    }

    let profile_assessment =
        derive_claim_obligation_profile_v0_1(input.claim_specification, input.requirement_profile);
    if profile_assessment.disposition != ClaimObligationProfileDispositionV0_1::Derived {
        reasons.extend(profile_assessment.reason_codes);
        let disposition = match profile_assessment.disposition {
            ClaimObligationProfileDispositionV0_1::Incomplete => Disposition::Incomplete,
            ClaimObligationProfileDispositionV0_1::UnsupportedProfile => {
                Disposition::UnsupportedProfile
            }
            _ => Disposition::Rejected,
        };
        return empty_assessment(
            input,
            disposition,
            reasons,
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        );
    }
    let Some(derived) = profile_assessment.profile else {
        reasons.insert("RELATION_COMPILER_DERIVED_PROFILE_MISSING".to_owned());
        return empty_assessment(
            input,
            Disposition::Rejected,
            reasons,
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        );
    };

    let catalogue_sha = match catalogue_commitment_sha256(input.source_catalogue) {
        Ok(value) => value,
        Err(_) => {
            reasons.insert("RELATION_COMPILER_CATALOGUE_SERIALIZATION_FAILED".to_owned());
            return empty_assessment(
                input,
                Disposition::Rejected,
                reasons,
                derived.profile_sha256,
                derived.obligation_manifest_sha256,
                String::new(),
                String::new(),
            );
        }
    };
    if catalogue_sha != input.source_catalogue.catalogue_sha256
        || !valid_id(&input.source_catalogue.catalogue_ref)
        || !valid_id(&input.source_catalogue.source_system_ref)
        || !valid_id(&input.source_catalogue.version_ref)
        || input
            .source_catalogue
            .relation_definitions
            .iter()
            .any(|relation| {
                !valid_id(&relation.relation_family_ref)
                    || !valid_id(&relation.source_object_ref)
                    || !valid_id(&relation.source_system_ref)
                    || !valid_id(&relation.subject_field_ref)
                    || !valid_id(&relation.configuration_field_ref)
                    || !valid_id(&relation.effective_from_field_ref)
                    || !valid_id(&relation.effective_until_field_ref)
                    || relation
                        .required_projection_field_refs
                        .iter()
                        .any(|field| !valid_id(field))
            })
    {
        reasons.insert("RELATION_COMPILER_SOURCE_CATALOGUE_MISMATCH".to_owned());
    }

    let policy = input.binding_policy;
    let policy_sha = match binding_policy_sha256(policy) {
        Ok(value) => value,
        Err(_) => {
            reasons.insert("RELATION_COMPILER_POLICY_SERIALIZATION_FAILED".to_owned());
            String::new()
        }
    };
    if !valid_sha(&policy_sha) || policy_sha != policy.policy_sha256 {
        reasons.insert("RELATION_COMPILER_POLICY_COMMITMENT_MISMATCH".to_owned());
    }
    if policy.schema != "AeroClaimRelationBindingPolicyV0_1"
        || policy.claim_id != derived.claim_id
        || policy.source_system_ref != input.source_catalogue.source_system_ref
        || policy.decision_context_sha256 != context_sha
        || policy.trust_policy_sha256 != context.trust_policy_sha256
        || policy.catalogue_sha256 != catalogue_sha
        || policy.requirement_profile_id != derived.profile_id
        || policy.requirement_profile_sha256 != derived.profile_sha256
        || policy.obligation_manifest_sha256 != derived.obligation_manifest_sha256
        || !valid_id(&policy.policy_ref)
        || !valid_id(&policy.owner_namespace)
        || !valid_id(&policy.authority_role_ref)
        || !valid_sha(&policy.trust_policy_sha256)
    {
        reasons.insert("RELATION_COMPILER_POLICY_SCOPE_MISMATCH".to_owned());
    }
    if policy.verification_status == VerificationStatus::Failed {
        reasons.insert("RELATION_COMPILER_POLICY_RECEIPT_FAILED".to_owned());
    }
    if policy.verification_status == VerificationStatus::Unverified {
        reasons.insert("RELATION_COMPILER_POLICY_RECEIPT_UNVERIFIED".to_owned());
    }
    if policy.receiver_first_seen_at_unix_ms > context.as_known_at_unix_ms
        || !(policy.authority_effective_from_unix_ms <= context.as_known_at_unix_ms
            && context.as_known_at_unix_ms < policy.authority_effective_until_unix_ms)
    {
        reasons.insert("RELATION_COMPILER_POLICY_NOT_VALID_AT_CUTOFF".to_owned());
    }

    let obligation_index = derived
        .obligations
        .iter()
        .map(|item| (item.obligation_id.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    if policy
        .rules
        .iter()
        .any(|rule| !valid_id(&rule.obligation_id) || !valid_id(&rule.relation_family_ref))
    {
        reasons.insert("RELATION_COMPILER_BINDING_RULE_IDENTIFIER_INVALID".to_owned());
    }
    let relation_index = input
        .source_catalogue
        .relation_definitions
        .iter()
        .map(|item| (item.relation_family_ref.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    if relation_index.len() != input.source_catalogue.relation_definitions.len() {
        reasons.insert("RELATION_COMPILER_DUPLICATE_CATALOGUE_RELATION".to_owned());
    }
    let allowed_exclusions = policy
        .allowed_exclusion_rule_refs
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    if allowed_exclusions.len() != policy.allowed_exclusion_rule_refs.len()
        || policy
            .allowed_exclusion_rule_refs
            .iter()
            .any(|value| !valid_id(value))
    {
        reasons.insert("RELATION_COMPILER_ALLOWED_EXCLUSION_POLICY_INVALID".to_owned());
    }
    let mut pairs = BTreeSet::new();
    let mut rule_count_by_obligation = BTreeMap::<String, usize>::new();
    let mut required_relations = Vec::new();

    for rule in &policy.rules {
        let Some(obligation) = obligation_index.get(rule.obligation_id.as_str()) else {
            reasons.insert("RELATION_COMPILER_RULE_REFERENCES_UNKNOWN_OBLIGATION".to_owned());
            continue;
        };
        let Some(relation) = relation_index.get(rule.relation_family_ref.as_str()) else {
            reasons.insert("RELATION_COMPILER_RULE_REFERENCES_UNKNOWN_RELATION".to_owned());
            continue;
        };
        if relation.source_system_ref != input.source_catalogue.source_system_ref {
            reasons.insert("RELATION_COMPILER_RELATION_SOURCE_SYSTEM_MISMATCH".to_owned());
        }
        if !pairs.insert((
            rule.obligation_id.as_str(),
            rule.relation_family_ref.as_str(),
        )) {
            reasons.insert("RELATION_COMPILER_DUPLICATE_BINDING_RULE".to_owned());
        }
        let additional_fields = rule
            .additional_required_projection_field_refs
            .iter()
            .collect::<BTreeSet<_>>();
        let rule_exclusions = rule
            .allowed_exclusion_rule_refs
            .iter()
            .collect::<BTreeSet<_>>();
        if additional_fields.len() != rule.additional_required_projection_field_refs.len()
            || rule_exclusions.len() != rule.allowed_exclusion_rule_refs.len()
            || rule
                .additional_required_projection_field_refs
                .iter()
                .any(|field| !valid_id(field))
            || rule.allowed_exclusion_rule_refs.iter().any(|rule_ref| {
                !valid_id(rule_ref) || !allowed_exclusions.contains(rule_ref.as_str())
            })
        {
            reasons.insert("RELATION_COMPILER_RULE_FIELD_OR_EXCLUSION_INVALID".to_owned());
        }
        let mut projection = relation
            .required_projection_field_refs
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        projection.extend(
            rule.additional_required_projection_field_refs
                .iter()
                .cloned(),
        );
        required_relations.push(RequiredRelationObligation {
            obligation_id: obligation.obligation_id.clone(),
            obligation_kind: obligation.kind,
            mandatory: obligation.mandatory,
            hard_gate: obligation.hard_gate,
            requirement_source_ref: obligation.requirement_source_ref.clone(),
            relation_family_ref: rule.relation_family_ref.clone(),
            required_projection_field_refs: projection.into_iter().collect(),
            allowed_exclusion_rule_refs: rule.allowed_exclusion_rule_refs.clone(),
        });
        *rule_count_by_obligation
            .entry(rule.obligation_id.clone())
            .or_default() += 1;
    }

    let mut mapped_mandatory = Vec::new();
    let mut unmapped_mandatory = Vec::new();
    for obligation in &derived.obligations {
        if obligation.mandatory {
            if rule_count_by_obligation
                .get(&obligation.obligation_id)
                .copied()
                .unwrap_or(0)
                == 0
            {
                unmapped_mandatory.push(obligation.obligation_id.clone());
            } else {
                mapped_mandatory.push(obligation.obligation_id.clone());
            }
        }
    }
    mapped_mandatory.sort();
    unmapped_mandatory.sort();
    if !unmapped_mandatory.is_empty() {
        reasons.insert("RELATION_COMPILER_MANDATORY_OBLIGATION_UNMAPPED".to_owned());
    }

    let rejected_codes = reasons.iter().any(|reason| {
        reason.contains("MISMATCH")
            || reason.contains("UNKNOWN_")
            || reason.contains("DUPLICATE")
            || reason.contains("INVALID")
            || reason.contains("FAILED")
            || reason.contains("SERIALIZATION")
    });
    let unverified = policy.verification_status == VerificationStatus::Unverified
        || reasons.contains("RELATION_COMPILER_POLICY_NOT_VALID_AT_CUTOFF")
        || reasons.contains("RELATION_COMPILER_POLICY_RECEIPT_UNVERIFIED");
    let incomplete = !unmapped_mandatory.is_empty();

    let disposition = if rejected_codes {
        Disposition::Rejected
    } else if unverified {
        Disposition::Unverified
    } else if incomplete {
        Disposition::Incomplete
    } else {
        Disposition::Compiled
    };

    let relation_manifest =
        if matches!(disposition, Disposition::Compiled | Disposition::Unverified) {
            let mut manifest = RequiredRelationManifest {
                manifest_ref: format!("manifest:relations:{}", derived.claim_id),
                claim_id: derived.claim_id.clone(),
                subject_ref: input.claim_specification.subject_ref.clone(),
                configuration_ref: input.claim_specification.configuration_ref.clone(),
                window_start_unix_ms: context.acquisition_time_earliest_unix_ms,
                window_end_unix_ms: context.acquisition_time_latest_unix_ms,
                source_system_ref: input.source_catalogue.source_system_ref.clone(),
                decision_context_sha256: context_sha.clone(),
                catalogue_sha256: catalogue_sha.clone(),
                derived_from_obligation_manifest_sha256: derived.obligation_manifest_sha256.clone(),
                derivation_profile_sha256: policy_sha.clone(),
                verification_status: if unverified {
                    VerificationStatus::Unverified
                } else {
                    policy.verification_status
                },
                receiver_first_seen_at_unix_ms: policy.receiver_first_seen_at_unix_ms,
                authority_effective_from_unix_ms: policy.authority_effective_from_unix_ms,
                authority_effective_until_unix_ms: policy.authority_effective_until_unix_ms,
                obligations: required_relations,
                manifest_sha256: String::new(),
            };
            manifest.obligations.sort_by(|left, right| {
                (
                    left.obligation_id.as_str(),
                    left.relation_family_ref.as_str(),
                )
                    .cmp(&(
                        right.obligation_id.as_str(),
                        right.relation_family_ref.as_str(),
                    ))
            });
            match required_relation_manifest_sha256(&manifest) {
                Ok(value) => {
                    manifest.manifest_sha256 = value;
                    Some(manifest)
                }
                Err(_) => {
                    reasons.insert(
                        "RELATION_COMPILER_OUTPUT_MANIFEST_SERIALIZATION_FAILED".to_owned(),
                    );
                    None
                }
            }
        } else {
            None
        };

    let mut disposition = disposition;
    if reasons.contains("RELATION_COMPILER_OUTPUT_MANIFEST_SERIALIZATION_FAILED") {
        disposition = Disposition::Rejected;
    }

    Assessment {
        disposition,
        claim_id: derived.claim_id,
        subject_ref: input.claim_specification.subject_ref.clone(),
        configuration_ref: input.claim_specification.configuration_ref.clone(),
        decision_context_sha256: context_sha,
        source_system_ref: input.source_catalogue.source_system_ref.clone(),
        catalogue_sha256: catalogue_sha,
        requirement_profile_id: derived.profile_id,
        requirement_profile_sha256: derived.profile_sha256,
        obligation_manifest_sha256: derived.obligation_manifest_sha256,
        relation_binding_policy_sha256: policy_sha,
        mapped_mandatory_obligation_ids: mapped_mandatory,
        unmapped_mandatory_obligation_ids: unmapped_mandatory,
        relation_manifest,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        assurance_state_mutated: false,
        reason_codes: reasons.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::decision_context_v0_1::compute_required_evidence_manifest_sha256;
    use super::*;

    const SPEC: &str = include_str!(
        "../../../../docs/research/aviation/examples/aero_claim_specification_v0_1.json"
    );

    fn base_case() -> (
        ClaimSpecificationV0_1,
        DecisionContextV0_1,
        SourceCatalogue,
        ClaimRelationBindingPolicy,
    ) {
        let spec: ClaimSpecificationV0_1 = serde_json::from_str(SPEC).unwrap();
        let semantic = spec.compute_semantic_sha256().unwrap();
        let evidence = spec.required_evidence_classes.clone();
        let ctx = DecisionContextV0_1 {
            claim_id: spec.claim_id.clone(),
            subject_ref: spec.subject_ref.clone(),
            configuration_ref: spec.configuration_ref.clone(),
            operating_envelope_ref: spec.operating_envelope_ref.clone(),
            acquisition_time_earliest_unix_ms: spec.validity.effective_from_unix_ms,
            acquisition_time_latest_unix_ms: spec.validity.effective_from_unix_ms + 100,
            as_known_at_unix_ms: spec.validity.effective_from_unix_ms + 500,
            source_scope_manifest_sha256: "a".repeat(64),
            evidence_knowledge_cut_sha256: "b".repeat(64),
            trust_policy_sha256: "c".repeat(64),
            claim_specification_sha256: semantic,
            required_evidence_manifest_sha256: compute_required_evidence_manifest_sha256(&evidence)
                .unwrap(),
            risk_classification_sha256: "d".repeat(64),
            model_applicability_profile_sha256: "e".repeat(64),
        };
        let mut catalogue = SourceCatalogue {
            catalogue_ref: "catalogue:wing-assembly".into(),
            source_system_ref: "system:engineering-records".into(),
            version_ref: "version:1".into(),
            relation_definitions: vec![
                relation(
                    "relation:claim-basis",
                    "object:claim-basis",
                    "field:claim:subject",
                    "field:claim:configuration",
                    None,
                ),
                relation(
                    "relation:evidence",
                    "object:evidence",
                    "field:evidence:subject",
                    "field:evidence:configuration",
                    Some("relation:claim-basis"),
                ),
                relation(
                    "relation:model",
                    "object:model",
                    "field:model:subject",
                    "field:model:configuration",
                    Some("relation:claim-basis"),
                ),
                relation(
                    "relation:authority",
                    "object:authority",
                    "field:authority:subject",
                    "field:authority:configuration",
                    Some("relation:claim-basis"),
                ),
            ],
            catalogue_sha256: String::new(),
        };
        catalogue.catalogue_sha256 = catalogue_commitment_sha256(&catalogue).unwrap();
        let profile = derive_claim_obligation_profile_v0_1(
            &spec,
            RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
        )
        .profile
        .unwrap();
        let mut policy = ClaimRelationBindingPolicy {
            schema: "AeroClaimRelationBindingPolicyV0_1".into(),
            policy_ref: "policy:wing-claim-relation-map".into(),
            owner_namespace: "owner:engineering-methods".into(),
            authority_role_ref: "authority-role:engineering-methods".into(),
            claim_id: spec.claim_id.clone(),
            source_system_ref: catalogue.source_system_ref.clone(),
            decision_context_sha256: ctx.compute_sha256().unwrap(),
            trust_policy_sha256: ctx.trust_policy_sha256.clone(),
            catalogue_sha256: catalogue.catalogue_sha256.clone(),
            requirement_profile_id: profile.profile_id.clone(),
            requirement_profile_sha256: profile.profile_sha256.clone(),
            obligation_manifest_sha256: profile.obligation_manifest_sha256.clone(),
            verification_status: VerificationStatus::Verified,
            receiver_first_seen_at_unix_ms: ctx.as_known_at_unix_ms - 10,
            authority_effective_from_unix_ms: ctx.as_known_at_unix_ms - 100,
            authority_effective_until_unix_ms: ctx.as_known_at_unix_ms + 100,
            allowed_exclusion_rule_refs: vec![],
            rules: vec![],
            policy_sha256: String::new(),
        };
        for obligation in &profile.obligations {
            let family = match obligation.kind {
                super::super::assurance_disposition_v0_1::ObligationKindV0_1::ClaimIdentity
                | super::super::assurance_disposition_v0_1::ObligationKindV0_1::SemanticValidity
                | super::super::assurance_disposition_v0_1::ObligationKindV0_1::ModelApplicability
                | super::super::assurance_disposition_v0_1::ObligationKindV0_1::TemporalKnowledge
                | super::super::assurance_disposition_v0_1::ObligationKindV0_1::DependencyObservation => "relation:claim-basis",
                super::super::assurance_disposition_v0_1::ObligationKindV0_1::ProducerAuthority => "relation:authority",
                super::super::assurance_disposition_v0_1::ObligationKindV0_1::EvidenceIntegrity => "relation:evidence",
                super::super::assurance_disposition_v0_1::ObligationKindV0_1::ModelCredibility => "relation:model",
                super::super::assurance_disposition_v0_1::ObligationKindV0_1::DefeaterResolution => "relation:evidence",
                _ => "relation:claim-basis",
            };
            policy.rules.push(ClaimRelationBindingRule {
                obligation_id: obligation.obligation_id.clone(),
                relation_family_ref: family.into(),
                additional_required_projection_field_refs: vec![],
                allowed_exclusion_rule_refs: vec![],
            });
        }
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        (spec, ctx, catalogue, policy)
    }

    fn relation(
        id: &str,
        object: &str,
        subject: &str,
        configuration: &str,
        parent: Option<&str>,
    ) -> super::super::source_query_semantic_coverage_v0_1::RelationDefinition {
        let (parent_relation_family_ref, parent_join_field_ref, relation_join_field_ref) =
            if let Some(p) = parent {
                (
                    Some(p.to_owned()),
                    Some(format!("field:{}:id", p.split(':').last().unwrap())),
                    Some(format!("field:{}:claim", id.split(':').last().unwrap())),
                )
            } else {
                (None, None, None)
            };
        super::super::source_query_semantic_coverage_v0_1::RelationDefinition {
            relation_family_ref: id.into(),
            source_object_ref: object.into(),
            source_system_ref: "system:engineering-records".into(),
            subject_field_ref: subject.into(),
            configuration_field_ref: configuration.into(),
            effective_from_field_ref: format!("field:{}:from", id.split(':').last().unwrap()),
            effective_until_field_ref: format!("field:{}:until", id.split(':').last().unwrap()),
            required_projection_field_refs: vec![
                format!("field:{}:id", id.split(':').last().unwrap()),
                subject.into(),
                configuration.into(),
                format!("field:{}:from", id.split(':').last().unwrap()),
                format!("field:{}:until", id.split(':').last().unwrap()),
            ],
            parent_relation_family_ref,
            parent_join_field_ref,
            relation_join_field_ref,
        }
    }

    #[test]
    fn compiles_every_mandatory_claim_obligation_into_a_source_relation() {
        let (spec, context, catalogue, policy) = base_case();
        let result = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(result.disposition, Disposition::Compiled);
        assert!(result.unmapped_mandatory_obligation_ids.is_empty());
        let manifest = result.relation_manifest.unwrap();
        assert!(
            manifest
                .obligations
                .iter()
                .filter(|x| x.mandatory)
                .all(|x| x.hard_gate)
        );
        assert_eq!(
            manifest.decision_context_sha256,
            context.compute_sha256().unwrap()
        );
        assert!(
            !result.physical_truth_established
                && !result.engineering_acceptance_granted
                && !result.physical_work_authorized
        );
    }
    #[test]
    fn advisory_assumption_and_exclusion_mappings_remain_non_gating() {
        let (spec, context, catalogue, policy) = base_case();
        let result = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        let manifest = result.relation_manifest.unwrap();
        let advisory = manifest
            .obligations
            .iter()
            .filter(|item| item.obligation_kind == super::super::assurance_disposition_v0_1::ObligationKindV0_1::DefeaterResolution)
            .collect::<Vec<_>>();
        assert_eq!(advisory.len(), 2);
        assert!(
            advisory
                .iter()
                .all(|item| !item.mandatory && !item.hard_gate)
        );
        assert!(
            manifest
                .obligations
                .iter()
                .filter(|item| item.mandatory)
                .all(|item| item.hard_gate)
        );
    }

    #[test]
    fn required_evidence_context_digest_must_be_derived_from_the_claim_specification() {
        let (spec, mut context, catalogue, mut policy) = base_case();
        context.required_evidence_manifest_sha256 = "0".repeat(64);
        policy.decision_context_sha256 = context.compute_sha256().unwrap();
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        let result = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(result.disposition, Disposition::Rejected);
        assert!(
            result.reason_codes.iter().any(|reason| {
                reason == "RELATION_COMPILER_REQUIRED_EVIDENCE_MANIFEST_MISMATCH"
            })
        );
        assert!(result.relation_manifest.is_none());
    }

    #[test]
    fn omitted_mandatory_mapping_fails_closed_even_after_policy_recommitment() {
        let (spec, context, catalogue, mut policy) = base_case();
        policy
            .rules
            .retain(|rule| rule.obligation_id != "producer-authority");
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        let result = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(result.disposition, Disposition::Incomplete);
        assert!(
            result
                .unmapped_mandatory_obligation_ids
                .contains(&"producer-authority".to_owned())
        );
        assert!(result.relation_manifest.is_none());
    }
    #[test]
    fn caller_cannot_downgrade_mandatory_or_hard_gate_semantics() {
        let (spec, context, catalogue, policy) = base_case();
        let result = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        let manifest = result.relation_manifest.unwrap();
        assert!(
            manifest
                .obligations
                .iter()
                .filter(|x| x.mandatory)
                .all(|x| x.hard_gate)
        );
    }
    #[test]
    fn unknown_relation_family_and_duplicate_binding_are_rejected() {
        let (spec, context, catalogue, mut policy) = base_case();
        policy.rules.push(policy.rules[0].clone());
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        let duplicate = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(duplicate.disposition, Disposition::Rejected);
        let (spec, context, catalogue, mut policy) = base_case();
        policy.rules[0].relation_family_ref = "relation:missing".into();
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        let unknown = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(unknown.disposition, Disposition::Rejected);
    }
    #[test]
    fn late_policy_receipt_cannot_backfill_historical_cutoff() {
        let (spec, context, catalogue, mut policy) = base_case();
        policy.receiver_first_seen_at_unix_ms = context.as_known_at_unix_ms + 1;
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        let result = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(result.disposition, Disposition::Unverified);
        assert_eq!(
            result.relation_manifest.unwrap().verification_status,
            VerificationStatus::Unverified
        );
    }
    #[test]
    fn expired_policy_authority_cannot_support_a_historical_relation_manifest() {
        let (spec, context, catalogue, mut policy) = base_case();
        policy.authority_effective_until_unix_ms = context.as_known_at_unix_ms;
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        let result = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(result.disposition, Disposition::Unverified);
        assert_eq!(
            result.relation_manifest.unwrap().verification_status,
            VerificationStatus::Unverified
        );
    }

    #[test]
    fn policy_rule_order_does_not_change_commitment_or_output_manifest() {
        let (spec, context, catalogue, mut policy) = base_case();
        let original = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        policy.rules.reverse();
        policy.policy_sha256 = binding_policy_sha256(&policy).unwrap();
        let reordered = compile(&Input {
            schema: SCHEMA,
            requirement_profile:
                RegisteredClaimRequirementProfileV0_1::AeroScalarEngineeringClaimV0_1,
            claim_specification: &spec,
            decision_context: &context,
            source_catalogue: &catalogue,
            binding_policy: &policy,
        });
        assert_eq!(original.disposition, reordered.disposition);
        assert_eq!(
            original.relation_manifest.unwrap().manifest_sha256,
            reordered.relation_manifest.unwrap().manifest_sha256
        );
    }
}
