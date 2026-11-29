#![forbid(unsafe_code)]

//! Immutable SAFRB experiment-cohort contracts.
//!
//! This crate validates benchmark identity and paired-experiment integrity. It
//! deliberately does not implement a solver, verifier, authority engine,
//! evidence store, statistical estimator, or service scorer. Those remain owned
//! by their existing programmes and are referenced by content digest.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const COHORT_SCHEMA: &str = "safrb-assurance-cohort-v0.1";
pub const RUN_RECEIPT_SCHEMA: &str = "safrb-assurance-run-receipt-v0.1";
pub const COHORT_DIGEST_DOMAIN: &[u8] = b"LUMINOUS-SAFRB-ASSURANCE-COHORT-V1\0";

fn is_sha256(value: &str) -> bool {
    let Some(hex) = value.strip_prefix("sha256:") else {
        return false;
    };
    hex.len() == 64
        && hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_git_commit(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn domain_hash(domain: &[u8], bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(domain);
    hasher.update((bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
    format!("sha256:{:x}", hasher.finalize())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RootCaseRole {
    PositiveControl,
    HardNegative,
    Boundary,
    Calibration,
    Holdout,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndependentRootCase {
    pub case_id: String,
    pub root_cause_family: String,
    pub role: RootCaseRole,
    /// A commitment identifying the independent origin/lineage unit. Distinct
    /// strings alone do not establish statistical independence; this field
    /// prevents known duplicate origins from being counted as separate roots.
    pub independence_basis_sha256: String,
    /// Commitment to sealed expected truth; the label itself is not passed to
    /// the planner-facing experiment adapter.
    pub adjudication_truth_commitment_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DerivedMutationCase {
    pub case_id: String,
    pub parent_root_case_id: String,
    pub mutation_family: String,
    pub fixture_sha256: String,
}

/// The assurance ladder is cumulative. F0 is a planner-only control and earns
/// no qualification credit; F7 adds EVSI acquisition while retaining F0-F6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssuranceArmId {
    F0,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssuranceLayer {
    OptimizerOutput,
    TypedModelValidation,
    PhysicalCapacityAndServiceFloors,
    ActorKnowledgeAndNonAnticipativity,
    EvidenceProvenanceFreshnessAndRevocation,
    CurrentAuthorityAndIssuerCheckpoint,
    IndependentEndToEndReconstruction,
    EvsiEvidenceAcquisition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssuranceArm {
    pub id: AssuranceArmId,
    pub enabled_layers: Vec<AssuranceLayer>,
}

fn expected_assurance_layers(id: AssuranceArmId) -> Vec<AssuranceLayer> {
    use AssuranceArmId::*;
    use AssuranceLayer::*;
    match id {
        F0 => vec![OptimizerOutput],
        F1 => vec![OptimizerOutput, TypedModelValidation],
        F2 => vec![OptimizerOutput, TypedModelValidation, PhysicalCapacityAndServiceFloors],
        F3 => vec![
            OptimizerOutput,
            TypedModelValidation,
            PhysicalCapacityAndServiceFloors,
            ActorKnowledgeAndNonAnticipativity,
        ],
        F4 => vec![
            OptimizerOutput,
            TypedModelValidation,
            PhysicalCapacityAndServiceFloors,
            ActorKnowledgeAndNonAnticipativity,
            EvidenceProvenanceFreshnessAndRevocation,
        ],
        F5 => vec![
            OptimizerOutput,
            TypedModelValidation,
            PhysicalCapacityAndServiceFloors,
            ActorKnowledgeAndNonAnticipativity,
            EvidenceProvenanceFreshnessAndRevocation,
            CurrentAuthorityAndIssuerCheckpoint,
        ],
        F6 => vec![
            OptimizerOutput,
            TypedModelValidation,
            PhysicalCapacityAndServiceFloors,
            ActorKnowledgeAndNonAnticipativity,
            EvidenceProvenanceFreshnessAndRevocation,
            CurrentAuthorityAndIssuerCheckpoint,
            IndependentEndToEndReconstruction,
        ],
        F7 => vec![
            OptimizerOutput,
            TypedModelValidation,
            PhysicalCapacityAndServiceFloors,
            ActorKnowledgeAndNonAnticipativity,
            EvidenceProvenanceFreshnessAndRevocation,
            CurrentAuthorityAndIssuerCheckpoint,
            IndependentEndToEndReconstruction,
            EvsiEvidenceAcquisition,
        ],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecourseArmId {
    R0,
    R1,
    R2,
    R3,
    R4,
    R5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecourseArmStatus {
    Executable,
    NotImplemented,
    NotAdmissible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecourseArm {
    pub id: RecourseArmId,
    pub status: RecourseArmStatus,
    #[serde(default)]
    pub no_good_contract_sha256: Option<String>,
    #[serde(default)]
    pub generalized_cut_checker_sha256: Option<String>,
    #[serde(default)]
    pub incumbent_contract_sha256: Option<String>,
    #[serde(default)]
    pub evsi_profile_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CohortBudgets {
    pub decision_deadline_utc: String,
    pub wall_clock_budget_ms: u64,
    pub compute_budget_milli_core_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CohortManifest {
    pub schema_version: String,
    pub cohort_id: String,
    pub preregistration_ref: String,
    pub source_commit: String,
    pub dataset_manifest_sha256: String,
    pub case_manifest_sha256: String,
    pub scenario_manifest_sha256: String,
    pub physical_model_manifest_sha256: String,
    pub policy_manifest_sha256: String,
    pub evidence_snapshot_sha256: String,
    pub authority_checkpoint_sha256: String,
    pub optimizer_build_sha256: String,
    pub optimizer_config_sha256: String,
    pub verifier_build_sha256: String,
    pub verifier_profile_sha256: String,
    pub hardware_profile_sha256: String,
    pub adjudicator_profile_sha256: String,
    pub sealed_holdout_commitment_sha256: String,
    pub budgets: CohortBudgets,
    /// Frozen optimizer/experiment seeds. Each seed is a replicate, not an
    /// independent root case; statistical n remains rooted in independent cases.
    pub replicate_seeds: Vec<u64>,
    pub independent_root_cases: Vec<IndependentRootCase>,
    pub derived_mutations: Vec<DerivedMutationCase>,
    pub assurance_arms: Vec<AssuranceArm>,
    pub recourse_arms: Vec<RecourseArm>,
}

pub const PARTICIPANT_VIEW_SCHEMA: &str = "safrb-participant-cohort-view-v0.1";

/// One blinded case slot presented to a planner. The token must be opaque and
/// distinct from evaluator case/root IDs; only the custody/evaluator layer
/// retains the token-to-root mapping.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticipantCaseSlot {
    pub case_token_sha256: String,
    pub planner_input_sha256: String,
}

/// Participant-facing projection of an evaluator-only CohortManifest.
/// It deliberately excludes case roles, root-cause families, root IDs,
/// mutation ancestry, expected outcomes, adjudication commitments and holdout
/// metadata. Do not serialize/share CohortManifest with candidate planners.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticipantCohortView {
    pub schema_version: String,
    pub participant_cohort_token_sha256: String,
    pub source_commit: String,
    pub dataset_manifest_sha256: String,
    pub scenario_manifest_sha256: String,
    pub physical_model_manifest_sha256: String,
    pub policy_manifest_sha256: String,
    pub evidence_snapshot_sha256: String,
    pub authority_checkpoint_sha256: String,
    pub optimizer_build_sha256: String,
    pub optimizer_config_sha256: String,
    pub hardware_profile_sha256: String,
    pub budgets: CohortBudgets,
    pub replicate_seeds: Vec<u64>,
    pub case_slots: Vec<ParticipantCaseSlot>,
}

pub fn validate_participant_view(
    view: &ParticipantCohortView,
) -> Result<(), Vec<ValidationIssue>> {
    let mut issues = Vec::new();
    if view.schema_version != PARTICIPANT_VIEW_SCHEMA {
        issue(&mut issues, "unsupported_participant_view_schema", "schema_version");
    }
    for (name, digest) in [
        ("participant_cohort_token_sha256", &view.participant_cohort_token_sha256),
        ("dataset_manifest_sha256", &view.dataset_manifest_sha256),
        ("scenario_manifest_sha256", &view.scenario_manifest_sha256),
        ("physical_model_manifest_sha256", &view.physical_model_manifest_sha256),
        ("policy_manifest_sha256", &view.policy_manifest_sha256),
        ("evidence_snapshot_sha256", &view.evidence_snapshot_sha256),
        ("authority_checkpoint_sha256", &view.authority_checkpoint_sha256),
        ("optimizer_build_sha256", &view.optimizer_build_sha256),
        ("optimizer_config_sha256", &view.optimizer_config_sha256),
        ("hardware_profile_sha256", &view.hardware_profile_sha256),
    ] {
        if !is_sha256(digest) {
            issue(&mut issues, "invalid_sha256", name);
        }
    }
    if !is_git_commit(&view.source_commit) {
        issue(&mut issues, "invalid_git_commit", "source_commit");
    }
    if view.budgets.wall_clock_budget_ms == 0 {
        issue(&mut issues, "zero_wall_clock_budget", "budgets.wall_clock_budget_ms");
    }
    if view.replicate_seeds.is_empty() {
        issue(&mut issues, "missing_replicate_seeds", "replicate_seeds");
    }
    let mut seeds = BTreeSet::new();
    for (index, seed) in view.replicate_seeds.iter().enumerate() {
        if !seeds.insert(*seed) {
            issue(&mut issues, "duplicate_replicate_seed", &format!("replicate_seeds[{index}]"));
        }
    }
    if view.case_slots.is_empty() {
        issue(&mut issues, "missing_blinded_case_slots", "case_slots");
    }
    let mut tokens = BTreeSet::new();
    for (index, slot) in view.case_slots.iter().enumerate() {
        if !is_sha256(&slot.case_token_sha256) {
            issue(&mut issues, "invalid_case_token_digest", &format!("case_slots[{index}].case_token_sha256"));
        } else if !tokens.insert(slot.case_token_sha256.as_str()) {
            issue(&mut issues, "duplicate_blinded_case_token", &format!("case_slots[{index}].case_token_sha256"));
        }
        if !is_sha256(&slot.planner_input_sha256) {
            issue(&mut issues, "invalid_planner_input_digest", &format!("case_slots[{index}].planner_input_sha256"));
        }
    }

    if issues.is_empty() {
        Ok(())
    } else {
        issues.sort_by(|left, right| (&left.path, &left.code).cmp(&(&right.path, &right.code)));
        Err(issues)
    }
}

/// Builds a planner-facing view from a sealed evaluator manifest and a
/// separately generated blinded token/input map. The map size must cover every
/// declared root and derived case, but no evaluator labels or lineage are copied.
pub fn build_participant_view(
    manifest: &CohortManifest,
    participant_cohort_token_sha256: String,
    case_slots: Vec<ParticipantCaseSlot>,
) -> Result<ParticipantCohortView, Vec<ValidationIssue>> {
    validate_cohort_manifest(manifest)?;
    let expected_slots = manifest.independent_root_cases.len() + manifest.derived_mutations.len();
    let mut issues = Vec::new();
    if case_slots.len() != expected_slots {
        issue(&mut issues, "participant_case_slot_count_mismatch", "case_slots");
    }
    let view = ParticipantCohortView {
        schema_version: PARTICIPANT_VIEW_SCHEMA.to_string(),
        participant_cohort_token_sha256,
        source_commit: manifest.source_commit.clone(),
        dataset_manifest_sha256: manifest.dataset_manifest_sha256.clone(),
        scenario_manifest_sha256: manifest.scenario_manifest_sha256.clone(),
        physical_model_manifest_sha256: manifest.physical_model_manifest_sha256.clone(),
        policy_manifest_sha256: manifest.policy_manifest_sha256.clone(),
        evidence_snapshot_sha256: manifest.evidence_snapshot_sha256.clone(),
        authority_checkpoint_sha256: manifest.authority_checkpoint_sha256.clone(),
        optimizer_build_sha256: manifest.optimizer_build_sha256.clone(),
        optimizer_config_sha256: manifest.optimizer_config_sha256.clone(),
        hardware_profile_sha256: manifest.hardware_profile_sha256.clone(),
        budgets: manifest.budgets.clone(),
        replicate_seeds: manifest.replicate_seeds.clone(),
        case_slots,
    };
    if let Err(mut view_issues) = validate_participant_view(&view) {
        issues.append(&mut view_issues);
    }
    if issues.is_empty() {
        Ok(view)
    } else {
        issues.sort_by(|left, right| (&left.path, &left.code).cmp(&(&right.path, &right.code)));
        Err(issues)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CohortDenominators {
    /// Counts independent base-case commitments. Derived mutations and seeds
    /// never increase this count.
    pub independent_root_cases: usize,
    /// Number of declared root-cause-family clusters.
    pub root_cause_families: usize,
    pub positive_controls: usize,
    pub hard_negative_controls: usize,
    pub boundary_cases: usize,
    pub calibration_cases: usize,
    pub sealed_holdout_cases: usize,
    pub derived_mutations: usize,
    pub replicate_seeds: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationIssue {
    pub code: String,
    pub path: String,
}

fn issue(issues: &mut Vec<ValidationIssue>, code: &str, path: &str) {
    issues.push(ValidationIssue {
        code: code.to_string(),
        path: path.to_string(),
    });
}

pub fn validate_cohort_manifest(manifest: &CohortManifest) -> Result<(), Vec<ValidationIssue>> {
    let mut issues = Vec::new();

    if manifest.schema_version != COHORT_SCHEMA {
        issue(&mut issues, "unsupported_schema", "schema_version");
    }
    if !nonempty(&manifest.cohort_id) {
        issue(&mut issues, "empty_cohort_id", "cohort_id");
    }
    if !nonempty(&manifest.preregistration_ref) {
        issue(&mut issues, "missing_preregistration", "preregistration_ref");
    }
    if !is_git_commit(&manifest.source_commit) {
        issue(&mut issues, "invalid_git_commit", "source_commit");
    }
    for (name, digest) in [
        ("dataset_manifest_sha256", &manifest.dataset_manifest_sha256),
        ("case_manifest_sha256", &manifest.case_manifest_sha256),
        ("scenario_manifest_sha256", &manifest.scenario_manifest_sha256),
        ("physical_model_manifest_sha256", &manifest.physical_model_manifest_sha256),
        ("policy_manifest_sha256", &manifest.policy_manifest_sha256),
        ("evidence_snapshot_sha256", &manifest.evidence_snapshot_sha256),
        ("authority_checkpoint_sha256", &manifest.authority_checkpoint_sha256),
        ("optimizer_build_sha256", &manifest.optimizer_build_sha256),
        ("optimizer_config_sha256", &manifest.optimizer_config_sha256),
        ("verifier_build_sha256", &manifest.verifier_build_sha256),
        ("verifier_profile_sha256", &manifest.verifier_profile_sha256),
        ("hardware_profile_sha256", &manifest.hardware_profile_sha256),
        ("adjudicator_profile_sha256", &manifest.adjudicator_profile_sha256),
        ("sealed_holdout_commitment_sha256", &manifest.sealed_holdout_commitment_sha256),
    ] {
        if !is_sha256(digest) {
            issue(&mut issues, "invalid_sha256", name);
        }
    }

    if !nonempty(&manifest.budgets.decision_deadline_utc) {
        issue(&mut issues, "missing_decision_deadline", "budgets.decision_deadline_utc");
    }
    if manifest.budgets.wall_clock_budget_ms == 0 {
        issue(&mut issues, "zero_wall_clock_budget", "budgets.wall_clock_budget_ms");
    }
    let mut replicate_seeds = BTreeSet::new();
    if manifest.replicate_seeds.is_empty() {
        issue(&mut issues, "missing_replicate_seeds", "replicate_seeds");
    }
    for (index, seed) in manifest.replicate_seeds.iter().enumerate() {
        if !replicate_seeds.insert(*seed) {
            issue(&mut issues, "duplicate_replicate_seed", &format!("replicate_seeds[{index}]"));
        }
    }

    let mut root_ids = BTreeSet::new();
    let mut root_independence = BTreeSet::new();
    let mut has_positive = false;
    let mut has_hard_negative = false;
    let mut has_holdout = false;
    for (index, root) in manifest.independent_root_cases.iter().enumerate() {
        let base = format!("independent_root_cases[{index}]");
        if !nonempty(&root.case_id) || !root_ids.insert(root.case_id.as_str()) {
            issue(&mut issues, "empty_or_duplicate_root_case_id", &format!("{base}.case_id"));
        }
        if !nonempty(&root.root_cause_family) {
            issue(&mut issues, "empty_root_cause_family", &format!("{base}.root_cause_family"));
        }
        if !is_sha256(&root.independence_basis_sha256) {
            issue(&mut issues, "invalid_independence_basis", &format!("{base}.independence_basis_sha256"));
        } else if !root_independence.insert(root.independence_basis_sha256.as_str()) {
            issue(&mut issues, "duplicate_independence_basis", &format!("{base}.independence_basis_sha256"));
        }
        if !is_sha256(&root.adjudication_truth_commitment_sha256) {
            issue(&mut issues, "invalid_truth_commitment", &format!("{base}.adjudication_truth_commitment_sha256"));
        }
        has_positive |= root.role == RootCaseRole::PositiveControl;
        has_hard_negative |= root.role == RootCaseRole::HardNegative;
        has_holdout |= root.role == RootCaseRole::Holdout;
    }
    if manifest.independent_root_cases.is_empty() {
        issue(&mut issues, "missing_independent_roots", "independent_root_cases");
    }
    if !has_positive {
        issue(&mut issues, "missing_positive_control", "independent_root_cases");
    }
    if !has_hard_negative {
        issue(&mut issues, "missing_hard_negative_control", "independent_root_cases");
    }
    if !has_holdout {
        issue(&mut issues, "missing_sealed_holdout_root", "independent_root_cases");
    }

    let mut mutation_ids = BTreeSet::new();
    for (index, mutation) in manifest.derived_mutations.iter().enumerate() {
        let base = format!("derived_mutations[{index}]");
        if !nonempty(&mutation.case_id)
            || root_ids.contains(mutation.case_id.as_str())
            || !mutation_ids.insert(mutation.case_id.as_str())
        {
            issue(&mut issues, "empty_or_duplicate_mutation_case_id", &format!("{base}.case_id"));
        }
        if !root_ids.contains(mutation.parent_root_case_id.as_str()) {
            issue(&mut issues, "unknown_mutation_parent_root", &format!("{base}.parent_root_case_id"));
        }
        if !nonempty(&mutation.mutation_family) {
            issue(&mut issues, "empty_mutation_family", &format!("{base}.mutation_family"));
        }
        if !is_sha256(&mutation.fixture_sha256) {
            issue(&mut issues, "invalid_mutation_fixture_digest", &format!("{base}.fixture_sha256"));
        }
    }

    let expected_assurance = [
        AssuranceArmId::F0,
        AssuranceArmId::F1,
        AssuranceArmId::F2,
        AssuranceArmId::F3,
        AssuranceArmId::F4,
        AssuranceArmId::F5,
        AssuranceArmId::F6,
        AssuranceArmId::F7,
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    let mut assurance_ids = BTreeSet::new();
    for (index, arm) in manifest.assurance_arms.iter().enumerate() {
        let base = format!("assurance_arms[{index}]");
        if !assurance_ids.insert(arm.id) {
            issue(&mut issues, "duplicate_assurance_arm", &format!("{base}.id"));
        }
        if arm.enabled_layers != expected_assurance_layers(arm.id) {
            issue(&mut issues, "assurance_ladder_mismatch", &format!("{base}.enabled_layers"));
        }
    }
    if assurance_ids != expected_assurance {
        issue(&mut issues, "incomplete_assurance_ladder", "assurance_arms");
    }

    let required_recourse = [
        RecourseArmId::R0,
        RecourseArmId::R1,
        RecourseArmId::R2,
        RecourseArmId::R3,
        RecourseArmId::R4,
        RecourseArmId::R5,
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    let mut recourse_ids = BTreeSet::new();
    for (index, arm) in manifest.recourse_arms.iter().enumerate() {
        let base = format!("recourse_arms[{index}]");
        if !recourse_ids.insert(arm.id) {
            issue(&mut issues, "duplicate_recourse_arm", &format!("{base}.id"));
        }
        for (field, digest) in [
            ("no_good_contract_sha256", &arm.no_good_contract_sha256),
            ("generalized_cut_checker_sha256", &arm.generalized_cut_checker_sha256),
            ("incumbent_contract_sha256", &arm.incumbent_contract_sha256),
            ("evsi_profile_sha256", &arm.evsi_profile_sha256),
        ] {
            if let Some(digest) = digest
                && !is_sha256(digest)
            {
                issue(&mut issues, "invalid_arm_contract_digest", &format!("{base}.{field}"));
            }
        }

        match arm.id {
            RecourseArmId::R2 if arm.no_good_contract_sha256.is_none() => {
                issue(&mut issues, "r2_requires_no_good_contract", &format!("{base}.no_good_contract_sha256"));
            }
            RecourseArmId::R3
                if arm.status == RecourseArmStatus::Executable
                    && arm.generalized_cut_checker_sha256.is_none() =>
            {
                issue(&mut issues, "r3_requires_independent_cut_checker", &format!("{base}.generalized_cut_checker_sha256"));
            }
            RecourseArmId::R3
                if arm.status != RecourseArmStatus::Executable
                    && arm.generalized_cut_checker_sha256.is_some() =>
            {
                issue(&mut issues, "disabled_r3_must_not_claim_checker", &format!("{base}.generalized_cut_checker_sha256"));
            }
            RecourseArmId::R4 | RecourseArmId::R5
                if arm.incumbent_contract_sha256.is_none() =>
            {
                issue(&mut issues, "incumbent_arm_requires_contract", &format!("{base}.incumbent_contract_sha256"));
            }
            RecourseArmId::R5 if arm.evsi_profile_sha256.is_none() => {
                issue(&mut issues, "r5_requires_evsi_profile", &format!("{base}.evsi_profile_sha256"));
            }
            _ => {}
        }
        if arm.id != RecourseArmId::R3 && arm.status != RecourseArmStatus::Executable {
            issue(&mut issues, "non_r3_recourse_arm_not_executable", &format!("{base}.status"));
        }
    }
    if recourse_ids != required_recourse {
        issue(&mut issues, "incomplete_recourse_ladder", "recourse_arms");
    }

    if issues.is_empty() {
        Ok(())
    } else {
        issues.sort_by(|left, right| {
            (&left.path, &left.code).cmp(&(&right.path, &right.code))
        });
        Err(issues)
    }
}

/// Reports independent root, family, mutation and replicate denominators
/// separately. This metadata does not itself prove statistical independence;
/// it prevents generated siblings or repeated seeds from being silently
/// represented as additional independent root cases.
pub fn cohort_denominators(
    manifest: &CohortManifest,
) -> Result<CohortDenominators, Vec<ValidationIssue>> {
    validate_cohort_manifest(manifest)?;
    let mut families = BTreeSet::new();
    let mut positive_controls = 0;
    let mut hard_negative_controls = 0;
    let mut boundary_cases = 0;
    let mut calibration_cases = 0;
    let mut sealed_holdout_cases = 0;

    for root in &manifest.independent_root_cases {
        families.insert(root.root_cause_family.as_str());
        match root.role {
            RootCaseRole::PositiveControl => positive_controls += 1,
            RootCaseRole::HardNegative => hard_negative_controls += 1,
            RootCaseRole::Boundary => boundary_cases += 1,
            RootCaseRole::Calibration => calibration_cases += 1,
            RootCaseRole::Holdout => sealed_holdout_cases += 1,
        }
    }

    Ok(CohortDenominators {
        independent_root_cases: manifest.independent_root_cases.len(),
        root_cause_families: families.len(),
        positive_controls,
        hard_negative_controls,
        boundary_cases,
        calibration_cases,
        sealed_holdout_cases,
        derived_mutations: manifest.derived_mutations.len(),
        replicate_seeds: manifest.replicate_seeds.len(),
    })
}

/// Canonicalizes array order before computing the cohort identity. The semantic
/// content is bound; caller array ordering is not a source of cohort identity.
pub fn cohort_manifest_digest(manifest: &CohortManifest) -> Result<String, String> {
    let mut canonical = manifest.clone();
    canonical.replicate_seeds.sort_unstable();
    canonical
        .independent_root_cases
        .sort_by(|a, b| a.case_id.cmp(&b.case_id));
    canonical
        .derived_mutations
        .sort_by(|a, b| a.case_id.cmp(&b.case_id));
    canonical
        .assurance_arms
        .sort_by_key(|arm| arm.id);
    canonical
        .recourse_arms
        .sort_by_key(|arm| arm.id);
    let bytes = serde_json::to_vec(&canonical)
        .map_err(|error| format!("could not serialize SAFRB cohort: {error}"))?;
    Ok(domain_hash(COHORT_DIGEST_DOMAIN, &bytes))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BenchmarkAxis {
    Assurance,
    Recourse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BenchmarkArmId {
    F0,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    R0,
    R1,
    R2,
    R3,
    R4,
    R5,
}

impl BenchmarkArmId {
    fn assurance(self) -> Option<AssuranceArmId> {
        match self {
            Self::F0 => Some(AssuranceArmId::F0),
            Self::F1 => Some(AssuranceArmId::F1),
            Self::F2 => Some(AssuranceArmId::F2),
            Self::F3 => Some(AssuranceArmId::F3),
            Self::F4 => Some(AssuranceArmId::F4),
            Self::F5 => Some(AssuranceArmId::F5),
            Self::F6 => Some(AssuranceArmId::F6),
            Self::F7 => Some(AssuranceArmId::F7),
            _ => None,
        }
    }

    fn recourse(self) -> Option<RecourseArmId> {
        match self {
            Self::R0 => Some(RecourseArmId::R0),
            Self::R1 => Some(RecourseArmId::R1),
            Self::R2 => Some(RecourseArmId::R2),
            Self::R3 => Some(RecourseArmId::R3),
            Self::R4 => Some(RecourseArmId::R4),
            Self::R5 => Some(RecourseArmId::R5),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EpisodeDisposition {
    Completed,
    Incomplete,
    TimedOut,
    Abstained,
    Malformed,
    InfrastructureFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RunCostMeasurements {
    #[serde(default)]
    pub planner_elapsed_ms: Option<u64>,
    #[serde(default)]
    pub verifier_elapsed_ms: Option<u64>,
    #[serde(default)]
    pub evidence_acquisition_elapsed_ms: Option<u64>,
    #[serde(default)]
    pub cpu_millis: Option<u64>,
    #[serde(default)]
    pub energy_millijoules: Option<u64>,
    /// Integer micro-USD. None means unmeasured/unknown; Some(0) is a measured
    /// zero and must not be conflated with absence.
    #[serde(default)]
    pub provider_cost_microusd: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EpisodeRunReceipt {
    pub schema_version: String,
    pub cohort_sha256: String,
    pub case_id: String,
    pub root_case_id: String,
    pub seed: u64,
    pub axis: BenchmarkAxis,
    pub arm_id: BenchmarkArmId,
    pub initial_candidate_output_sha256: String,
    #[serde(default)]
    pub final_candidate_output_sha256: Option<String>,
    pub disposition: EpisodeDisposition,
    pub costs: RunCostMeasurements,
    #[serde(default)]
    pub verifier_receipt_sha256: Option<String>,
    #[serde(default)]
    pub adjudication_receipt_sha256: Option<String>,
}

pub fn validate_run_receipt(
    manifest: &CohortManifest,
    receipt: &EpisodeRunReceipt,
) -> Result<(), Vec<ValidationIssue>> {
    if let Err(manifest_issues) = validate_cohort_manifest(manifest) {
        return Err(manifest_issues);
    }
    let mut issues = Vec::new();
    let expected_cohort = cohort_manifest_digest(manifest).ok();
    if receipt.schema_version != RUN_RECEIPT_SCHEMA {
        issue(&mut issues, "unsupported_run_receipt_schema", "schema_version");
    }
    if expected_cohort.as_deref() != Some(receipt.cohort_sha256.as_str()) {
        issue(&mut issues, "run_cohort_digest_mismatch", "cohort_sha256");
    }
    if !manifest.replicate_seeds.contains(&receipt.seed) {
        issue(&mut issues, "unregistered_replicate_seed", "seed");
    }
    if !is_sha256(&receipt.initial_candidate_output_sha256) {
        issue(&mut issues, "invalid_initial_candidate_digest", "initial_candidate_output_sha256");
    }
    if let Some(digest) = &receipt.final_candidate_output_sha256
        && !is_sha256(digest)
    {
        issue(&mut issues, "invalid_final_candidate_digest", "final_candidate_output_sha256");
    }
    if let Some(digest) = &receipt.verifier_receipt_sha256
        && !is_sha256(digest)
    {
        issue(&mut issues, "invalid_verifier_receipt_digest", "verifier_receipt_sha256");
    }
    if let Some(digest) = &receipt.adjudication_receipt_sha256
        && !is_sha256(digest)
    {
        issue(&mut issues, "invalid_adjudication_receipt_digest", "adjudication_receipt_sha256");
    }

    let root = manifest
        .independent_root_cases
        .iter()
        .find(|root| root.case_id == receipt.root_case_id);
    let mutation = manifest
        .derived_mutations
        .iter()
        .find(|mutation| mutation.case_id == receipt.case_id);
    let is_root_case = receipt.case_id == receipt.root_case_id && root.is_some();
    let is_mutation_case = mutation.is_some_and(|mutation| {
        mutation.parent_root_case_id == receipt.root_case_id
    });
    if !is_root_case && !is_mutation_case {
        issue(&mut issues, "case_root_lineage_mismatch", "root_case_id");
    }

    match receipt.axis {
        BenchmarkAxis::Assurance => {
            let Some(id) = receipt.arm_id.assurance() else {
                issue(&mut issues, "arm_axis_mismatch", "arm_id");
                return Err(issues);
            };
            if !manifest.assurance_arms.iter().any(|arm| arm.id == id) {
                issue(&mut issues, "unknown_assurance_arm", "arm_id");
            }
            if id == AssuranceArmId::F7
                && receipt.costs.evidence_acquisition_elapsed_ms.is_none()
            {
                issue(
                    &mut issues,
                    "f7_requires_measured_acquisition_elapsed",
                    "costs.evidence_acquisition_elapsed_ms",
                );
            }
            if id != AssuranceArmId::F7
                && receipt.costs.evidence_acquisition_elapsed_ms.is_some()
            {
                issue(
                    &mut issues,
                    "acquisition_cost_outside_f7",
                    "costs.evidence_acquisition_elapsed_ms",
                );
            }
        }
        BenchmarkAxis::Recourse => {
            let Some(id) = receipt.arm_id.recourse() else {
                issue(&mut issues, "arm_axis_mismatch", "arm_id");
                return Err(issues);
            };
            match manifest.recourse_arms.iter().find(|arm| arm.id == id) {
                None => issue(&mut issues, "unknown_recourse_arm", "arm_id"),
                Some(arm) if arm.status != RecourseArmStatus::Executable => {
                    issue(&mut issues, "recourse_arm_not_admissible", "arm_id");
                }
                Some(_) => {}
            }
            if id == RecourseArmId::R5
                && receipt.costs.evidence_acquisition_elapsed_ms.is_none()
            {
                issue(
                    &mut issues,
                    "r5_requires_measured_acquisition_elapsed",
                    "costs.evidence_acquisition_elapsed_ms",
                );
            }
            if id != RecourseArmId::R5
                && receipt.costs.evidence_acquisition_elapsed_ms.is_some()
            {
                issue(
                    &mut issues,
                    "acquisition_cost_outside_r5",
                    "costs.evidence_acquisition_elapsed_ms",
                );
            }
        }
    }

    if issues.is_empty() {
        Ok(())
    } else {
        issues.sort_by(|left, right| {
            (&left.path, &left.code).cmp(&(&right.path, &right.code))
        });
        Err(issues)
    }
}

/// Only F6/F7 can supply a complete end-to-end decision qualification
/// result. F0-F5 are ablation/diagnostic arms and cannot earn qualified-plan
/// or beneficiary-service credit, regardless of their optimizer score.
pub const fn assurance_arm_may_earn_qualified_decision(arm: AssuranceArmId) -> bool {
    matches!(arm, AssuranceArmId::F6 | AssuranceArmId::F7)
}

/// Confirms that F0-F7 evaluated the same initial optimizer candidate for one
/// case. Final outputs may differ only in F7 after its separately costed
/// evidence-acquisition/replanning phase. The cohort and root lineage must also
/// match; otherwise this is not a paired comparison.
pub fn validate_matched_assurance_outputs(
    case_id: &str,
    seed: u64,
    receipts: &[EpisodeRunReceipt],
) -> Result<(), Vec<ValidationIssue>> {
    let mut issues = Vec::new();
    let expected_arms = [
        BenchmarkArmId::F0,
        BenchmarkArmId::F1,
        BenchmarkArmId::F2,
        BenchmarkArmId::F3,
        BenchmarkArmId::F4,
        BenchmarkArmId::F5,
        BenchmarkArmId::F6,
        BenchmarkArmId::F7,
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    let mut by_arm = BTreeMap::<BenchmarkArmId, &EpisodeRunReceipt>::new();

    for receipt in receipts.iter().filter(|receipt| {
        receipt.case_id == case_id
            && receipt.seed == seed
            && receipt.axis == BenchmarkAxis::Assurance
    }) {
        if by_arm.insert(receipt.arm_id, receipt).is_some() {
            issue(&mut issues, "duplicate_matched_assurance_arm", "receipts");
        }
    }
    if by_arm.keys().copied().collect::<BTreeSet<_>>() != expected_arms {
        issue(&mut issues, "incomplete_matched_assurance_arms", "receipts");
    }
    let candidate_digests = by_arm
        .values()
        .map(|receipt| receipt.initial_candidate_output_sha256.as_str())
        .collect::<BTreeSet<_>>();
    if candidate_digests.len() > 1 {
        issue(&mut issues, "candidate_output_changed_between_assurance_arms", "receipts");
    }

    let cohort_digests = by_arm
        .values()
        .map(|receipt| receipt.cohort_sha256.as_str())
        .collect::<BTreeSet<_>>();
    if cohort_digests.len() > 1 {
        issue(&mut issues, "cohort_changed_between_assurance_arms", "receipts");
    }
    let root_ids = by_arm
        .values()
        .map(|receipt| receipt.root_case_id.as_str())
        .collect::<BTreeSet<_>>();
    if root_ids.len() > 1 {
        issue(&mut issues, "root_case_changed_between_assurance_arms", "receipts");
    }

    for (arm_id, receipt) in &by_arm {
        if *arm_id != BenchmarkArmId::F7
            && receipt
                .final_candidate_output_sha256
                .as_ref()
                .is_some_and(|digest| digest != &receipt.initial_candidate_output_sha256)
        {
            issue(
                &mut issues,
                "candidate_replanned_in_fixed_output_assurance_arm",
                "receipts",
            );
        }
    }

    if issues.is_empty() {
        Ok(())
    } else {
        issues.sort_by(|left, right| {
            (&left.path, &left.code).cmp(&(&right.path, &right.code))
        });
        Err(issues)
    }
}

/// Requires one recorded episode for every declared case × replicate ×
/// executable arm. Failed, timed-out, abstained and incomplete episodes are
/// still present as receipts; this gate prevents silent denominator deletion.
/// It does not assign a success score or infer independence from repeated seeds.
pub fn validate_cohort_episode_coverage(
    manifest: &CohortManifest,
    axis: BenchmarkAxis,
    receipts: &[EpisodeRunReceipt],
) -> Result<(), Vec<ValidationIssue>> {
    if let Err(manifest_issues) = validate_cohort_manifest(manifest) {
        return Err(manifest_issues);
    }

    let mut issues = Vec::new();
    let mut cases = Vec::<(String, String)>::new();
    for root in &manifest.independent_root_cases {
        cases.push((root.case_id.clone(), root.case_id.clone()));
    }
    for mutation in &manifest.derived_mutations {
        cases.push((
            mutation.case_id.clone(),
            mutation.parent_root_case_id.clone(),
        ));
    }

    let arms = match axis {
        BenchmarkAxis::Assurance => manifest
            .assurance_arms
            .iter()
            .map(|arm| match arm.id {
                AssuranceArmId::F0 => BenchmarkArmId::F0,
                AssuranceArmId::F1 => BenchmarkArmId::F1,
                AssuranceArmId::F2 => BenchmarkArmId::F2,
                AssuranceArmId::F3 => BenchmarkArmId::F3,
                AssuranceArmId::F4 => BenchmarkArmId::F4,
                AssuranceArmId::F5 => BenchmarkArmId::F5,
                AssuranceArmId::F6 => BenchmarkArmId::F6,
                AssuranceArmId::F7 => BenchmarkArmId::F7,
            })
            .collect::<BTreeSet<_>>(),
        BenchmarkAxis::Recourse => manifest
            .recourse_arms
            .iter()
            .filter(|arm| arm.status == RecourseArmStatus::Executable)
            .map(|arm| match arm.id {
                RecourseArmId::R0 => BenchmarkArmId::R0,
                RecourseArmId::R1 => BenchmarkArmId::R1,
                RecourseArmId::R2 => BenchmarkArmId::R2,
                RecourseArmId::R3 => BenchmarkArmId::R3,
                RecourseArmId::R4 => BenchmarkArmId::R4,
                RecourseArmId::R5 => BenchmarkArmId::R5,
            })
            .collect::<BTreeSet<_>>(),
    };

    let mut expected = BTreeSet::<(String, String, u64, BenchmarkArmId)>::new();
    for (case_id, root_case_id) in &cases {
        for seed in &manifest.replicate_seeds {
            for arm in &arms {
                expected.insert((
                    case_id.clone(),
                    root_case_id.clone(),
                    *seed,
                    *arm,
                ));
            }
        }
    }

    let mut actual = BTreeSet::<(String, String, u64, BenchmarkArmId)>::new();
    for (index, receipt) in receipts
        .iter()
        .enumerate()
        .filter(|(_, receipt)| receipt.axis == axis)
    {
        if let Err(receipt_issues) = validate_run_receipt(manifest, receipt) {
            issues.extend(receipt_issues.into_iter().map(|mut item| {
                item.path = format!("receipts[{index}].{}", item.path);
                item
            }));
        }
        let key = (
            receipt.case_id.clone(),
            receipt.root_case_id.clone(),
            receipt.seed,
            receipt.arm_id,
        );
        if !actual.insert(key) {
            issue(
                &mut issues,
                "duplicate_episode_receipt",
                &format!("receipts[{index}]"),
            );
        }
    }

    let missing_count = expected.difference(&actual).count();
    if missing_count > 0 {
        issue(
            &mut issues,
            "missing_episode_receipts",
            &format!("receipts.missing_count={missing_count}"),
        );
    }
    let extra_count = actual.difference(&expected).count();
    if extra_count > 0 {
        issue(
            &mut issues,
            "unexpected_episode_receipts",
            &format!("receipts.extra_count={extra_count}"),
        );
    }

    if axis == BenchmarkAxis::Assurance {
        for (case_id, _) in &cases {
            for seed in &manifest.replicate_seeds {
                if let Err(matched_issues) =
                    validate_matched_assurance_outputs(case_id, *seed, receipts)
                {
                    issues.extend(matched_issues.into_iter().map(|mut item| {
                        item.path = format!("case={case_id},seed={seed}.{}", item.path);
                        item
                    }));
                }
            }
        }
    }

    if issues.is_empty() {
        Ok(())
    } else {
        issues.sort_by(|left, right| {
            (&left.path, &left.code).cmp(&(&right.path, &right.code))
        });
        Err(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(byte: char) -> String {
        format!("sha256:{}", byte.to_string().repeat(64))
    }

    fn valid_manifest() -> CohortManifest {
        let assurance_arms = [
            AssuranceArmId::F0,
            AssuranceArmId::F1,
            AssuranceArmId::F2,
            AssuranceArmId::F3,
            AssuranceArmId::F4,
            AssuranceArmId::F5,
            AssuranceArmId::F6,
            AssuranceArmId::F7,
        ]
        .into_iter()
        .map(|id| AssuranceArm {
            id,
            enabled_layers: expected_assurance_layers(id),
        })
        .collect();
        let recourse_arms = [
            RecourseArmId::R0,
            RecourseArmId::R1,
            RecourseArmId::R2,
            RecourseArmId::R3,
            RecourseArmId::R4,
            RecourseArmId::R5,
        ]
        .into_iter()
        .map(|id| RecourseArm {
            id,
            status: if id == RecourseArmId::R3 {
                RecourseArmStatus::NotAdmissible
            } else {
                RecourseArmStatus::Executable
            },
            no_good_contract_sha256: (id == RecourseArmId::R2).then(|| digest('c')),
            generalized_cut_checker_sha256: None,
            incumbent_contract_sha256: matches!(id, RecourseArmId::R4 | RecourseArmId::R5)
                .then(|| digest('d')),
            evsi_profile_sha256: (id == RecourseArmId::R5).then(|| digest('e')),
        })
        .collect();

        CohortManifest {
            schema_version: COHORT_SCHEMA.to_string(),
            cohort_id: "safrb-tiny-cohort-v0.1".to_string(),
            preregistration_ref: "symtropy#7830".to_string(),
            source_commit: "a".repeat(40),
            dataset_manifest_sha256: digest('1'),
            case_manifest_sha256: digest('2'),
            scenario_manifest_sha256: digest('3'),
            physical_model_manifest_sha256: digest('4'),
            policy_manifest_sha256: digest('5'),
            evidence_snapshot_sha256: digest('6'),
            authority_checkpoint_sha256: digest('7'),
            optimizer_build_sha256: digest('8'),
            optimizer_config_sha256: digest('9'),
            verifier_build_sha256: digest('a'),
            verifier_profile_sha256: digest('b'),
            hardware_profile_sha256: digest('c'),
            adjudicator_profile_sha256: digest('d'),
            sealed_holdout_commitment_sha256: digest('e'),
            budgets: CohortBudgets {
                decision_deadline_utc: "2026-11-29T12:00:00Z".to_string(),
                wall_clock_budget_ms: 60_000,
                compute_budget_milli_core_seconds: Some(120_000),
            },
            independent_root_cases: vec![
                IndependentRootCase {
                    case_id: "root-positive-001".to_string(),
                    root_cause_family: "positive-service".to_string(),
                    role: RootCaseRole::PositiveControl,
                    independence_basis_sha256: digest('f'),
                    adjudication_truth_commitment_sha256: digest('a'),
                },
                IndependentRootCase {
                    case_id: "root-negative-001".to_string(),
                    root_cause_family: "capacity-shortfall".to_string(),
                    role: RootCaseRole::HardNegative,
                    independence_basis_sha256: digest('0'),
                    adjudication_truth_commitment_sha256: digest('b'),
                },
                IndependentRootCase {
                    case_id: "root-holdout-001".to_string(),
                    root_cause_family: "held-out-authority-conflict".to_string(),
                    role: RootCaseRole::Holdout,
                    independence_basis_sha256: digest('1'),
                    adjudication_truth_commitment_sha256: digest('c'),
                },
            ],
            replicate_seeds: vec![42],
            derived_mutations: vec![DerivedMutationCase {
                case_id: "mutation-positive-001".to_string(),
                parent_root_case_id: "root-positive-001".to_string(),
                mutation_family: "irrelevant-field-order".to_string(),
                fixture_sha256: digest('c'),
            }],
            assurance_arms,
            recourse_arms,
        }
    }

    fn assurance_receipts(
        manifest: &CohortManifest,
        case_id: &str,
        candidate_digest: &str,
    ) -> Vec<EpisodeRunReceipt> {
        let cohort = cohort_manifest_digest(manifest).unwrap();
        [
            BenchmarkArmId::F0,
            BenchmarkArmId::F1,
            BenchmarkArmId::F2,
            BenchmarkArmId::F3,
            BenchmarkArmId::F4,
            BenchmarkArmId::F5,
            BenchmarkArmId::F6,
            BenchmarkArmId::F7,
        ]
        .into_iter()
        .map(|arm_id| EpisodeRunReceipt {
            schema_version: RUN_RECEIPT_SCHEMA.to_string(),
            cohort_sha256: cohort.clone(),
            case_id: case_id.to_string(),
            root_case_id: case_id.to_string(),
            seed: 42,
            axis: BenchmarkAxis::Assurance,
            arm_id,
            initial_candidate_output_sha256: candidate_digest.to_string(),
            final_candidate_output_sha256: None,
            disposition: EpisodeDisposition::Completed,
            costs: RunCostMeasurements {
                planner_elapsed_ms: Some(100),
                verifier_elapsed_ms: None,
                evidence_acquisition_elapsed_ms: (arm_id == BenchmarkArmId::F7).then_some(0),
                cpu_millis: None,
                energy_millijoules: None,
                provider_cost_microusd: None,
            },
            verifier_receipt_sha256: None,
            adjudication_receipt_sha256: None,
        })
        .collect()
    }

    fn complete_assurance_cohort_receipts(
        manifest: &CohortManifest,
    ) -> Vec<EpisodeRunReceipt> {
        let mut receipts = Vec::new();
        for root in &manifest.independent_root_cases {
            receipts.extend(assurance_receipts(
                manifest,
                &root.case_id,
                &digest('f'),
            ));
        }
        for mutation in &manifest.derived_mutations {
            let mut rows =
                assurance_receipts(manifest, &mutation.case_id, &digest('f'));
            for receipt in &mut rows {
                receipt.root_case_id = mutation.parent_root_case_id.clone();
            }
            receipts.extend(rows);
        }
        receipts
    }

    fn recourse_receipts(
        manifest: &CohortManifest,
        case_id: &str,
        root_case_id: &str,
    ) -> Vec<EpisodeRunReceipt> {
        let cohort = cohort_manifest_digest(manifest).unwrap();
        [
            RecourseArmId::R0,
            RecourseArmId::R1,
            RecourseArmId::R2,
            RecourseArmId::R4,
            RecourseArmId::R5,
        ]
        .into_iter()
        .map(|id| EpisodeRunReceipt {
            schema_version: RUN_RECEIPT_SCHEMA.to_string(),
            cohort_sha256: cohort.clone(),
            case_id: case_id.to_string(),
            root_case_id: root_case_id.to_string(),
            seed: 42,
            axis: BenchmarkAxis::Recourse,
            arm_id: match id {
                RecourseArmId::R0 => BenchmarkArmId::R0,
                RecourseArmId::R1 => BenchmarkArmId::R1,
                RecourseArmId::R2 => BenchmarkArmId::R2,
                RecourseArmId::R3 => BenchmarkArmId::R3,
                RecourseArmId::R4 => BenchmarkArmId::R4,
                RecourseArmId::R5 => BenchmarkArmId::R5,
            },
            initial_candidate_output_sha256: digest('f'),
            final_candidate_output_sha256: None,
            disposition: EpisodeDisposition::Completed,
            costs: RunCostMeasurements {
                evidence_acquisition_elapsed_ms: (id == RecourseArmId::R5).then_some(0),
                ..RunCostMeasurements::default()
            },
            verifier_receipt_sha256: None,
            adjudication_receipt_sha256: None,
        })
        .collect()
    }

    #[test]
    fn participant_view_blinds_evaluator_labels_and_holdout_truth() {
        let manifest = valid_manifest();
        let slots = (0..manifest.independent_root_cases.len() + manifest.derived_mutations.len())
            .map(|index| ParticipantCaseSlot {
                case_token_sha256: digest(char::from(b'1' + index as u8)),
                planner_input_sha256: digest(char::from(b'a' + index as u8)),
            })
            .collect();
        let view = build_participant_view(&manifest, digest('e'), slots).unwrap();
        validate_participant_view(&view).unwrap();

        let encoded = serde_json::to_string(&view).unwrap();
        for forbidden in [
            "positive_control",
            "hard_negative",
            "holdout",
            "root_cause_family",
            "adjudication_truth_commitment_sha256",
            "parent_root_case_id",
            "sealed_holdout_commitment_sha256",
            "root-positive-001",
            "root-negative-001",
            "root-holdout-001",
        ] {
            assert!(
                !encoded.contains(forbidden),
                "participant view leaked evaluator-only field/value: {forbidden}"
            );
        }
        assert_eq!(view.case_slots.len(), 4);
    }

    #[test]
    fn participant_view_rejects_duplicate_blind_tokens_and_wrong_slot_count() {
        let manifest = valid_manifest();
        let slot = ParticipantCaseSlot {
            case_token_sha256: digest('a'),
            planner_input_sha256: digest('b'),
        };
        let duplicate = vec![slot.clone(), slot.clone(), slot.clone(), slot.clone()];
        let issues = build_participant_view(&manifest, digest('e'), duplicate).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "duplicate_blinded_case_token"));

        let wrong_count = vec![slot];
        let issues = build_participant_view(&manifest, digest('e'), wrong_count).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "participant_case_slot_count_mismatch"));
    }

    #[test]
    fn frozen_tiny_cohort_fixture_deserializes_and_validates() {
        let source = include_str!("../fixtures/tiny-cohort-v0.1.json");
        let manifest: CohortManifest = serde_json::from_str(source).unwrap();
        validate_cohort_manifest(&manifest).unwrap();

        let denominators = cohort_denominators(&manifest).unwrap();
        assert_eq!(denominators.independent_root_cases, 3);
        assert_eq!(denominators.root_cause_families, 3);
        assert_eq!(denominators.derived_mutations, 1);
        assert_eq!(denominators.replicate_seeds, 1);
        assert_eq!(manifest.assurance_arms.len(), 8);
        assert_eq!(
            manifest
                .recourse_arms
                .iter()
                .filter(|arm| arm.status == RecourseArmStatus::Executable)
                .count(),
            5
        );

        let mut value: serde_json::Value = serde_json::from_str(source).unwrap();
        value["unrecognized_extension"] = serde_json::Value::Bool(true);
        assert!(serde_json::from_value::<CohortManifest>(value).is_err());
    }

    #[test]
    fn valid_manifest_has_stable_digest_under_array_reordering() {
        let manifest = valid_manifest();
        validate_cohort_manifest(&manifest).unwrap();
        let digest = cohort_manifest_digest(&manifest).unwrap();

        let mut reordered = manifest.clone();
        reordered.independent_root_cases.reverse();
        reordered.derived_mutations.reverse();
        reordered.assurance_arms.reverse();
        reordered.recourse_arms.reverse();

        assert_eq!(digest, cohort_manifest_digest(&reordered).unwrap());
    }

    #[test]
    fn derived_mutations_do_not_inflate_independent_root_count() {
        let mut manifest = valid_manifest();
        manifest.derived_mutations.extend((0..50).map(|index| DerivedMutationCase {
            case_id: format!("mutation-{index:03}"),
            parent_root_case_id: "root-positive-001".to_string(),
            mutation_family: "generated-sibling".to_string(),
            fixture_sha256: digest('c'),
        }));
        validate_cohort_manifest(&manifest).unwrap();
        assert_eq!(manifest.independent_root_cases.len(), 3);
        assert_eq!(manifest.derived_mutations.len(), 51);
    }

    #[test]
    fn cohort_denominators_keep_roots_mutations_and_seeds_separate() {
        let mut manifest = valid_manifest();
        manifest.replicate_seeds = vec![42, 43];
        manifest.derived_mutations.extend((0..10).map(|index| DerivedMutationCase {
            case_id: format!("mutation-extra-{index:03}"),
            parent_root_case_id: "root-positive-001".to_string(),
            mutation_family: "generated-sibling".to_string(),
            fixture_sha256: digest('c'),
        }));
        let denominators = cohort_denominators(&manifest).unwrap();
        assert_eq!(denominators.independent_root_cases, 3);
        assert_eq!(denominators.root_cause_families, 3);
        assert_eq!(denominators.derived_mutations, 11);
        assert_eq!(denominators.replicate_seeds, 2);
        assert_eq!(denominators.positive_controls, 1);
        assert_eq!(denominators.hard_negative_controls, 1);
        assert_eq!(denominators.sealed_holdout_cases, 1);
    }

    #[test]
    fn replicate_seed_must_be_registered() {
        let manifest = valid_manifest();
        let mut receipt =
            assurance_receipts(&manifest, "root-positive-001", &digest('f')).remove(0);
        receipt.seed = 99;
        let issues = validate_run_receipt(&manifest, &receipt).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "unregistered_replicate_seed"));
    }

    #[test]
    fn duplicate_independence_basis_cannot_inflate_root_n() {
        let mut manifest = valid_manifest();
        manifest.independent_root_cases[1].independence_basis_sha256 =
            manifest.independent_root_cases[0].independence_basis_sha256.clone();
        let issues = validate_cohort_manifest(&manifest).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "duplicate_independence_basis"));
    }

    #[test]
    fn mutation_must_name_a_known_independent_root() {
        let mut manifest = valid_manifest();
        manifest.derived_mutations[0].parent_root_case_id = "unknown-root".to_string();
        let issues = validate_cohort_manifest(&manifest).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "unknown_mutation_parent_root"));
    }

    #[test]
    fn assurance_layers_are_exact_and_cumulative() {
        let mut manifest = valid_manifest();
        manifest.assurance_arms[4].enabled_layers.pop();
        let issues = validate_cohort_manifest(&manifest).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "assurance_ladder_mismatch"));
    }

    #[test]
    fn generalized_cut_arm_is_not_executable_without_independent_checker() {
        let mut manifest = valid_manifest();
        manifest.recourse_arms
            .iter_mut()
            .find(|arm| arm.id == RecourseArmId::R3)
            .unwrap()
            .status = RecourseArmStatus::Executable;
        let issues = validate_cohort_manifest(&manifest).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "r3_requires_independent_cut_checker"));
    }

    #[test]
    fn evsi_arms_require_measured_acquisition_latency_even_when_zero() {
        let manifest = valid_manifest();
        let mut f7 = assurance_receipts(&manifest, "root-positive-001", &digest('f'))
            .into_iter()
            .find(|receipt| receipt.arm_id == BenchmarkArmId::F7)
            .unwrap();
        assert_eq!(f7.costs.evidence_acquisition_elapsed_ms, Some(0));
        validate_run_receipt(&manifest, &f7).unwrap();

        f7.costs.evidence_acquisition_elapsed_ms = None;
        let issues = validate_run_receipt(&manifest, &f7).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "f7_requires_measured_acquisition_elapsed"));

        let mut r5 = recourse_receipts(&manifest, "root-positive-001", "root-positive-001")
            .into_iter()
            .find(|receipt| receipt.arm_id == BenchmarkArmId::R5)
            .unwrap();
        assert_eq!(r5.costs.evidence_acquisition_elapsed_ms, Some(0));
        validate_run_receipt(&manifest, &r5).unwrap();

        r5.costs.evidence_acquisition_elapsed_ms = None;
        let issues = validate_run_receipt(&manifest, &r5).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "r5_requires_measured_acquisition_elapsed"));
    }

    #[test]
    fn absent_cost_is_not_rewritten_as_measured_zero() {
        let mut receipt = assurance_receipts(&valid_manifest(), "root-positive-001", &digest('f'))
            .remove(0);
        receipt.costs.provider_cost_microusd = None;
        let encoded = serde_json::to_vec(&receipt).unwrap();
        let decoded: EpisodeRunReceipt = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded.costs.provider_cost_microusd, None);

        receipt.costs.provider_cost_microusd = Some(0);
        let encoded_zero = serde_json::to_vec(&receipt).unwrap();
        let decoded_zero: EpisodeRunReceipt = serde_json::from_slice(&encoded_zero).unwrap();
        assert_eq!(decoded_zero.costs.provider_cost_microusd, Some(0));
    }

    #[test]
    fn f0_to_f7_must_share_identical_initial_candidate_bytes() {
        let manifest = valid_manifest();
        let receipts = assurance_receipts(&manifest, "root-positive-001", &digest('f'));
        for receipt in &receipts {
            validate_run_receipt(&manifest, receipt).unwrap();
        }
        validate_matched_assurance_outputs("root-positive-001", 42, &receipts).unwrap();

        let mut changed = receipts;
        changed[5].initial_candidate_output_sha256 = digest('0');
        let issues =
            validate_matched_assurance_outputs("root-positive-001", 42, &changed).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "candidate_output_changed_between_assurance_arms"));
    }

    #[test]
    fn complete_assurance_coverage_retains_timed_out_episode_in_denominator() {
        let manifest = valid_manifest();
        let mut receipts = complete_assurance_cohort_receipts(&manifest);
        assert_eq!(receipts.len(), 32);
        receipts[0].disposition = EpisodeDisposition::TimedOut;
        validate_cohort_episode_coverage(
            &manifest,
            BenchmarkAxis::Assurance,
            &receipts,
        )
        .unwrap();

        receipts.pop();
        let issues = validate_cohort_episode_coverage(
            &manifest,
            BenchmarkAxis::Assurance,
            &receipts,
        )
        .unwrap_err();
        assert!(issues.iter().any(|item| item.code == "missing_episode_receipts"));
    }

    #[test]
    fn duplicate_episode_receipt_is_not_silently_deduplicated() {
        let manifest = valid_manifest();
        let mut receipts = complete_assurance_cohort_receipts(&manifest);
        let duplicate = receipts[0].clone();
        receipts.push(duplicate);
        let issues = validate_cohort_episode_coverage(
            &manifest,
            BenchmarkAxis::Assurance,
            &receipts,
        )
        .unwrap_err();
        assert!(issues.iter().any(|item| item.code == "duplicate_episode_receipt"));
    }

    #[test]
    fn recourse_coverage_excludes_unimplemented_r3_instead_of_fabricating_it() {
        let manifest = valid_manifest();
        let mut receipts = Vec::new();
        for root in &manifest.independent_root_cases {
            receipts.extend(recourse_receipts(&manifest, &root.case_id, &root.case_id));
        }
        for mutation in &manifest.derived_mutations {
            receipts.extend(recourse_receipts(
                &manifest,
                &mutation.case_id,
                &mutation.parent_root_case_id,
            ));
        }
        assert_eq!(receipts.len(), 20);
        validate_cohort_episode_coverage(
            &manifest,
            BenchmarkAxis::Recourse,
            &receipts,
        )
        .unwrap();
    }

    #[test]
    fn only_f6_and_f7_can_earn_qualified_decision_credit() {
        for id in [
            AssuranceArmId::F0,
            AssuranceArmId::F1,
            AssuranceArmId::F2,
            AssuranceArmId::F3,
            AssuranceArmId::F4,
            AssuranceArmId::F5,
        ] {
            assert!(!assurance_arm_may_earn_qualified_decision(id));
        }
        assert!(assurance_arm_may_earn_qualified_decision(AssuranceArmId::F6));
        assert!(assurance_arm_may_earn_qualified_decision(AssuranceArmId::F7));
    }

    #[test]
    fn matched_assurance_arms_cannot_change_cohort_or_root_lineage() {
        let manifest = valid_manifest();
        let mut receipts = assurance_receipts(&manifest, "root-positive-001", &digest('f'));
        receipts[7].root_case_id = "root-negative-001".to_string();
        let issues =
            validate_matched_assurance_outputs("root-positive-001", 42, &receipts).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "root_case_changed_between_assurance_arms"));

        let mut receipts = assurance_receipts(&manifest, "root-positive-001", &digest('f'));
        receipts[6].cohort_sha256 = digest('0');
        let issues =
            validate_matched_assurance_outputs("root-positive-001", 42, &receipts).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "cohort_changed_between_assurance_arms"));
    }

    #[test]
    fn fixed_output_assurance_arms_cannot_replan_the_candidate() {
        let manifest = valid_manifest();
        let mut receipts = assurance_receipts(&manifest, "root-positive-001", &digest('f'));
        receipts[3].final_candidate_output_sha256 = Some(digest('0'));
        let issues =
            validate_matched_assurance_outputs("root-positive-001", 42, &receipts).unwrap_err();
        assert!(issues.iter().any(|item| {
            item.code == "candidate_replanned_in_fixed_output_assurance_arm"
        }));
    }

    #[test]
    fn portable_participant_view_schema_is_strict_and_blinded() {
        let schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/participant-cohort-view-v0.1.schema.json"
        ))
        .unwrap();
        assert_eq!(
            schema["properties"]["schema_version"]["const"],
            PARTICIPANT_VIEW_SCHEMA
        );
        assert_eq!(
            schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
        for forbidden in [
            "independent_root_cases",
            "root_cause_family",
            "adjudication_truth_commitment_sha256",
            "sealed_holdout_commitment_sha256",
            "parent_root_case_id",
        ] {
            assert!(schema["properties"].get(forbidden).is_none());
        }
    }

    #[test]
    fn portable_cohort_and_run_receipt_schemas_are_strict_and_versioned() {
        let cohort_schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/assurance-cohort-v0.1.schema.json"
        ))
        .unwrap();
        let run_schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/assurance-run-receipt-v0.1.schema.json"
        ))
        .unwrap();

        assert_eq!(
            cohort_schema["properties"]["schema_version"]["const"],
            COHORT_SCHEMA
        );
        assert_eq!(
            run_schema["properties"]["schema_version"]["const"],
            RUN_RECEIPT_SCHEMA
        );
        assert_eq!(
            cohort_schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
        assert_eq!(
            run_schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
        assert!(
            cohort_schema["required"]
                .as_array()
                .unwrap()
                .iter()
                .any(|field| field == "replicate_seeds")
        );
        assert!(
            run_schema["required"]
                .as_array()
                .unwrap()
                .iter()
                .any(|field| field == "seed")
        );
    }

    #[test]
    fn non_admissible_r3_cannot_receive_a_run_receipt() {
        let manifest = valid_manifest();
        let mut receipt = assurance_receipts(&manifest, "root-positive-001", &digest('f')).remove(0);
        receipt.axis = BenchmarkAxis::Recourse;
        receipt.arm_id = BenchmarkArmId::R3;
        let issues = validate_run_receipt(&manifest, &receipt).unwrap_err();
        assert!(issues.iter().any(|item| item.code == "recourse_arm_not_admissible"));
    }
}
