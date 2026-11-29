// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Claim-derived source-query semantic coverage.
//!
//! This verifier operates on a normalized, typed relational-query IR. It does
//! not parse arbitrary SQL or prove that a vendor database implements the IR
//! faithfully. The query compiler, source catalogue, owner/observer identity,
//! and execution receipts must be authenticated by trusted upstream adapters.

use super::assurance_disposition_v0_1::ObligationKindV0_1;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = "AeroSourceQuerySemanticCoverageV0_1";
const CANON: &str = "rust-serde-json-struct-order-v1";
const WINDOW_START: &str = "decision-window:start";
const WINDOW_END: &str = "decision-window:end";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Verified,
    Unverified,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QueryOperator {
    Equal,
    LessThan,
    GreaterThan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PredicateKind {
    SubjectScope,
    ConfigurationScope,
    EffectiveStartBeforeWindowEnd,
    EffectiveEndAfterWindowStart,
    ApprovedExclusion,
    UnreviewedFilter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JoinPreservation {
    PreserveRelation,
    PreserveBoth,
    Inner,
    FilterRelation,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Disposition {
    SemanticallyCovered,
    SemanticCoverageGap,
    IndependenceUnverified,
    Unverified,
    Incomplete,
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ClaimScope {
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub window_start_unix_ms: u64,
    pub window_end_unix_ms: u64,
    pub as_known_at_unix_ms: u64,
    pub decision_context_sha256: String,
    pub source_system_ref: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelationDefinition {
    pub relation_family_ref: String,
    pub source_object_ref: String,
    pub source_system_ref: String,
    pub subject_field_ref: String,
    pub configuration_field_ref: String,
    pub effective_from_field_ref: String,
    pub effective_until_field_ref: String,
    pub required_projection_field_refs: Vec<String>,
    pub parent_relation_family_ref: Option<String>,
    pub parent_join_field_ref: Option<String>,
    pub relation_join_field_ref: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SourceCatalogue {
    pub catalogue_ref: String,
    pub source_system_ref: String,
    pub version_ref: String,
    pub relation_definitions: Vec<RelationDefinition>,
    pub catalogue_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RequiredRelationObligation {
    pub obligation_id: String,
    pub obligation_kind: ObligationKindV0_1,
    pub mandatory: bool,
    pub hard_gate: bool,
    pub requirement_source_ref: String,
    pub relation_family_ref: String,
    pub required_projection_field_refs: Vec<String>,
    pub allowed_exclusion_rule_refs: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RequiredRelationManifest {
    pub manifest_ref: String,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub window_start_unix_ms: u64,
    pub window_end_unix_ms: u64,
    pub source_system_ref: String,
    pub decision_context_sha256: String,
    pub catalogue_sha256: String,
    pub derived_from_obligation_manifest_sha256: String,
    pub derivation_profile_sha256: String,
    pub verification_status: VerificationStatus,
    pub receiver_first_seen_at_unix_ms: u64,
    pub authority_effective_from_unix_ms: u64,
    pub authority_effective_until_unix_ms: u64,
    pub obligations: Vec<RequiredRelationObligation>,
    pub manifest_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct QueryPredicate {
    pub kind: PredicateKind,
    pub field_ref: String,
    pub operator: QueryOperator,
    pub operand_ref: String,
    pub approved_rule_ref: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelationScan {
    pub relation_family_ref: String,
    pub source_object_ref: String,
    pub alias: String,
    pub projected_field_refs: Vec<String>,
    pub predicates: Vec<QueryPredicate>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RelationJoin {
    pub parent_relation_family_ref: String,
    pub relation_family_ref: String,
    pub parent_field_ref: String,
    pub relation_field_ref: String,
    pub preservation: JoinPreservation,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct QuerySemantics {
    pub scans: Vec<RelationScan>,
    pub joins: Vec<RelationJoin>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExecutionProvenance {
    pub verification_status: VerificationStatus,
    pub authority_namespace: String,
    pub receiver_first_seen_at_unix_ms: u64,
    pub authority_effective_from_unix_ms: u64,
    pub authority_effective_until_unix_ms: u64,
    pub adapter_build_sha256: String,
    pub query_compiler_sha256: String,
    pub execution_domain_ref: String,
    pub control_plane_ref: String,
    pub etl_pipeline_ref: Option<String>,
    pub database_view_ref: Option<String>,
    pub replica_ref: Option<String>,
    pub access_policy_ref: String,
    pub lineage_dependency_refs: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct QueryPath {
    pub path_ref: String,
    pub query_semantics: QuerySemantics,
    pub semantic_commitment_sha256: String,
    pub provenance: ExecutionProvenance,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IndependencePolicy {
    pub require_observer: bool,
    pub require_distinct_adapter_build: bool,
    pub require_distinct_query_compiler: bool,
    pub require_distinct_execution_domain: bool,
    pub require_distinct_control_plane: bool,
    pub require_distinct_etl_pipeline: bool,
    pub require_distinct_database_view: bool,
    pub require_distinct_replica: bool,
    pub require_distinct_access_policy: bool,
    pub allowed_shared_dependency_refs: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Input {
    pub schema: String,
    pub scope: ClaimScope,
    pub catalogue: SourceCatalogue,
    pub required_relations: RequiredRelationManifest,
    pub owner_query: QueryPath,
    pub observer_query: Option<QueryPath>,
    pub independence_policy: IndependencePolicy,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub disposition: Disposition,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub source_system_ref: String,
    pub catalogue_sha256: String,
    pub required_relation_manifest_sha256: String,
    pub owner_semantic_commitment_sha256: String,
    pub observer_semantic_commitment_sha256: Option<String>,
    pub covered_relation_families: Vec<String>,
    pub uncovered_obligation_ids: Vec<String>,
    pub independent_observer_verified: bool,
    pub global_dependency_universe_proven: bool,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub physical_work_authorized: bool,
    pub assurance_state_mutated: bool,
    pub reason_codes: Vec<String>,
}

#[derive(Serialize)]
struct CatalogueCommitment {
    schema: &'static str,
    canonicalization_profile: &'static str,
    catalogue_ref: String,
    source_system_ref: String,
    version_ref: String,
    relation_definitions: Vec<RelationDefinition>,
}

#[derive(Serialize)]
struct RelationManifestCommitment {
    schema: &'static str,
    canonicalization_profile: &'static str,
    manifest_ref: String,
    claim_id: String,
    subject_ref: String,
    configuration_ref: String,
    window_start_unix_ms: u64,
    window_end_unix_ms: u64,
    source_system_ref: String,
    decision_context_sha256: String,
    catalogue_sha256: String,
    derived_from_obligation_manifest_sha256: String,
    derivation_profile_sha256: String,
    obligations: Vec<RequiredRelationObligation>,
}

#[derive(Serialize)]
struct QuerySemanticsCommitment {
    schema: &'static str,
    canonicalization_profile: &'static str,
    scans: Vec<RelationScan>,
    joins: Vec<RelationJoin>,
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
        .map_err(|_| "AERO_QUERY_COVERAGE_SERIALIZATION_FAILED".to_owned())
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

pub fn catalogue_commitment_sha256(catalogue: &SourceCatalogue) -> Result<String, String> {
    let mut definitions = catalogue.relation_definitions.clone();
    for definition in &mut definitions {
        definition.required_projection_field_refs.sort();
    }
    definitions.sort_by(|left, right| {
        left.relation_family_ref.cmp(&right.relation_family_ref)
    });
    hash(&CatalogueCommitment {
        schema: "AeroSourceRelationCatalogueCommitmentV0_1",
        canonicalization_profile: CANON,
        catalogue_ref: catalogue.catalogue_ref.clone(),
        source_system_ref: catalogue.source_system_ref.clone(),
        version_ref: catalogue.version_ref.clone(),
        relation_definitions: definitions,
    })
}

pub fn required_relation_manifest_sha256(
    manifest: &RequiredRelationManifest,
) -> Result<String, String> {
    let mut obligations = manifest.obligations.clone();
    for obligation in &mut obligations {
        obligation.required_projection_field_refs.sort();
        obligation.allowed_exclusion_rule_refs.sort();
    }
    obligations.sort_by(|left, right| {
        (left.obligation_id.as_str(), left.relation_family_ref.as_str())
            .cmp(&(right.obligation_id.as_str(), right.relation_family_ref.as_str()))
    });
    hash(&RelationManifestCommitment {
        schema: "AeroRequiredSourceRelationManifestCommitmentV0_1",
        canonicalization_profile: CANON,
        manifest_ref: manifest.manifest_ref.clone(),
        claim_id: manifest.claim_id.clone(),
        subject_ref: manifest.subject_ref.clone(),
        configuration_ref: manifest.configuration_ref.clone(),
        window_start_unix_ms: manifest.window_start_unix_ms,
        window_end_unix_ms: manifest.window_end_unix_ms,
        source_system_ref: manifest.source_system_ref.clone(),
        decision_context_sha256: manifest.decision_context_sha256.clone(),
        catalogue_sha256: manifest.catalogue_sha256.clone(),
        derived_from_obligation_manifest_sha256: manifest.derived_from_obligation_manifest_sha256.clone(),
        derivation_profile_sha256: manifest.derivation_profile_sha256.clone(),
        obligations,
    })
}

pub fn query_semantic_commitment_sha256(query: &QuerySemantics) -> Result<String, String> {
    let mut scans = query.scans.clone();
    for scan in &mut scans {
        scan.projected_field_refs.sort();
        scan.predicates.sort_by_key(|predicate| (
            predicate.kind as u8,
            predicate.field_ref.clone(),
            predicate.operator as u8,
            predicate.operand_ref.clone(),
            predicate.approved_rule_ref.clone(),
        ));
    }
    scans.sort_by(|left, right| left.relation_family_ref.cmp(&right.relation_family_ref));
    let mut joins = query.joins.clone();
    joins.sort_by_key(|join| (
        join.parent_relation_family_ref.clone(),
        join.relation_family_ref.clone(),
        join.parent_field_ref.clone(),
        join.relation_field_ref.clone(),
        join.preservation as u8,
    ));
    hash(&QuerySemanticsCommitment {
        schema: "AeroNormalizedQuerySemanticsV0_1",
        canonicalization_profile: CANON,
        scans,
        joins,
    })
}

#[derive(Default)]
struct PathResult {
    gaps: BTreeSet<String>,
    rejected: BTreeSet<String>,
    unverified: BTreeSet<String>,
    covered: BTreeSet<String>,
}

fn verify_execution_provenance(
    provenance: &ExecutionProvenance,
    scope: &ClaimScope,
    label: &str,
    result: &mut PathResult,
) {
    if provenance.verification_status == VerificationStatus::Failed {
        result
            .rejected
            .insert(format!("{label}_EXECUTION_RECEIPT_FAILED"));
    } else if provenance.verification_status == VerificationStatus::Unverified {
        result
            .unverified
            .insert(format!("{label}_EXECUTION_RECEIPT_UNVERIFIED"));
    }

    if !valid_id(&provenance.authority_namespace)
        || !valid_id(&provenance.execution_domain_ref)
        || !valid_id(&provenance.control_plane_ref)
        || !valid_id(&provenance.access_policy_ref)
        || !valid_sha(&provenance.adapter_build_sha256)
        || !valid_sha(&provenance.query_compiler_sha256)
    {
        result
            .rejected
            .insert(format!("{label}_EXECUTION_PROVENANCE_INVALID"));
    }

    if provenance.receiver_first_seen_at_unix_ms > scope.as_known_at_unix_ms
        || !(provenance.authority_effective_from_unix_ms <= scope.as_known_at_unix_ms
            && scope.as_known_at_unix_ms < provenance.authority_effective_until_unix_ms)
    {
        result
            .unverified
            .insert(format!("{label}_EXECUTION_PROVENANCE_NOT_VALID_AT_CUTOFF"));
    }

    for optional_ref in [
        provenance.etl_pipeline_ref.as_deref(),
        provenance.database_view_ref.as_deref(),
        provenance.replica_ref.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if !valid_id(optional_ref) {
            result
                .rejected
                .insert(format!("{label}_EXECUTION_LINEAGE_INVALID"));
        }
    }
    for dependency in &provenance.lineage_dependency_refs {
        if !valid_id(dependency) {
            result
                .rejected
                .insert(format!("{label}_DEPENDENCY_REFERENCE_INVALID"));
        }
    }
}

fn verify_path_semantics(
    query: &QueryPath,
    scope: &ClaimScope,
    catalogue: &SourceCatalogue,
    manifest: &RequiredRelationManifest,
    label: &str,
) -> PathResult {
    let mut result = PathResult::default();

    match query_semantic_commitment_sha256(&query.query_semantics) {
        Ok(expected) if expected == query.semantic_commitment_sha256 => {}
        _ => {
            result
                .rejected
                .insert(format!("{label}_SEMANTIC_COMMITMENT_MISMATCH"));
        }
    }

    verify_execution_provenance(&query.provenance, scope, label, &mut result);

    let mut definitions = BTreeMap::new();
    for definition in &catalogue.relation_definitions {
        if definitions
            .insert(definition.relation_family_ref.as_str(), definition)
            .is_some()
        {
            result
                .rejected
                .insert("DUPLICATE_CATALOGUE_RELATION_FAMILY".to_owned());
        }
    }

    let mut scans = BTreeMap::new();
    let mut aliases = BTreeSet::new();
    for scan in &query.query_semantics.scans {
        if !valid_id(&scan.alias) || !aliases.insert(scan.alias.as_str()) {
            result
                .rejected
                .insert(format!("{label}_DUPLICATE_OR_INVALID_SCAN_ALIAS"));
        }
        if scans
            .insert(scan.relation_family_ref.as_str(), scan)
            .is_some()
        {
            result
                .rejected
                .insert(format!("{label}_DUPLICATE_RELATION_SCAN"));
        }
        if !definitions.contains_key(scan.relation_family_ref.as_str()) {
            result
                .rejected
                .insert(format!("{label}_UNKNOWN_RELATION_FAMILY"));
        }
    }

    let mut joins = BTreeMap::new();
    for join in &query.query_semantics.joins {
        if !definitions.contains_key(join.parent_relation_family_ref.as_str())
            || !definitions.contains_key(join.relation_family_ref.as_str())
            || !scans.contains_key(join.parent_relation_family_ref.as_str())
            || !scans.contains_key(join.relation_family_ref.as_str())
        {
            result
                .rejected
                .insert(format!("{label}_JOIN_REFERENCES_UNKNOWN_OR_UNSCANNED_RELATION"));
        }
        let key = (
            join.parent_relation_family_ref.as_str(),
            join.relation_family_ref.as_str(),
        );
        if joins.insert(key, join).is_some() {
            result
                .rejected
                .insert(format!("{label}_DUPLICATE_RELATION_JOIN"));
        }
    }

    for obligation in &manifest.obligations {
        let Some(definition) = definitions.get(obligation.relation_family_ref.as_str()) else {
            if obligation.mandatory {
                result.gaps.insert(obligation.obligation_id.clone());
            }
            continue;
        };

        let Some(scan) = scans.get(obligation.relation_family_ref.as_str()) else {
            if obligation.mandatory {
                result.gaps.insert(obligation.obligation_id.clone());
            }
            continue;
        };

        let mut obligation_covered = true;
        if scan.source_object_ref != definition.source_object_ref
            || definition.source_system_ref != scope.source_system_ref
        {
            result
                .rejected
                .insert(format!("{label}_SOURCE_OBJECT_OR_SYSTEM_MISMATCH"));
            obligation_covered = false;
        }

        let projection = scan
            .projected_field_refs
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        if projection.len() != scan.projected_field_refs.len() {
            result
                .rejected
                .insert(format!("{label}_DUPLICATE_PROJECTED_FIELD"));
            obligation_covered = false;
        }
        let required_fields = definition
            .required_projection_field_refs
            .iter()
            .chain(obligation.required_projection_field_refs.iter())
            .collect::<BTreeSet<_>>();
        for field in required_fields {
            if !projection.contains(field.as_str()) {
                obligation_covered = false;
                result.gaps.insert(obligation.obligation_id.clone());
            }
        }

        let mut seen_predicates = BTreeSet::new();
        let mut subject_ok = false;
        let mut configuration_ok = false;
        let mut start_ok = false;
        let mut end_ok = false;

        for predicate in &scan.predicates {
            if !seen_predicates.insert(predicate.kind as u8) {
                result
                    .rejected
                    .insert(format!("{label}_DUPLICATE_QUERY_PREDICATE"));
                obligation_covered = false;
                continue;
            }

            match predicate.kind {
                PredicateKind::SubjectScope => {
                    subject_ok = predicate.field_ref == definition.subject_field_ref
                        && predicate.operator == QueryOperator::Equal
                        && predicate.operand_ref == scope.subject_ref;
                }
                PredicateKind::ConfigurationScope => {
                    configuration_ok =
                        predicate.field_ref == definition.configuration_field_ref
                            && predicate.operator == QueryOperator::Equal
                            && predicate.operand_ref == scope.configuration_ref;
                }
                PredicateKind::EffectiveStartBeforeWindowEnd => {
                    start_ok =
                        predicate.field_ref == definition.effective_from_field_ref
                            && predicate.operator == QueryOperator::LessThan
                            && predicate.operand_ref == WINDOW_END;
                }
                PredicateKind::EffectiveEndAfterWindowStart => {
                    end_ok =
                        predicate.field_ref == definition.effective_until_field_ref
                            && predicate.operator == QueryOperator::GreaterThan
                            && predicate.operand_ref == WINDOW_START;
                }
                PredicateKind::ApprovedExclusion => {
                    let allowed = predicate.approved_rule_ref.as_ref().is_some_and(|rule| {
                        obligation.allowed_exclusion_rule_refs.contains(rule)
                    });
                    if !allowed {
                        obligation_covered = false;
                        result.gaps.insert(obligation.obligation_id.clone());
                    }
                }
                PredicateKind::UnreviewedFilter => {
                    obligation_covered = false;
                    result.gaps.insert(obligation.obligation_id.clone());
                }
            }
        }

        if !subject_ok || !configuration_ok || !start_ok || !end_ok {
            obligation_covered = false;
            result.gaps.insert(obligation.obligation_id.clone());
        }

        match (
            definition.parent_relation_family_ref.as_deref(),
            definition.parent_join_field_ref.as_deref(),
            definition.relation_join_field_ref.as_deref(),
        ) {
            (None, None, None) => {}
            (Some(parent), Some(parent_field), Some(relation_field)) => {
                match joins.get(&(parent, obligation.relation_family_ref.as_str())) {
                    Some(join)
                        if join.parent_field_ref == parent_field
                            && join.relation_field_ref == relation_field
                            && matches!(
                                join.preservation,
                                JoinPreservation::PreserveRelation
                                    | JoinPreservation::PreserveBoth
                            ) => {}
                    _ => {
                        obligation_covered = false;
                        result.gaps.insert(obligation.obligation_id.clone());
                    }
                }
                if !scans.contains_key(parent) {
                    obligation_covered = false;
                    result.gaps.insert(obligation.obligation_id.clone());
                }
            }
            _ => {
                result
                    .rejected
                    .insert("CATALOGUE_JOIN_DEFINITION_INCOMPLETE".to_owned());
                obligation_covered = false;
            }
        }

        if obligation_covered {
            result
                .covered
                .insert(obligation.relation_family_ref.clone());
        }
    }

    result
}

fn verify_distinct_optional_identity(
    owner: &Option<String>,
    observer: &Option<String>,
    shared_reason: &str,
    unknown_reason: &str,
    reasons: &mut BTreeSet<String>,
) {
    match (owner.as_deref(), observer.as_deref()) {
        (Some(owner_ref), Some(observer_ref)) if owner_ref == observer_ref => {
            reasons.insert(shared_reason.to_owned());
        }
        (Some(_), Some(_)) => {}
        _ => {
            reasons.insert(unknown_reason.to_owned());
        }
    }
}

fn verify_independence(
    owner: &ExecutionProvenance,
    observer: &ExecutionProvenance,
    policy: &IndependencePolicy,
) -> BTreeSet<String> {
    let mut reasons = BTreeSet::new();

    if owner.authority_namespace == observer.authority_namespace {
        reasons.insert("OBSERVER_AUTHORITY_NAMESPACE_NOT_DISTINCT".to_owned());
    }
    if policy.require_distinct_adapter_build
        && owner.adapter_build_sha256 == observer.adapter_build_sha256
    {
        reasons.insert("OBSERVER_SHARES_ADAPTER_BUILD".to_owned());
    }
    if policy.require_distinct_query_compiler
        && owner.query_compiler_sha256 == observer.query_compiler_sha256
    {
        reasons.insert("OBSERVER_SHARES_QUERY_COMPILER".to_owned());
    }
    if policy.require_distinct_execution_domain
        && owner.execution_domain_ref == observer.execution_domain_ref
    {
        reasons.insert("OBSERVER_SHARES_EXECUTION_DOMAIN".to_owned());
    }
    if policy.require_distinct_control_plane
        && owner.control_plane_ref == observer.control_plane_ref
    {
        reasons.insert("OBSERVER_SHARES_CONTROL_PLANE".to_owned());
    }
    if policy.require_distinct_etl_pipeline {
        verify_distinct_optional_identity(
            &owner.etl_pipeline_ref,
            &observer.etl_pipeline_ref,
            "OBSERVER_SHARES_ETL_PIPELINE",
            "OBSERVER_ETL_PIPELINE_IDENTITY_UNVERIFIED",
            &mut reasons,
        );
    }
    if policy.require_distinct_database_view {
        verify_distinct_optional_identity(
            &owner.database_view_ref,
            &observer.database_view_ref,
            "OBSERVER_SHARES_DATABASE_VIEW",
            "OBSERVER_DATABASE_VIEW_IDENTITY_UNVERIFIED",
            &mut reasons,
        );
    }
    if policy.require_distinct_replica {
        verify_distinct_optional_identity(
            &owner.replica_ref,
            &observer.replica_ref,
            "OBSERVER_SHARES_REPLICA",
            "OBSERVER_REPLICA_IDENTITY_UNVERIFIED",
            &mut reasons,
        );
    }
    if policy.require_distinct_access_policy
        && owner.access_policy_ref == observer.access_policy_ref
    {
        reasons.insert("OBSERVER_SHARES_ACCESS_POLICY".to_owned());
    }

    let allowed = policy
        .allowed_shared_dependency_refs
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let owner_dependencies = owner
        .lineage_dependency_refs
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let observer_dependencies = observer
        .lineage_dependency_refs
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    for shared in owner_dependencies.intersection(&observer_dependencies) {
        if !allowed.contains(shared) {
            reasons.insert("OBSERVER_HAS_UNDECLARED_SHARED_DEPENDENCY".to_owned());
        }
    }

    reasons
}

pub fn evaluate(input: &Input) -> Assessment {
    let mut reasons = BTreeSet::new();
    let mut rejected = false;
    let mut unverified = false;
    let mut incomplete = false;
    let mut semantic_gap = false;
    let mut independence_unverified = false;

    if input.schema != SCHEMA {
        rejected = true;
        reasons.insert("SCHEMA_MISMATCH".to_owned());
    }
    if input.scope.window_start_unix_ms >= input.scope.window_end_unix_ms
        || !valid_sha(&input.scope.decision_context_sha256)
        || !valid_id(&input.scope.claim_id)
        || !valid_id(&input.scope.subject_ref)
        || !valid_id(&input.scope.configuration_ref)
        || !valid_id(&input.scope.source_system_ref)
    {
        rejected = true;
        reasons.insert("INVALID_CLAIM_SCOPE".to_owned());
    }

    let catalogue_sha = catalogue_commitment_sha256(&input.catalogue);
    let manifest_sha = required_relation_manifest_sha256(&input.required_relations);
    let catalogue_commitment_mismatch = match catalogue_sha {
        Ok(value) => value != input.catalogue.catalogue_sha256,
        Err(_) => true,
    };
    let relation_manifest_commitment_mismatch = match manifest_sha {
        Ok(value) => value != input.required_relations.manifest_sha256,
        Err(_) => true,
    };
    if catalogue_commitment_mismatch
        || input.catalogue.source_system_ref != input.scope.source_system_ref
    {
        rejected = true;
        reasons.insert("SOURCE_CATALOGUE_COMMITMENT_MISMATCH".to_owned());
    }
    if relation_manifest_commitment_mismatch
        || input.required_relations.catalogue_sha256 != input.catalogue.catalogue_sha256
        || input.required_relations.claim_id != input.scope.claim_id
        || input.required_relations.subject_ref != input.scope.subject_ref
        || input.required_relations.configuration_ref != input.scope.configuration_ref
        || input.required_relations.source_system_ref != input.scope.source_system_ref
        || input.required_relations.decision_context_sha256 != input.scope.decision_context_sha256
        || input.required_relations.window_start_unix_ms != input.scope.window_start_unix_ms
        || input.required_relations.window_end_unix_ms != input.scope.window_end_unix_ms
    {
        rejected = true;
        reasons.insert("REQUIRED_RELATION_MANIFEST_SCOPE_OR_COMMITMENT_MISMATCH".to_owned());
    }
    if !valid_sha(&input.required_relations.derived_from_obligation_manifest_sha256)
        || !valid_sha(&input.required_relations.derivation_profile_sha256)
    {
        rejected = true;
        reasons.insert("OBLIGATION_DERIVATION_COMMITMENT_INVALID".to_owned());
    }
    if input.required_relations.obligations.iter().any(|item| item.mandatory != item.hard_gate) {
        rejected = true;
        reasons.insert("REQUIRED_RELATION_OBLIGATION_HARD_GATE_SEVERITY_MISMATCH".to_owned());
    }
    if input.required_relations.obligations.iter().any(|item| {
        !valid_id(&item.obligation_id) || !valid_id(&item.requirement_source_ref)
            || !valid_id(&item.relation_family_ref)
    }) {
        rejected = true;
        reasons.insert("REQUIRED_RELATION_OBLIGATION_PROVENANCE_INVALID".to_owned());
    }
    if input.required_relations.verification_status == VerificationStatus::Failed {
        rejected = true;
        reasons.insert("REQUIRED_RELATION_MANIFEST_FAILED".to_owned());
    } else if input.required_relations.verification_status == VerificationStatus::Unverified {
        unverified = true;
        reasons.insert("REQUIRED_RELATION_MANIFEST_UNVERIFIED".to_owned());
    }
    if input.required_relations.receiver_first_seen_at_unix_ms > input.scope.as_known_at_unix_ms
        || !(input.required_relations.authority_effective_from_unix_ms
            <= input.scope.as_known_at_unix_ms
            && input.scope.as_known_at_unix_ms
                < input.required_relations.authority_effective_until_unix_ms)
    {
        unverified = true;
        reasons.insert("REQUIRED_RELATION_MANIFEST_NOT_VALID_AT_CUTOFF".to_owned());
    }

    let owner_result = verify_path_semantics(
        &input.owner_query,
        &input.scope,
        &input.catalogue,
        &input.required_relations,
        "OWNER",
    );
    reasons.extend(owner_result.rejected.iter().cloned());
    reasons.extend(owner_result.unverified.iter().cloned());
    reasons.extend(
        owner_result
            .gaps
            .iter()
            .map(|_| "OWNER_QUERY_SEMANTIC_COVERAGE_GAP".to_owned()),
    );
    rejected |= !owner_result.rejected.is_empty();
    unverified |= !owner_result.unverified.is_empty();
    semantic_gap |= !owner_result.gaps.is_empty();

    let mut observer_semantic_sha = None;
    let mut observer_covered = BTreeSet::new();
    let mut observer_uncovered = BTreeSet::new();
    let mut independent_observer_verified = false;

    if let Some(observer) = &input.observer_query {
        observer_semantic_sha = Some(observer.semantic_commitment_sha256.clone());
        let observer_result = verify_path_semantics(
            observer,
            &input.scope,
            &input.catalogue,
            &input.required_relations,
            "OBSERVER",
        );
        reasons.extend(observer_result.rejected.iter().cloned());
        reasons.extend(observer_result.unverified.iter().cloned());
        reasons.extend(
            observer_result
                .gaps
                .iter()
                .map(|_| "OBSERVER_QUERY_SEMANTIC_COVERAGE_GAP".to_owned()),
        );
        rejected |= !observer_result.rejected.is_empty();
        unverified |= !observer_result.unverified.is_empty();
        semantic_gap |= !observer_result.gaps.is_empty();
        observer_covered = observer_result.covered;
        observer_uncovered = observer_result.gaps;

        let independence_reasons = verify_independence(
            &input.owner_query.provenance,
            &observer.provenance,
            &input.independence_policy,
        );
        independence_unverified = !independence_reasons.is_empty();
        reasons.extend(independence_reasons);
        independent_observer_verified = !independence_unverified
            && !semantic_gap
            && owner_result.rejected.is_empty()
            && owner_result.unverified.is_empty()
            && observer_result.rejected.is_empty()
            && observer_result.unverified.is_empty();
    } else if input.independence_policy.require_observer {
        incomplete = true;
        reasons.insert("REQUIRED_INDEPENDENT_OBSERVER_MISSING".to_owned());
    }

    if input.independence_policy.require_observer && input.observer_query.is_some() {
        let required = input
            .required_relations
            .obligations
            .iter()
            .filter(|item| item.mandatory)
            .map(|item| item.relation_family_ref.as_str())
            .collect::<BTreeSet<_>>();
        let owner = owner_result
            .covered
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let observer = observer_covered
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        if !required.is_subset(&owner) || !required.is_subset(&observer) {
            semantic_gap = true;
            reasons.insert("OWNER_OBSERVER_RELATION_COVERAGE_NOT_PAIRED".to_owned());
        }
    }

    let disposition = if rejected {
        Disposition::Rejected
    } else if independence_unverified {
        Disposition::IndependenceUnverified
    } else if unverified {
        Disposition::Unverified
    } else if incomplete {
        Disposition::Incomplete
    } else if semantic_gap {
        Disposition::SemanticCoverageGap
    } else {
        Disposition::SemanticallyCovered
    };

    let mut uncovered_obligation_ids = owner_result.gaps.clone();
    uncovered_obligation_ids.extend(observer_uncovered);
    let covered_relation_families = if input.independence_policy.require_observer
        && input.observer_query.is_some()
    {
        owner_result
            .covered
            .intersection(&observer_covered)
            .cloned()
            .collect::<Vec<_>>()
    } else {
        owner_result.covered.iter().cloned().collect::<Vec<_>>()
    };

    Assessment {
        disposition,
        claim_id: input.scope.claim_id.clone(),
        subject_ref: input.scope.subject_ref.clone(),
        configuration_ref: input.scope.configuration_ref.clone(),
        source_system_ref: input.scope.source_system_ref.clone(),
        catalogue_sha256: input.catalogue.catalogue_sha256.clone(),
        required_relation_manifest_sha256: input.required_relations.manifest_sha256.clone(),
        owner_semantic_commitment_sha256: input.owner_query.semantic_commitment_sha256.clone(),
        observer_semantic_commitment_sha256: observer_semantic_sha,
        covered_relation_families,
        uncovered_obligation_ids: uncovered_obligation_ids.into_iter().collect(),
        independent_observer_verified,
        global_dependency_universe_proven: false,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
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

    fn build_path(
        path_ref: &str,
        authority: &str,
        adapter: &str,
        compiler: &str,
        domain: &str,
        control: &str,
        etl: &str,
        view: &str,
        replica: &str,
        access: &str,
    ) -> QueryPath {
        let semantics = QuerySemantics {
            scans: vec![
                RelationScan {
                    relation_family_ref: "relation:assembly".to_owned(),
                    source_object_ref: "object:assembly".to_owned(),
                    alias: "assembly".to_owned(),
                    projected_field_refs: vec![
                        "field:assembly:id".to_owned(),
                        "field:assembly:part".to_owned(),
                        "field:assembly:config".to_owned(),
                        "field:assembly:from".to_owned(),
                        "field:assembly:until".to_owned(),
                    ],
                    predicates: vec![
                        QueryPredicate { kind: PredicateKind::SubjectScope, field_ref: "field:assembly:part".to_owned(), operator: QueryOperator::Equal, operand_ref: "part:wing".to_owned(), approved_rule_ref: None },
                        QueryPredicate { kind: PredicateKind::ConfigurationScope, field_ref: "field:assembly:config".to_owned(), operator: QueryOperator::Equal, operand_ref: "configuration:r17".to_owned(), approved_rule_ref: None },
                        QueryPredicate { kind: PredicateKind::EffectiveStartBeforeWindowEnd, field_ref: "field:assembly:from".to_owned(), operator: QueryOperator::LessThan, operand_ref: WINDOW_END.to_owned(), approved_rule_ref: None },
                        QueryPredicate { kind: PredicateKind::EffectiveEndAfterWindowStart, field_ref: "field:assembly:until".to_owned(), operator: QueryOperator::GreaterThan, operand_ref: WINDOW_START.to_owned(), approved_rule_ref: None },
                    ],
                },
                RelationScan {
                    relation_family_ref: "relation:material-lot".to_owned(),
                    source_object_ref: "object:material-lot".to_owned(),
                    alias: "lot".to_owned(),
                    projected_field_refs: vec![
                        "field:lot:id".to_owned(),
                        "field:lot:assembly".to_owned(),
                        "field:lot:config".to_owned(),
                        "field:lot:from".to_owned(),
                        "field:lot:until".to_owned(),
                        "field:lot:grade".to_owned(),
                    ],
                    predicates: vec![
                        QueryPredicate { kind: PredicateKind::SubjectScope, field_ref: "field:lot:assembly".to_owned(), operator: QueryOperator::Equal, operand_ref: "part:wing".to_owned(), approved_rule_ref: None },
                        QueryPredicate { kind: PredicateKind::ConfigurationScope, field_ref: "field:lot:config".to_owned(), operator: QueryOperator::Equal, operand_ref: "configuration:r17".to_owned(), approved_rule_ref: None },
                        QueryPredicate { kind: PredicateKind::EffectiveStartBeforeWindowEnd, field_ref: "field:lot:from".to_owned(), operator: QueryOperator::LessThan, operand_ref: WINDOW_END.to_owned(), approved_rule_ref: None },
                        QueryPredicate { kind: PredicateKind::EffectiveEndAfterWindowStart, field_ref: "field:lot:until".to_owned(), operator: QueryOperator::GreaterThan, operand_ref: WINDOW_START.to_owned(), approved_rule_ref: None },
                    ],
                },
            ],
            joins: vec![RelationJoin {
                parent_relation_family_ref: "relation:assembly".to_owned(),
                relation_family_ref: "relation:material-lot".to_owned(),
                parent_field_ref: "field:assembly:id".to_owned(),
                relation_field_ref: "field:lot:assembly".to_owned(),
                preservation: JoinPreservation::PreserveRelation,
            }],
        };
        let semantic_commitment_sha256 = query_semantic_commitment_sha256(&semantics).unwrap();
        QueryPath {
            path_ref: path_ref.to_owned(),
            query_semantics: semantics,
            semantic_commitment_sha256,
            provenance: ExecutionProvenance {
                verification_status: VerificationStatus::Verified,
                authority_namespace: authority.to_owned(),
                receiver_first_seen_at_unix_ms: 95,
                authority_effective_from_unix_ms: 80,
                authority_effective_until_unix_ms: 200,
                adapter_build_sha256: sha(adapter),
                query_compiler_sha256: sha(compiler),
                execution_domain_ref: domain.to_owned(),
                control_plane_ref: control.to_owned(),
                etl_pipeline_ref: Some(etl.to_owned()),
                database_view_ref: Some(view.to_owned()),
                replica_ref: Some(replica.to_owned()),
                access_policy_ref: access.to_owned(),
                lineage_dependency_refs: vec![
                    "catalogue:materials-v1".to_owned(),
                    format!("adapter:{adapter}"),
                    format!("compiler:{compiler}"),
                    format!("etl:{etl}"),
                    format!("view:{view}"),
                    format!("replica:{replica}"),
                    format!("access:{access}"),
                ],
            },
        }
    }

    fn build_case() -> Input {
        let scope = ClaimScope {
            claim_id: "claim:wing-strength".to_owned(),
            subject_ref: "part:wing".to_owned(),
            configuration_ref: "configuration:r17".to_owned(),
            window_start_unix_ms: 100,
            window_end_unix_ms: 150,
            as_known_at_unix_ms: 100,
            decision_context_sha256: "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789".to_owned(),
            source_system_ref: "system:materials".to_owned(),
        };
        let mut catalogue = SourceCatalogue {
            catalogue_ref: "catalogue:materials".to_owned(),
            source_system_ref: "system:materials".to_owned(),
            version_ref: "version:1".to_owned(),
            relation_definitions: vec![
                RelationDefinition {
                    relation_family_ref: "relation:assembly".to_owned(),
                    source_object_ref: "object:assembly".to_owned(),
                    source_system_ref: "system:materials".to_owned(),
                    subject_field_ref: "field:assembly:part".to_owned(),
                    configuration_field_ref: "field:assembly:config".to_owned(),
                    effective_from_field_ref: "field:assembly:from".to_owned(),
                    effective_until_field_ref: "field:assembly:until".to_owned(),
                    required_projection_field_refs: vec![
                        "field:assembly:id".to_owned(),
                        "field:assembly:part".to_owned(),
                        "field:assembly:config".to_owned(),
                        "field:assembly:from".to_owned(),
                        "field:assembly:until".to_owned(),
                    ],
                    parent_relation_family_ref: None,
                    parent_join_field_ref: None,
                    relation_join_field_ref: None,
                },
                RelationDefinition {
                    relation_family_ref: "relation:material-lot".to_owned(),
                    source_object_ref: "object:material-lot".to_owned(),
                    source_system_ref: "system:materials".to_owned(),
                    subject_field_ref: "field:lot:assembly".to_owned(),
                    configuration_field_ref: "field:lot:config".to_owned(),
                    effective_from_field_ref: "field:lot:from".to_owned(),
                    effective_until_field_ref: "field:lot:until".to_owned(),
                    required_projection_field_refs: vec![
                        "field:lot:id".to_owned(),
                        "field:lot:assembly".to_owned(),
                        "field:lot:config".to_owned(),
                        "field:lot:from".to_owned(),
                        "field:lot:until".to_owned(),
                    ],
                    parent_relation_family_ref: Some("relation:assembly".to_owned()),
                    parent_join_field_ref: Some("field:assembly:id".to_owned()),
                    relation_join_field_ref: Some("field:lot:assembly".to_owned()),
                },
            ],
            catalogue_sha256: String::new(),
        };
        catalogue.catalogue_sha256 = catalogue_commitment_sha256(&catalogue).unwrap();

        let mut required_relations = RequiredRelationManifest {
            manifest_ref: "manifest:wing-relations".to_owned(),
            claim_id: scope.claim_id.clone(),
            subject_ref: scope.subject_ref.clone(),
            configuration_ref: scope.configuration_ref.clone(),
            window_start_unix_ms: scope.window_start_unix_ms,
            window_end_unix_ms: scope.window_end_unix_ms,
            source_system_ref: scope.source_system_ref.clone(),
            decision_context_sha256: scope.decision_context_sha256.clone(),
            catalogue_sha256: catalogue.catalogue_sha256.clone(),
            derived_from_obligation_manifest_sha256: sha("claim-obligation-manifest"),
            derivation_profile_sha256: sha("relation-derivation-profile"),
            verification_status: VerificationStatus::Verified,
            receiver_first_seen_at_unix_ms: 95,
            authority_effective_from_unix_ms: 80,
            authority_effective_until_unix_ms: 200,
            obligations: vec![
                RequiredRelationObligation {
                    obligation_id: "obligation:assembly".to_owned(),
                    obligation_kind: ObligationKindV0_1::ClaimIdentity,
                    mandatory: true,
                    hard_gate: true,
                    requirement_source_ref: "claim-spec:/claim_id".to_owned(),
                    relation_family_ref: "relation:assembly".to_owned(),
                    required_projection_field_refs: vec![],
                    allowed_exclusion_rule_refs: vec![],
                },
                RequiredRelationObligation {
                    obligation_id: "obligation:material-lot".to_owned(),
                    obligation_kind: ObligationKindV0_1::EvidenceIntegrity,
                    mandatory: true,
                    hard_gate: true,
                    requirement_source_ref: "claim-spec:/required_evidence_classes/structural-test".to_owned(),
                    relation_family_ref: "relation:material-lot".to_owned(),
                    required_projection_field_refs: vec!["field:lot:grade".to_owned()],
                    allowed_exclusion_rule_refs: vec![],
                },
            ],
            manifest_sha256: String::new(),
        };
        required_relations.manifest_sha256 =
            required_relation_manifest_sha256(&required_relations).unwrap();

        let owner = build_path(
            "path:owner", "owner:materials", "owner-adapter-v1", "owner-query-v1",
            "domain:owner", "control:owner", "etl:owner", "view:owner", "replica:owner", "access:owner",
        );
        let observer = build_path(
            "path:observer", "observer:audit", "observer-adapter-v1", "observer-query-v1",
            "domain:observer", "control:observer", "etl:observer", "view:observer", "replica:observer", "access:observer",
        );
        Input {
            schema: SCHEMA.to_owned(),
            scope,
            catalogue,
            required_relations,
            owner_query: owner,
            observer_query: Some(observer),
            independence_policy: IndependencePolicy {
                require_observer: true,
                require_distinct_adapter_build: true,
                require_distinct_query_compiler: true,
                require_distinct_execution_domain: true,
                require_distinct_control_plane: true,
                require_distinct_etl_pipeline: true,
                require_distinct_database_view: true,
                require_distinct_replica: true,
                require_distinct_access_policy: true,
                allowed_shared_dependency_refs: vec!["catalogue:materials-v1".to_owned()],
            },
        }
    }

    #[test]
    fn independently_derived_paths_cover_the_claim_derived_relation_manifest() {
        let result = evaluate(&build_case());
        assert_eq!(result.disposition, Disposition::SemanticallyCovered);
        assert!(result.independent_observer_verified);
        assert_eq!(result.covered_relation_families.len(), 2);
        assert!(!result.global_dependency_universe_proven);
        assert!(!result.physical_truth_established);
        assert!(!result.engineering_acceptance_granted);
        assert!(!result.physical_work_authorized);
        assert!(!result.assurance_state_mutated);
    }

    #[test]
    fn omitted_required_relation_is_a_semantic_gap() {
        let mut input = build_case();
        input.owner_query.query_semantics.scans.pop();
        input.owner_query.semantic_commitment_sha256 =
            query_semantic_commitment_sha256(&input.owner_query.query_semantics).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::SemanticCoverageGap);
        assert!(result
            .uncovered_obligation_ids
            .contains(&"obligation:material-lot".to_owned()));
    }

    #[test]
    fn inner_join_that_can_drop_relation_rows_is_a_semantic_gap() {
        let mut input = build_case();
        input.owner_query.query_semantics.joins[0].preservation = JoinPreservation::Inner;
        input.owner_query.semantic_commitment_sha256 =
            query_semantic_commitment_sha256(&input.owner_query.query_semantics).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::SemanticCoverageGap);
    }

    #[test]
    fn missing_required_projection_field_is_a_semantic_gap() {
        let mut input = build_case();
        input.owner_query.query_semantics.scans[1]
            .projected_field_refs
            .retain(|field| field != "field:lot:grade");
        input.owner_query.semantic_commitment_sha256 =
            query_semantic_commitment_sha256(&input.owner_query.query_semantics).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::SemanticCoverageGap);
    }

    #[test]
    fn unreviewed_filter_cannot_hide_required_relation_rows() {
        let mut input = build_case();
        input.owner_query.query_semantics.scans[1].predicates.push(QueryPredicate {
            kind: PredicateKind::UnreviewedFilter,
            field_ref: "field:lot:hazard-class".to_owned(),
            operator: QueryOperator::Equal,
            operand_ref: "low-only".to_owned(),
            approved_rule_ref: None,
        });
        input.owner_query.semantic_commitment_sha256 =
            query_semantic_commitment_sha256(&input.owner_query.query_semantics).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::SemanticCoverageGap);
    }

    #[test]
    fn missing_observer_etl_identity_is_not_independence() {
        let mut input = build_case();
        input.observer_query.as_mut().unwrap().provenance.etl_pipeline_ref = None;
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::IndependenceUnverified);
        assert!(!result.independent_observer_verified);
        assert!(result.reason_codes.iter().any(|code| {
            code == "OBSERVER_ETL_PIPELINE_IDENTITY_UNVERIFIED"
        }));
    }

    #[test]
    fn missing_owner_database_view_identity_is_not_independence() {
        let mut input = build_case();
        input.owner_query.provenance.database_view_ref = None;
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::IndependenceUnverified);
        assert!(!result.independent_observer_verified);
        assert!(result.reason_codes.iter().any(|code| {
            code == "OBSERVER_DATABASE_VIEW_IDENTITY_UNVERIFIED"
        }));
    }

    #[test]
    fn missing_both_replica_identities_is_not_independence() {
        let mut input = build_case();
        input.owner_query.provenance.replica_ref = None;
        input.observer_query.as_mut().unwrap().provenance.replica_ref = None;
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::IndependenceUnverified);
        assert!(!result.independent_observer_verified);
        assert!(result.reason_codes.iter().any(|code| {
            code == "OBSERVER_REPLICA_IDENTITY_UNVERIFIED"
        }));
    }

    #[test]
    fn shared_query_compiler_and_shared_etl_defeat_independence() {
        let mut input = build_case();
        let observer = input.observer_query.as_mut().unwrap();
        observer.provenance.query_compiler_sha256 =
            input.owner_query.provenance.query_compiler_sha256.clone();
        observer.provenance.etl_pipeline_ref =
            input.owner_query.provenance.etl_pipeline_ref.clone();
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::IndependenceUnverified);
        assert!(!result.independent_observer_verified);
    }

    #[test]
    fn late_observer_receipt_cannot_backfill_historical_knowledge() {
        let mut input = build_case();
        input.observer_query.as_mut().unwrap().provenance.receiver_first_seen_at_unix_ms = 101;
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::Unverified);
    }

    #[test]
    fn catalogue_manifest_and_query_set_order_is_canonical() {
        let mut input = build_case();
        let baseline = evaluate(&input);
        input.catalogue.relation_definitions.reverse();
        for definition in &mut input.catalogue.relation_definitions {
            definition.required_projection_field_refs.reverse();
        }
        input.catalogue.catalogue_sha256 =
            catalogue_commitment_sha256(&input.catalogue).unwrap();
        input.required_relations.catalogue_sha256 = input.catalogue.catalogue_sha256.clone();
        input.required_relations.obligations.reverse();
        for obligation in &mut input.required_relations.obligations {
            obligation.required_projection_field_refs.reverse();
            obligation.allowed_exclusion_rule_refs.reverse();
        }
        input.required_relations.manifest_sha256 =
            required_relation_manifest_sha256(&input.required_relations).unwrap();

        for path in [&mut input.owner_query, input.observer_query.as_mut().unwrap()] {
            path.query_semantics.scans.reverse();
            for scan in &mut path.query_semantics.scans {
                scan.projected_field_refs.reverse();
                scan.predicates.reverse();
            }
            path.query_semantics.joins.reverse();
            path.semantic_commitment_sha256 =
                query_semantic_commitment_sha256(&path.query_semantics).unwrap();
        }

        let reordered = evaluate(&input);
        assert_eq!(baseline.disposition, reordered.disposition);
        assert_eq!(
            baseline.catalogue_sha256,
            reordered.catalogue_sha256
        );
        assert_eq!(
            baseline.required_relation_manifest_sha256,
            reordered.required_relation_manifest_sha256
        );
        assert_eq!(
            baseline.owner_semantic_commitment_sha256,
            reordered.owner_semantic_commitment_sha256
        );
        assert!(reordered.independent_observer_verified);
    }

    #[test]
    fn owner_observer_must_agree_on_semantics_not_just_relation_names() {
        let mut input = build_case();
        let observer = input.observer_query.as_mut().unwrap();
        observer.query_semantics.scans[1].predicates[0].operand_ref = "part:other".to_owned();
        observer.semantic_commitment_sha256 =
            query_semantic_commitment_sha256(&observer.query_semantics).unwrap();
        let result = evaluate(&input);
        assert_eq!(result.disposition, Disposition::SemanticCoverageGap);
    }
}
