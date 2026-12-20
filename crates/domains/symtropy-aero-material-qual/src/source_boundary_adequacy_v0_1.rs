// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Claim-scoped source-boundary adequacy evaluator v0.1.
//!
//! A positive result is limited to an authority-bound claim/configuration cut.
//! This module does not authenticate signatures, prove upstream architecture
//! completeness, discover live databases, establish physical truth, or grant
//! engineering acceptance, certification, or work authority.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub const SCHEMA: &str = "AeroSourceBoundaryAdequacyV0_1";
const BOUNDARY_DOMAIN: &str = "AERO-SOURCE-BOUNDARY-CUT-V0.1";
const DERIVATION_DOMAIN: &str = "AERO-BOUNDARY-DERIVATION-V0.1";
const CENSUS_DOMAIN: &str = "AERO-SOURCE-CENSUS-V0.1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuthorityStatus {
    Verified,
    Unverified,
    Denied,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VisibilityState {
    Complete,
    Partial,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PrivilegeEvidenceStatus {
    Verified,
    Unverified,
    Denied,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub operating_envelope_ref: String,
    pub intended_use_ref: String,
    pub window_start_unix_ms: u64,
    pub window_end_unix_ms: u64,
    pub as_known_at_unix_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceFamily {
    pub source_family_ref: String,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterfaceFamily {
    pub interface_ref: String,
    pub from_source_family_ref: String,
    pub to_source_family_ref: String,
    pub required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorityBoundary {
    pub boundary_profile_ref: String,
    pub authority_ref: String,
    pub authority_receipt_ref: String,
    pub authority_status: AuthorityStatus,
    pub architecture_snapshot_ref: String,
    pub architecture_snapshot_sha256: String,
    pub claim_obligation_profile_ref: String,
    pub claim_obligation_profile_sha256: String,
    pub expected_source_families: Vec<SourceFamily>,
    pub expected_interfaces: Vec<InterfaceFamily>,
    pub required_catalogue_object_classes: Vec<String>,
    pub expected_boundary_sha256: String,
    pub receipt_boundary_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundaryDerivation {
    pub basis_ref: String,
    pub deriver_ref: String,
    pub source_family_refs: Vec<String>,
    pub interface_refs: Vec<String>,
    pub failure_domain_refs: Vec<String>,
    pub manifest_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundaryDerivations {
    pub architecture: BoundaryDerivation,
    pub claim_obligations: BoundaryDerivation,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Census {
    pub census_ref: String,
    pub source_owner_ref: String,
    pub catalogue_snapshot_ref: String,
    pub principal_ref: String,
    pub discovery_tool_ref: String,
    pub visibility_state: VisibilityState,
    pub privilege_evidence_status: PrivilegeEvidenceStatus,
    pub source_family_refs: Vec<String>,
    pub interface_refs: Vec<String>,
    pub enumerated_object_classes: Vec<String>,
    pub unknown_dependency_count: u64,
    pub first_seen_unix_ms: u64,
    pub authority_effective_from_unix_ms: u64,
    pub authority_effective_until_unix_ms: Option<u64>,
    pub failure_domain_refs: Vec<String>,
    pub manifest_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovedExclusion {
    pub target_ref: String,
    pub reason_ref: String,
    pub authority_receipt_ref: String,
    pub verification_status: AuthorityStatus,
    pub effective_from_unix_ms: u64,
    pub effective_until_unix_ms: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndependencePolicy {
    pub require_observer: bool,
    pub require_distinct_discovery_tool: bool,
    pub require_distinct_principal: bool,
    pub require_distinct_boundary_deriver: bool,
    pub critical_failure_domains: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceBoundaryCase {
    pub schema: String,
    pub scope: Scope,
    pub authority_boundary: AuthorityBoundary,
    pub boundary_derivations: BoundaryDerivations,
    pub owner_census: Census,
    pub observer_census: Option<Census>,
    pub approved_exclusions: Vec<ApprovedExclusion>,
    pub independence_policy: IndependencePolicy,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Disposition {
    Rejected,
    BoundaryGap,
    CatalogueCensusIncomplete,
    Unverified,
    ClosedForAuthorizedClaimBoundary,
}

impl Disposition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rejected => "REJECTED",
            Self::BoundaryGap => "BOUNDARY_GAP",
            Self::CatalogueCensusIncomplete => "CATALOGUE_CENSUS_INCOMPLETE",
            Self::Unverified => "UNVERIFIED",
            Self::ClosedForAuthorizedClaimBoundary => "CLOSED_FOR_AUTHORIZED_CLAIM_BOUNDARY",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub disposition: Disposition,
    pub reason_codes: Vec<String>,
    pub global_source_universe_proven: bool,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub certification_granted: bool,
    pub physical_work_authorized: bool,
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}

fn sha256(value: &str) -> String {
    hex(&Sha256::digest(value.as_bytes()))
}

fn sha_lines(domain: &str, rows: &mut [String]) -> String {
    rows.sort();
    let payload = format!("{domain}\n{}\n", rows.join("\n"));
    sha256(&payload)
}

pub fn boundary_commitment(boundary: &AuthorityBoundary) -> String {
    let mut rows = vec![
        format!("profile:{}", boundary.boundary_profile_ref),
        format!("authority:{}", boundary.authority_ref),
        format!("architecture:{}", boundary.architecture_snapshot_sha256),
        format!("claim_profile:{}", boundary.claim_obligation_profile_sha256),
    ];
    rows.extend(boundary.expected_source_families.iter().map(|item| {
        format!("source:{}:{}", item.source_family_ref, u8::from(item.required))
    }));
    rows.extend(boundary.expected_interfaces.iter().map(|item| {
        format!(
            "interface:{}:{}:{}:{}",
            item.interface_ref,
            item.from_source_family_ref,
            item.to_source_family_ref,
            u8::from(item.required)
        )
    }));
    rows.extend(
        boundary
            .required_catalogue_object_classes
            .iter()
            .map(|item| format!("object_class:{item}")),
    );
    sha_lines(BOUNDARY_DOMAIN, &mut rows)
}

pub fn derivation_commitment(derivation: &BoundaryDerivation) -> String {
    let mut rows = vec![
        format!("basis:{}", derivation.basis_ref),
        format!("deriver:{}", derivation.deriver_ref),
    ];
    rows.extend(
        derivation
            .source_family_refs
            .iter()
            .map(|item| format!("source:{item}")),
    );
    rows.extend(
        derivation
            .interface_refs
            .iter()
            .map(|item| format!("interface:{item}")),
    );
    rows.extend(
        derivation
            .failure_domain_refs
            .iter()
            .map(|item| format!("failure_domain:{item}")),
    );
    sha_lines(DERIVATION_DOMAIN, &mut rows)
}

pub fn census_commitment(census: &Census) -> String {
    let mut rows = vec![
        format!("census:{}", census.census_ref),
        format!("owner:{}", census.source_owner_ref),
        format!("snapshot:{}", census.catalogue_snapshot_ref),
        format!("principal:{}", census.principal_ref),
        format!("tool:{}", census.discovery_tool_ref),
        format!("visibility:{:?}", census.visibility_state).to_ascii_uppercase().replace("VISIBILITY:", "visibility:"),
        format!(
            "privilege:{}",
            match census.privilege_evidence_status {
                PrivilegeEvidenceStatus::Verified => "VERIFIED",
                PrivilegeEvidenceStatus::Unverified => "UNVERIFIED",
                PrivilegeEvidenceStatus::Denied => "DENIED",
            }
        ),
        format!("unknown_dependencies:{}", census.unknown_dependency_count),
        format!("first_seen:{}", census.first_seen_unix_ms),
        format!("authority_from:{}", census.authority_effective_from_unix_ms),
        format!(
            "authority_until:{}",
            census
                .authority_effective_until_unix_ms
                .map(|value| value.to_string())
                .unwrap_or_else(|| "None".to_owned())
        ),
    ];
    rows.extend(
        census
            .source_family_refs
            .iter()
            .map(|item| format!("source:{item}")),
    );
    rows.extend(
        census
            .interface_refs
            .iter()
            .map(|item| format!("interface:{item}")),
    );
    rows.extend(
        census
            .enumerated_object_classes
            .iter()
            .map(|item| format!("object_class:{item}")),
    );
    rows.extend(
        census
            .failure_domain_refs
            .iter()
            .map(|item| format!("failure_domain:{item}")),
    );
    sha_lines(CENSUS_DOMAIN, &mut rows)
}

fn set(values: &[String]) -> BTreeSet<String> {
    values.iter().cloned().collect()
}

fn required_sources(boundary: &AuthorityBoundary) -> BTreeSet<String> {
    boundary
        .expected_source_families
        .iter()
        .filter(|item| item.required)
        .map(|item| item.source_family_ref.clone())
        .collect()
}

fn required_interfaces(boundary: &AuthorityBoundary) -> BTreeSet<String> {
    boundary
        .expected_interfaces
        .iter()
        .filter(|item| item.required)
        .map(|item| item.interface_ref.clone())
        .collect()
}

fn add_census_reasons(
    name: &str,
    census: &Census,
    required_classes: &BTreeSet<String>,
    cutoff: u64,
    rejected: &mut bool,
    unverified: &mut bool,
    incomplete: &mut bool,
    reasons: &mut BTreeSet<String>,
) {
    if census.manifest_sha256 != census_commitment(census) {
        *rejected = true;
        reasons.insert(format!("{name}_CENSUS_COMMITMENT_MISMATCH"));
    }
    match census.privilege_evidence_status {
        PrivilegeEvidenceStatus::Denied => {
            *rejected = true;
            reasons.insert(format!("{name}_DISCOVERY_PRIVILEGE_DENIED"));
        }
        PrivilegeEvidenceStatus::Unverified => {
            *unverified = true;
            reasons.insert(format!("{name}_DISCOVERY_PRIVILEGE_UNVERIFIED"));
        }
        PrivilegeEvidenceStatus::Verified => {}
    }
    match census.visibility_state {
        VisibilityState::Unknown => {
            *unverified = true;
            reasons.insert(format!("{name}_CATALOGUE_VISIBILITY_UNKNOWN"));
        }
        VisibilityState::Partial => {
            *incomplete = true;
            reasons.insert(format!("{name}_CATALOGUE_VISIBILITY_PARTIAL"));
        }
        VisibilityState::Complete => {}
    }
    if !required_classes.is_subset(&set(&census.enumerated_object_classes)) {
        *incomplete = true;
        reasons.insert(format!(
            "{name}_REQUIRED_CATALOGUE_OBJECT_CLASS_NOT_ENUMERATED"
        ));
    }
    if census.unknown_dependency_count > 0 {
        *incomplete = true;
        reasons.insert(format!("{name}_TRANSITIVE_DEPENDENCY_UNKNOWN"));
    }
    if census.first_seen_unix_ms > cutoff {
        *unverified = true;
        reasons.insert(format!("{name}_CENSUS_FIRST_SEEN_AFTER_AS_KNOWN_CUTOFF"));
    }
    if census.authority_effective_from_unix_ms > cutoff {
        *unverified = true;
        reasons.insert(format!("{name}_DISCOVERY_AUTHORITY_NOT_YET_EFFECTIVE"));
    }
    if census
        .authority_effective_until_unix_ms
        .is_some_and(|until| until <= cutoff)
    {
        *unverified = true;
        reasons.insert(format!("{name}_DISCOVERY_AUTHORITY_EXPIRED_AT_CUTOFF"));
    }
}

pub fn evaluate(case: &SourceBoundaryCase) -> Assessment {
    let mut reasons = BTreeSet::new();
    let mut rejected = false;
    let mut boundary_gap = false;
    let mut census_incomplete = false;
    let mut unverified = false;

    if case.schema != SCHEMA {
        rejected = true;
        reasons.insert("SOURCE_BOUNDARY_SCHEMA_MISMATCH".to_owned());
    }
    if case.scope.window_start_unix_ms >= case.scope.window_end_unix_ms {
        rejected = true;
        reasons.insert("CLAIM_BOUNDARY_TIME_WINDOW_INVALID".to_owned());
    }
    if case.scope.window_start_unix_ms > case.scope.as_known_at_unix_ms {
        rejected = true;
        reasons.insert("AS_KNOWN_CUTOFF_PRECEDES_CLAIM_WINDOW".to_owned());
    }

    let boundary = &case.authority_boundary;
    match boundary.authority_status {
        AuthorityStatus::Denied => {
            rejected = true;
            reasons.insert("BOUNDARY_AUTHORITY_DENIED".to_owned());
        }
        AuthorityStatus::Unverified => {
            unverified = true;
            reasons.insert("BOUNDARY_AUTHORITY_UNVERIFIED".to_owned());
        }
        AuthorityStatus::Verified => {}
    }

    let expected_digest = boundary_commitment(boundary);
    if boundary.expected_boundary_sha256 != expected_digest {
        rejected = true;
        reasons.insert("EXPECTED_BOUNDARY_COMMITMENT_MISMATCH".to_owned());
    }
    if boundary.receipt_boundary_sha256 != expected_digest {
        rejected = true;
        reasons.insert("AUTHORITY_RECEIPT_DOES_NOT_BIND_EXPECTED_BOUNDARY".to_owned());
    }

    let expected_sources = required_sources(boundary);
    let expected_interfaces = required_interfaces(boundary);
    let required_classes = set(&boundary.required_catalogue_object_classes);

    let architecture = &case.boundary_derivations.architecture;
    let claim = &case.boundary_derivations.claim_obligations;
    for (name, derivation) in [
        ("ARCHITECTURE", architecture),
        ("CLAIM_OBLIGATIONS", claim),
    ] {
        if derivation.manifest_sha256 != derivation_commitment(derivation) {
            rejected = true;
            reasons.insert(format!("{name}_DERIVATION_COMMITMENT_MISMATCH"));
        }
    }
    if set(&architecture.source_family_refs) != expected_sources
        || set(&claim.source_family_refs) != expected_sources
        || set(&architecture.interface_refs) != expected_interfaces
        || set(&claim.interface_refs) != expected_interfaces
    {
        unverified = true;
        reasons.insert("INDEPENDENT_BOUNDARY_DERIVATIONS_DISAGREE_WITH_AUTHORITY_CUT".to_owned());
    }
    if case.independence_policy.require_distinct_boundary_deriver
        && (architecture.basis_ref == claim.basis_ref
            || architecture.deriver_ref == claim.deriver_ref
            || !set(&architecture.failure_domain_refs)
                .is_disjoint(&set(&claim.failure_domain_refs)))
    {
        unverified = true;
        reasons.insert("BOUNDARY_DERIVATION_COMMON_CAUSE_OR_NOT_DISTINCT".to_owned());
    }

    add_census_reasons(
        "OWNER",
        &case.owner_census,
        &required_classes,
        case.scope.as_known_at_unix_ms,
        &mut rejected,
        &mut unverified,
        &mut census_incomplete,
        &mut reasons,
    );

    if let Some(observer) = &case.observer_census {
        add_census_reasons(
            "OBSERVER",
            observer,
            &required_classes,
            case.scope.as_known_at_unix_ms,
            &mut rejected,
            &mut unverified,
            &mut census_incomplete,
            &mut reasons,
        );
        let owner = &case.owner_census;
        if owner.source_owner_ref != observer.source_owner_ref
            || owner.catalogue_snapshot_ref != observer.catalogue_snapshot_ref
        {
            unverified = true;
            reasons.insert("OWNER_OBSERVER_SOURCE_CUT_MISMATCH".to_owned());
        }
        if set(&owner.source_family_refs) != set(&observer.source_family_refs)
            || set(&owner.interface_refs) != set(&observer.interface_refs)
            || set(&owner.enumerated_object_classes)
                != set(&observer.enumerated_object_classes)
        {
            unverified = true;
            reasons.insert("OWNER_OBSERVER_CENSUS_DISAGREEMENT".to_owned());
        }
        if case.independence_policy.require_distinct_discovery_tool
            && owner.discovery_tool_ref == observer.discovery_tool_ref
        {
            unverified = true;
            reasons.insert("OWNER_OBSERVER_DISCOVERY_TOOL_NOT_DISTINCT".to_owned());
        }
        if case.independence_policy.require_distinct_principal
            && owner.principal_ref == observer.principal_ref
        {
            unverified = true;
            reasons.insert("OWNER_OBSERVER_DISCOVERY_PRINCIPAL_NOT_DISTINCT".to_owned());
        }
        let shared = set(&owner.failure_domain_refs)
            .intersection(&set(&observer.failure_domain_refs))
            .cloned()
            .collect::<BTreeSet<_>>();
        let critical = set(&case.independence_policy.critical_failure_domains);
        if !shared.is_disjoint(&critical) {
            unverified = true;
            reasons.insert("OWNER_OBSERVER_SHARE_CRITICAL_FAILURE_DOMAIN".to_owned());
        }

        if owner.visibility_state == VisibilityState::Complete
            && observer.visibility_state == VisibilityState::Complete
        {
            let owner_sources = set(&owner.source_family_refs);
            let observer_sources = set(&observer.source_family_refs);
            for source_ref in &expected_sources {
                if !owner_sources.contains(source_ref) && !observer_sources.contains(source_ref) {
                    boundary_gap = true;
                    reasons.insert(format!(
                        "REQUIRED_SOURCE_FAMILY_MISSING_FROM_BOTH_CENSUSES:{source_ref}"
                    ));
                }
            }
            let owner_interfaces = set(&owner.interface_refs);
            let observer_interfaces = set(&observer.interface_refs);
            for interface_ref in &expected_interfaces {
                if !owner_interfaces.contains(interface_ref)
                    && !observer_interfaces.contains(interface_ref)
                {
                    boundary_gap = true;
                    reasons.insert(format!(
                        "REQUIRED_INTERFACE_MISSING_FROM_BOTH_CENSUSES:{interface_ref}"
                    ));
                }
            }
        }
    } else if case.independence_policy.require_observer {
        unverified = true;
        reasons.insert("INDEPENDENT_OBSERVER_CENSUS_MISSING".to_owned());
    }

    let required_target_refs = expected_sources;
    for exclusion in &case.approved_exclusions {
        match exclusion.verification_status {
            AuthorityStatus::Denied => {
                rejected = true;
                reasons.insert("EXCLUSION_AUTHORITY_DENIED".to_owned());
            }
            AuthorityStatus::Unverified => {
                unverified = true;
                reasons.insert("EXCLUSION_AUTHORITY_UNVERIFIED".to_owned());
            }
            AuthorityStatus::Verified => {}
        }
        if exclusion.effective_from_unix_ms > case.scope.as_known_at_unix_ms {
            rejected = true;
            reasons.insert("EXCLUSION_NOT_YET_EFFECTIVE_AT_SELECTED_CUTOFF".to_owned());
        }
        if exclusion
            .effective_until_unix_ms
            .is_some_and(|until| until <= case.scope.as_known_at_unix_ms)
        {
            rejected = true;
            reasons.insert("EXCLUSION_NOT_EFFECTIVE_AT_SELECTED_CUTOFF".to_owned());
        }
        if required_target_refs.contains(&exclusion.target_ref) {
            rejected = true;
            reasons.insert("REQUIRED_SOURCE_FAMILY_CANNOT_BE_EXCLUDED".to_owned());
        }
    }

    let disposition = if rejected {
        Disposition::Rejected
    } else if boundary_gap {
        Disposition::BoundaryGap
    } else if census_incomplete {
        Disposition::CatalogueCensusIncomplete
    } else if unverified {
        Disposition::Unverified
    } else {
        Disposition::ClosedForAuthorizedClaimBoundary
    };

    Assessment {
        disposition,
        reason_codes: reasons.into_iter().collect(),
        global_source_universe_proven: false,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        certification_granted: false,
        physical_work_authorized: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!(
        "../../../../docs/research/aviation/examples/aero_source_boundary_adequacy_v0_1.json"
    );

    fn fixture() -> SourceBoundaryCase {
        serde_json::from_str(FIXTURE).expect("source-boundary fixture")
    }

    #[test]
    fn independent_boundary_and_censuses_are_closed_for_declared_scope() {
        let assessment = evaluate(&fixture());
        assert_eq!(
            assessment.disposition,
            Disposition::ClosedForAuthorizedClaimBoundary
        );
        assert!(!assessment.global_source_universe_proven);
        assert!(!assessment.physical_truth_established);
        assert!(!assessment.engineering_acceptance_granted);
        assert!(!assessment.certification_granted);
        assert!(!assessment.physical_work_authorized);
    }

    #[test]
    fn common_omission_in_both_complete_censuses_is_a_boundary_gap() {
        let mut case = fixture();
        case.owner_census
            .source_family_refs
            .retain(|item| item != "system:qms");
        case.observer_census
            .as_mut()
            .unwrap()
            .source_family_refs
            .retain(|item| item != "system:qms");
        let owner_digest = census_commitment(&case.owner_census);
        case.owner_census.manifest_sha256 = owner_digest;
        let observer = case.observer_census.as_mut().unwrap();
        let observer_digest = census_commitment(observer);
        observer.manifest_sha256 = observer_digest;
        assert_eq!(evaluate(&case).disposition, Disposition::BoundaryGap);
    }

    #[test]
    fn one_sided_census_omission_is_unverified_not_a_boundary_gap() {
        let mut case = fixture();
        case.observer_census
            .as_mut()
            .unwrap()
            .source_family_refs
            .retain(|item| item != "system:qms");
        let observer = case.observer_census.as_mut().unwrap();
        let observer_digest = census_commitment(observer);
        observer.manifest_sha256 = observer_digest;
        assert_eq!(evaluate(&case).disposition, Disposition::Unverified);
    }

    #[test]
    fn partial_catalogue_visibility_is_incomplete() {
        let mut case = fixture();
        case.owner_census.visibility_state = VisibilityState::Partial;
        let owner_digest = census_commitment(&case.owner_census);
        case.owner_census.manifest_sha256 = owner_digest;
        assert_eq!(
            evaluate(&case).disposition,
            Disposition::CatalogueCensusIncomplete
        );
    }

    #[test]
    fn unknown_required_authority_never_becomes_closed() {
        let mut case = fixture();
        case.authority_boundary.authority_status = AuthorityStatus::Unverified;
        assert_eq!(evaluate(&case).disposition, Disposition::Unverified);
    }

    #[test]
    fn denied_exclusion_is_rejected() {
        let mut case = fixture();
        case.approved_exclusions.push(ApprovedExclusion {
            target_ref: "source:unknown".to_owned(),
            reason_ref: "reason:test".to_owned(),
            authority_receipt_ref: "receipt:test".to_owned(),
            verification_status: AuthorityStatus::Denied,
            effective_from_unix_ms: 900,
            effective_until_unix_ms: None,
        });
        assert_eq!(evaluate(&case).disposition, Disposition::Rejected);
    }
}
