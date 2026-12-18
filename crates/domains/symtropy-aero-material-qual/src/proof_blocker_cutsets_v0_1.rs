// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Exact proof-completion and dual blocker-cutset enumeration for bounded,
//! monotone AND/OR proof DAGs. This module is a pure planning primitive: it
//! does not admit evidence, change assurance state, or authorize actions.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BlockerClass {
    Missing,
    Incomplete,
    Rejected,
    Unverified,
    OutOfScope,
    Contradictory,
    Stale,
    Unsupported,
    InvalidatedByChange,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum Proposition {
    Satisfied,
    Blocked { class: BlockerClass },
    Ineligible { reason: String },
    All { children: Vec<String> },
    Any { children: Vec<String> },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProofNode {
    pub node_id: String,
    pub proposition: Proposition,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProofGraph {
    pub root_id: String,
    pub nodes: Vec<ProofNode>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProofPlan {
    /// Minimal unresolved blocker bundles that satisfy one admissible proof path.
    pub proof_completion_sets: Vec<Vec<String>>,
    /// Minimal hitting sets intersecting every admissible proof path.
    pub blocker_cutsets: Vec<Vec<String>>,
}

/// A machine-checkable derivation of one admissible proof-completion path.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum ProofDerivationWitness {
    Satisfied {
        node_id: String,
    },
    Blocked {
        node_id: String,
        blocker_class: BlockerClass,
    },
    All {
        node_id: String,
        children: Vec<ProofDerivationWitness>,
    },
    Any {
        node_id: String,
        selected_child_id: String,
        child: Box<ProofDerivationWitness>,
    },
}

/// Proof object for one completion set. The digest binds the exact canonical graph.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompletionWitness {
    pub graph_sha256: String,
    pub completion_set: Vec<String>,
    pub derivation: ProofDerivationWitness,
    /// One private cutset per completion blocker, proving this completion
    /// family is itself inclusion-minimal as a transversal of the cutsets.
    pub private_cutsets: Vec<PrivateCutsetWitness>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivateCutsetWitness {
    pub blocker_id: String,
    pub cutset: Vec<String>,
    pub no_path: NoPathWitness,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum NoPathWitness {
    /// The blocker is explicitly removed by the proposed cutset.
    RemovedBlocker {
        node_id: String,
        blocker_class: BlockerClass,
    },
    /// An ineligible branch cannot discharge the proposition.
    Ineligible {
        node_id: String,
        reason: String,
    },
    /// An AND proposition is blocked if at least one child is blocked.
    All {
        node_id: String,
        blocked_child: Box<NoPathWitness>,
    },
    /// An OR proposition is blocked only when every child is blocked.
    Any {
        node_id: String,
        children: Vec<NoPathWitness>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivatePathWitness {
    pub blocker_id: String,
    pub completion: CompletionWitness,
}

/// A certificate that a cutset blocks every admissible path and is minimal.
/// Each blocker has a private path whose intersection with the cutset is that
/// blocker alone; removing it therefore opens that path.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutsetWitness {
    pub cutset: Vec<String>,
    pub no_path: NoPathWitness,
    pub private_paths: Vec<PrivatePathWitness>,
}

/// Proof-carrying output for the bounded reference enumerator.
/// Exact claim/configuration/temporal/policy context to which a proof graph applies.
/// The binding is content-integrity metadata; issuer authenticity and admission
/// remain upstream obligations.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProofGraphBindingV0_1 {
    pub claim_ref: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub claim_profile_sha256: String,
    pub operating_envelope_sha256: String,
    pub decision_context_sha256: String,
    pub obligation_universe_sha256: String,
    pub trust_policy_sha256: String,
    pub authority_state_sha256: String,
    pub source_state_sha256: String,
    pub as_known_at_unix_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertifiedProofPlan {
    pub schema: String,
    pub canonicalization_profile: String,
    pub binding: ProofGraphBindingV0_1,
    pub graph_sha256: String,
    pub plan: ProofPlan,
    pub completion_witnesses: Vec<CompletionWitness>,
    pub cutset_witnesses: Vec<CutsetWitness>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CutsetError {
    EmptyNodeId,
    DuplicateNodeId(String),
    MissingRoot(String),
    MissingChild { parent: String, child: String },
    EmptyOperator(String),
    EmptyIneligibilityReason(String),
    DuplicateChild { parent: String, child: String },
    Cycle(String),
    UnreachableNode(String),
    NoAdmissibleProofPath,
    InvalidEnumerationLimit,
    EnumerationLimitExceeded { limit: usize },
    CertificateSearchLimitExceeded { limit: usize },
    CertificateVerificationLimitExceeded { limit: usize },
    InvalidCertificateVerificationLimit,
    CertificateInvalid(String),
}

impl std::fmt::Display for CutsetError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyNodeId => write!(formatter, "proof graph contains an empty node ID"),
            Self::DuplicateNodeId(id) => write!(formatter, "duplicate proof node ID: {id}"),
            Self::MissingRoot(id) => write!(formatter, "proof root is missing: {id}"),
            Self::MissingChild { parent, child } => {
                write!(formatter, "node {parent} references missing child {child}")
            }
            Self::EmptyOperator(id) => write!(formatter, "AND/OR node has no children: {id}"),
            Self::EmptyIneligibilityReason(id) => {
                write!(formatter, "ineligible node has no reason: {id}")
            }
            Self::DuplicateChild { parent, child } => {
                write!(formatter, "node {parent} repeats child {child}")
            }
            Self::Cycle(id) => write!(formatter, "unsupported proof-graph cycle at {id}"),
            Self::UnreachableNode(id) => write!(
                formatter,
                "proof graph contains node outside the root closure: {id}"
            ),
            Self::NoAdmissibleProofPath => {
                write!(
                    formatter,
                    "proof graph contains no admissible completion path"
                )
            }
            Self::InvalidEnumerationLimit => {
                write!(formatter, "enumeration limit must be greater than zero")
            }
            Self::EnumerationLimitExceeded { limit } => {
                write!(
                    formatter,
                    "minimal-set enumeration exceeded limit {limit}; abstain"
                )
            }
            Self::CertificateSearchLimitExceeded { limit } => {
                write!(formatter, "certificate witness search exceeded limit {limit}; abstain")
            }
            Self::CertificateVerificationLimitExceeded { limit } => {
                write!(formatter, "certificate verification exceeded limit {limit}; abstain")
            }
            Self::InvalidCertificateVerificationLimit => {
                write!(formatter, "certificate verification limit must be greater than zero")
            }
            Self::CertificateInvalid(reason) => {
                write!(formatter, "proof certificate is invalid: {reason}")
            }
        }
    }
}

impl std::error::Error for CutsetError {}

type IdSet = BTreeSet<String>;
type SetFamily = Vec<IdSet>;

fn minimal_antichain(items: SetFamily) -> SetFamily {
    let unique: BTreeSet<IdSet> = items.into_iter().collect();
    let mut ordered: Vec<IdSet> = unique.into_iter().collect();
    ordered.sort_by(|left, right| left.len().cmp(&right.len()).then_with(|| left.cmp(right)));

    let mut minimal: SetFamily = Vec::new();
    'candidate: for candidate in ordered {
        for existing in &minimal {
            if existing.is_subset(&candidate) {
                continue 'candidate;
            }
        }
        minimal.push(candidate);
    }
    minimal.sort_by(|left, right| left.len().cmp(&right.len()).then_with(|| left.cmp(right)));
    minimal
}

fn check_limit(items: &SetFamily, limit: usize) -> Result<(), CutsetError> {
    if items.len() > limit {
        return Err(CutsetError::EnumerationLimitExceeded { limit });
    }
    Ok(())
}

const MAX_PROOF_NODE_ID_BYTES_V0_1: usize = 256;
const MAX_INELIGIBILITY_REASON_BYTES_V0_1: usize = 4096;

fn valid_node_id(value: &str) -> bool {
    !value.trim().is_empty()
        && value.len() <= MAX_PROOF_NODE_ID_BYTES_V0_1
        && value == value.trim()
        && value.bytes().all(|byte| byte.is_ascii_graphic())
}

fn index_graph(graph: &ProofGraph) -> Result<BTreeMap<String, Proposition>, CutsetError> {
    if !valid_node_id(&graph.root_id) {
        return Err(CutsetError::EmptyNodeId);
    }
    let mut indexed = BTreeMap::new();
    for node in &graph.nodes {
        if !valid_node_id(&node.node_id) {
            return Err(CutsetError::EmptyNodeId);
        }
        if indexed
            .insert(node.node_id.clone(), node.proposition.clone())
            .is_some()
        {
            return Err(CutsetError::DuplicateNodeId(node.node_id.clone()));
        }
    }
    if !indexed.contains_key(&graph.root_id) {
        return Err(CutsetError::MissingRoot(graph.root_id.clone()));
    }

    for (parent, proposition) in &indexed {
        let children = match proposition {
            Proposition::All { children } | Proposition::Any { children } => children,
            Proposition::Satisfied | Proposition::Blocked { .. } => continue,
            Proposition::Ineligible { reason } => {
                if reason.trim().is_empty()
                    || reason.len() > MAX_INELIGIBILITY_REASON_BYTES_V0_1
                {
                    return Err(CutsetError::EmptyIneligibilityReason(parent.clone()));
                }
                continue;
            }
        };
        if children.is_empty() {
            return Err(CutsetError::EmptyOperator(parent.clone()));
        }
        let mut seen = BTreeSet::new();
        for child in children {
            if !valid_node_id(child) {
                return Err(CutsetError::EmptyNodeId);
            }
            if !seen.insert(child) {
                return Err(CutsetError::DuplicateChild {
                    parent: parent.clone(),
                    child: child.clone(),
                });
            }
            if !indexed.contains_key(child) {
                return Err(CutsetError::MissingChild {
                    parent: parent.clone(),
                    child: child.clone(),
                });
            }
        }
    }
    Ok(indexed)
}

fn validate_reachable_dag(
    node_id: &str,
    nodes: &BTreeMap<String, Proposition>,
    visiting: &mut BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) -> Result<(), CutsetError> {
    if visited.contains(node_id) {
        return Ok(());
    }
    if !visiting.insert(node_id.to_owned()) {
        return Err(CutsetError::Cycle(node_id.to_owned()));
    }
    match nodes
        .get(node_id)
        .expect("all graph references are indexed before reachability traversal")
    {
        Proposition::All { children } | Proposition::Any { children } => {
            for child in children {
                validate_reachable_dag(child, nodes, visiting, visited)?;
            }
        }
        Proposition::Satisfied | Proposition::Blocked { .. } | Proposition::Ineligible { .. } => {}
    }
    visiting.remove(node_id);
    visited.insert(node_id.to_owned());
    Ok(())
}

fn completion_sets(
    node_id: &str,
    nodes: &BTreeMap<String, Proposition>,
    visiting: &mut BTreeSet<String>,
    cache: &mut BTreeMap<String, SetFamily>,
    limit: usize,
) -> Result<SetFamily, CutsetError> {
    if let Some(cached) = cache.get(node_id) {
        return Ok(cached.clone());
    }
    if !visiting.insert(node_id.to_owned()) {
        return Err(CutsetError::Cycle(node_id.to_owned()));
    }

    let proposition = nodes
        .get(node_id)
        .expect("graph references validated before traversal");
    let result = match proposition {
        Proposition::Satisfied => vec![IdSet::new()],
        Proposition::Blocked { .. } => {
            let mut set = IdSet::new();
            set.insert(node_id.to_owned());
            vec![set]
        }
        Proposition::Ineligible { .. } => Vec::new(),
        Proposition::Any { children } => {
            let mut alternatives = Vec::new();
            for child in children {
                alternatives.extend(completion_sets(child, nodes, visiting, cache, limit)?);
                alternatives = minimal_antichain(alternatives);
                check_limit(&alternatives, limit)?;
            }
            alternatives
        }
        Proposition::All { children } => {
            let mut combinations = vec![IdSet::new()];
            for child in children {
                let child_sets = completion_sets(child, nodes, visiting, cache, limit)?;
                if child_sets.is_empty() {
                    combinations.clear();
                    break;
                }
                if combinations.len().saturating_mul(child_sets.len()) > limit.saturating_mul(4) {
                    return Err(CutsetError::EnumerationLimitExceeded { limit });
                }
                let mut next = Vec::new();
                for current in &combinations {
                    for alternative in &child_sets {
                        let mut combined = current.clone();
                        combined.extend(alternative.iter().cloned());
                        next.push(combined);
                    }
                }
                combinations = minimal_antichain(next);
                check_limit(&combinations, limit)?;
            }
            combinations
        }
    };

    visiting.remove(node_id);
    check_limit(&result, limit)?;
    cache.insert(node_id.to_owned(), result.clone());
    Ok(result)
}

fn minimal_hitting_sets(paths: &[IdSet], limit: usize) -> Result<SetFamily, CutsetError> {
    if paths.is_empty() {
        return Err(CutsetError::NoAdmissibleProofPath);
    }
    if paths.iter().any(IdSet::is_empty) {
        // An already-satisfied proof path cannot be intersected by a blocker.
        return Ok(Vec::new());
    }

    let mut candidates = vec![IdSet::new()];
    for path in paths {
        if candidates.len().saturating_mul(path.len()) > limit.saturating_mul(4) {
            return Err(CutsetError::EnumerationLimitExceeded { limit });
        }
        let mut next = Vec::new();
        for candidate in &candidates {
            if !candidate.is_disjoint(path) {
                next.push(candidate.clone());
            } else {
                for blocker in path {
                    let mut extended = candidate.clone();
                    extended.insert(blocker.clone());
                    next.push(extended);
                }
            }
        }
        candidates = minimal_antichain(next);
        check_limit(&candidates, limit)?;
    }
    Ok(candidates)
}

/// Derive minimal proof-completion sets and their dual minimal blocker cutsets.
///
/// A completion set is the minimal set of unresolved blocker IDs that must all
/// be resolved to satisfy one admissible proof path. A blocker cutset is a
/// minimal hitting set intersecting every admissible proof path. The two
/// families are dual; a cutset is not an action bundle.
///
/// The graph must be a well-formed monotone AND/OR DAG. Unsupported cycles,
/// malformed references, impossible roots and enumeration-bound exhaustion
/// return an error so callers can abstain. This function is state-pure.

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn canonical_graph(graph: &ProofGraph) -> ProofGraph {
    let mut canonical = graph.clone();
    canonical.nodes.sort_by(|left, right| left.node_id.cmp(&right.node_id));
    for node in &mut canonical.nodes {
        match &mut node.proposition {
            Proposition::All { children } | Proposition::Any { children } => {
                children.sort();
            }
            Proposition::Satisfied
            | Proposition::Blocked { .. }
            | Proposition::Ineligible { .. } => {}
        }
    }
    canonical
}

const CERTIFIED_PLAN_SCHEMA_V0_1: &str = "AeroCertifiedProofPlanV0_1";
const CANONICALIZATION_PROFILE_V0_1: &str = "rust-serde-json-struct-order-v1";

#[derive(Serialize)]
struct ProofGraphCommitmentEnvelopeV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    binding: &'a ProofGraphBindingV0_1,
    graph: &'a ProofGraph,
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn validate_graph_binding(binding: &ProofGraphBindingV0_1) -> Result<(), CutsetError> {
    for value in [
        &binding.claim_ref,
        &binding.subject_ref,
        &binding.configuration_ref,
    ] {
        if !valid_node_id(value) {
            return Err(CutsetError::CertificateInvalid(
                "claim/subject/configuration binding identity is invalid".to_owned(),
            ));
        }
    }
    for digest in [
        &binding.claim_profile_sha256,
        &binding.operating_envelope_sha256,
        &binding.decision_context_sha256,
        &binding.obligation_universe_sha256,
        &binding.trust_policy_sha256,
        &binding.authority_state_sha256,
        &binding.source_state_sha256,
    ] {
        if !valid_sha256(digest) {
            return Err(CutsetError::CertificateInvalid(
                "proof graph binding contains a malformed SHA-256 commitment".to_owned(),
            ));
        }
    }
    Ok(())
}

fn graph_commitment(
    graph: &ProofGraph,
    binding: &ProofGraphBindingV0_1,
) -> Result<String, CutsetError> {
    validate_graph_binding(binding)?;
    let canonical = canonical_graph(graph);
    let envelope = ProofGraphCommitmentEnvelopeV0_1 {
        schema: "AeroProofGraphV0_1",
        canonicalization_profile: CANONICALIZATION_PROFILE_V0_1,
        binding,
        graph: &canonical,
    };
    let bytes = serde_json::to_vec(&envelope)
        .map_err(|error| CutsetError::CertificateInvalid(format!("graph serialization: {error}")))?;
    Ok(sha256_hex(&bytes))
}

fn derivation_node_id(witness: &ProofDerivationWitness) -> &str {
    match witness {
        ProofDerivationWitness::Satisfied { node_id }
        | ProofDerivationWitness::Blocked { node_id, .. }
        | ProofDerivationWitness::All { node_id, .. }
        | ProofDerivationWitness::Any { node_id, .. } => node_id,
    }
}

fn no_path_node_id(witness: &NoPathWitness) -> &str {
    match witness {
        NoPathWitness::RemovedBlocker { node_id, .. }
        | NoPathWitness::Ineligible { node_id, .. }
        | NoPathWitness::All { node_id, .. }
        | NoPathWitness::Any { node_id, .. } => node_id,
    }
}

fn certificate_tick(steps: &mut usize, limit: usize) -> Result<(), CutsetError> {
    *steps = (*steps).saturating_add(1);
    if *steps > limit {
        return Err(CutsetError::CertificateSearchLimitExceeded { limit });
    }
    Ok(())
}

struct CompletionWitnessSearch<'a> {
    children: &'a [String],
    target: &'a IdSet,
    nodes: &'a BTreeMap<String, Proposition>,
    cache: &'a BTreeMap<String, SetFamily>,
    steps: &'a mut usize,
    limit: usize,
}

impl CompletionWitnessSearch<'_> {
    fn choose(
        &mut self,
        index: usize,
        current: &IdSet,
        selected: &mut Vec<ProofDerivationWitness>,
    ) -> Result<Option<Vec<ProofDerivationWitness>>, CutsetError> {
        certificate_tick(&mut *self.steps, self.limit)?;
        if index == self.children.len() {
            return Ok((current == self.target).then(|| selected.clone()));
        }
        let child_id = &self.children[index];
        let Some(family) = self.cache.get(child_id) else {
            return Ok(None);
        };
        for candidate in family {
            certificate_tick(&mut *self.steps, self.limit)?;
            if !candidate.is_subset(self.target) {
                continue;
            }
            let mut merged = current.clone();
            merged.extend(candidate.iter().cloned());
            if !merged.is_subset(self.target) {
                continue;
            }
            let Some(child_witness) = build_completion_derivation(
                child_id,
                candidate,
                self.nodes,
                self.cache,
                &mut *self.steps,
                self.limit,
            )? else {
                continue;
            };
            selected.push(child_witness);
            if let Some(result) = self.choose(index + 1, &merged, selected)? {
                return Ok(Some(result));
            }
            selected.pop();
        }
        Ok(None)
    }
}

fn build_completion_derivation(
    node_id: &str,
    target: &IdSet,
    nodes: &BTreeMap<String, Proposition>,
    cache: &BTreeMap<String, SetFamily>,
    steps: &mut usize,
    limit: usize,
) -> Result<Option<ProofDerivationWitness>, CutsetError> {
    certificate_tick(steps, limit)?;
    let proposition = nodes
        .get(node_id)
        .expect("graph references are validated before certificate generation");
    match proposition {
        Proposition::Satisfied => {
            if target.is_empty() {
                Ok(Some(ProofDerivationWitness::Satisfied {
                    node_id: node_id.to_owned(),
                }))
            } else {
                Ok(None)
            }
        }
        Proposition::Blocked { class } => {
            let singleton = BTreeSet::from([node_id.to_owned()]);
            if &singleton == target {
                Ok(Some(ProofDerivationWitness::Blocked {
                    node_id: node_id.to_owned(),
                    blocker_class: class.clone(),
                }))
            } else {
                Ok(None)
            }
        }
        Proposition::Ineligible { .. } => Ok(None),
        Proposition::Any { children } => {
            for child_id in children {
                let child_has_target = cache
                    .get(child_id)
                    .is_some_and(|family| family.iter().any(|candidate| candidate == target));
                if child_has_target {
                    if let Some(child) = build_completion_derivation(
                        child_id, target, nodes, cache, steps, limit,
                    )? {
                        return Ok(Some(ProofDerivationWitness::Any {
                            node_id: node_id.to_owned(),
                            selected_child_id: child_id.clone(),
                            child: Box::new(child),
                        }));
                    }
                }
            }
            Ok(None)
        }
        Proposition::All { children } => {
            let mut search = CompletionWitnessSearch {
                children,
                target,
                nodes,
                cache,
                steps,
                limit,
            };
            let mut selected = Vec::new();
            let children_witnesses = search.choose(0, &IdSet::new(), &mut selected)?;
            Ok(children_witnesses.map(|children| ProofDerivationWitness::All {
                node_id: node_id.to_owned(),
                children,
            }))
        }
    }
}

fn build_no_path_witness(
    node_id: &str,
    nodes: &BTreeMap<String, Proposition>,
    cutset: &IdSet,
    steps: &mut usize,
    limit: usize,
) -> Result<Option<NoPathWitness>, CutsetError> {
    certificate_tick(steps, limit)?;
    let proposition = nodes
        .get(node_id)
        .expect("graph references are validated before certificate generation");
    match proposition {
        Proposition::Satisfied => Ok(None),
        Proposition::Blocked { class } => {
            if cutset.contains(node_id) {
                Ok(Some(NoPathWitness::RemovedBlocker {
                    node_id: node_id.to_owned(),
                    blocker_class: class.clone(),
                }))
            } else {
                Ok(None)
            }
        }
        Proposition::Ineligible { reason } => Ok(Some(NoPathWitness::Ineligible {
            node_id: node_id.to_owned(),
            reason: reason.clone(),
        })),
        Proposition::All { children } => {
            for child in children {
                if let Some(blocked_child) =
                    build_no_path_witness(child, nodes, cutset, steps, limit)?
                {
                    return Ok(Some(NoPathWitness::All {
                        node_id: node_id.to_owned(),
                        blocked_child: Box::new(blocked_child),
                    }));
                }
            }
            Ok(None)
        }
        Proposition::Any { children } => {
            let mut witnesses = Vec::with_capacity(children.len());
            for child in children {
                let Some(witness) =
                    build_no_path_witness(child, nodes, cutset, steps, limit)?
                else {
                    return Ok(None);
                };
                witnesses.push(witness);
            }
            Ok(Some(NoPathWitness::Any {
                node_id: node_id.to_owned(),
                children: witnesses,
            }))
        }
    }
}

const DEFAULT_CERTIFICATE_VERIFICATION_STEPS_V0_1: usize = 5_000_000;

struct CertificateVerificationBudget {
    steps: usize,
    limit: usize,
}

impl CertificateVerificationBudget {
    fn consume(&mut self, amount: usize) -> Result<(), CutsetError> {
        self.steps = self.steps.saturating_add(amount);
        if self.steps > self.limit {
            return Err(CutsetError::CertificateVerificationLimitExceeded {
                limit: self.limit,
            });
        }
        Ok(())
    }

    fn tick(&mut self) -> Result<(), CutsetError> {
        self.consume(1)
    }
}

fn verify_completion_derivation(
    expected_node_id: &str,
    witness: &ProofDerivationWitness,
    nodes: &BTreeMap<String, Proposition>,
    budget: &mut CertificateVerificationBudget,
) -> Result<IdSet, CutsetError> {
    budget.tick()?;
    if derivation_node_id(witness) != expected_node_id {
        return Err(CutsetError::CertificateInvalid(
            "completion witness node identity mismatch".to_owned(),
        ));
    }
    let proposition = nodes
        .get(expected_node_id)
        .ok_or_else(|| CutsetError::CertificateInvalid("unknown completion node".to_owned()))?;
    match (proposition, witness) {
        (Proposition::Satisfied, ProofDerivationWitness::Satisfied { .. }) => Ok(IdSet::new()),
        (
            Proposition::Blocked { class },
            ProofDerivationWitness::Blocked {
                blocker_class, ..
            },
        ) if class == blocker_class => Ok(BTreeSet::from([expected_node_id.to_owned()])),
        (
            Proposition::All { children },
            ProofDerivationWitness::All {
                children: child_witnesses,
                ..
            },
        ) => {
            let mut expected_children = children.clone();
            expected_children.sort();
            let actual_children = child_witnesses
                .iter()
                .map(|child| derivation_node_id(child).to_owned())
                .collect::<Vec<_>>();
            if actual_children != expected_children {
                return Err(CutsetError::CertificateInvalid(
                    "AND completion witness does not cover each child exactly once".to_owned(),
                ));
            }
            let mut leaves = IdSet::new();
            for child in child_witnesses {
                leaves.extend(verify_completion_derivation(
                    derivation_node_id(child),
                    child,
                    nodes,
                    budget,
                )?);
            }
            Ok(leaves)
        }
        (
            Proposition::Any { children },
            ProofDerivationWitness::Any {
                selected_child_id,
                child,
                ..
            },
        ) if children.contains(selected_child_id)
            && derivation_node_id(child) == selected_child_id =>
        {
            verify_completion_derivation(selected_child_id, child, nodes, budget)
        }
        _ => Err(CutsetError::CertificateInvalid(
            "completion witness does not match graph proposition".to_owned(),
        )),
    }
}

fn verify_no_path_witness(
    expected_node_id: &str,
    witness: &NoPathWitness,
    nodes: &BTreeMap<String, Proposition>,
    cutset: &IdSet,
    budget: &mut CertificateVerificationBudget,
) -> Result<(), CutsetError> {
    budget.tick()?;
    if no_path_node_id(witness) != expected_node_id {
        return Err(CutsetError::CertificateInvalid(
            "no-path witness node identity mismatch".to_owned(),
        ));
    }
    let proposition = nodes
        .get(expected_node_id)
        .ok_or_else(|| CutsetError::CertificateInvalid("unknown no-path node".to_owned()))?;
    match (proposition, witness) {
        (
            Proposition::Blocked { class },
            NoPathWitness::RemovedBlocker {
                blocker_class, ..
            },
        ) if class == blocker_class && cutset.contains(expected_node_id) => Ok(()),
        (
            Proposition::Ineligible { reason },
            NoPathWitness::Ineligible {
                reason: witness_reason,
                ..
            },
        ) if reason == witness_reason => Ok(()),
        (
            Proposition::All { children },
            NoPathWitness::All { blocked_child, .. },
        ) if children.iter().any(|child| child == no_path_node_id(blocked_child)) => {
            verify_no_path_witness(no_path_node_id(blocked_child), blocked_child, nodes, cutset, budget)
        }
        (
            Proposition::Any { children },
            NoPathWitness::Any {
                children: child_witnesses,
                ..
            },
        ) => {
            let mut expected_children = children.clone();
            expected_children.sort();
            let actual_children = child_witnesses
                .iter()
                .map(|child| no_path_node_id(child).to_owned())
                .collect::<Vec<_>>();
            if actual_children != expected_children {
                return Err(CutsetError::CertificateInvalid(
                    "OR no-path witness does not cover each child exactly once".to_owned(),
                ));
            }
            for child in child_witnesses {
                verify_no_path_witness(no_path_node_id(child), child, nodes, cutset, budget)?;
            }
            Ok(())
        }
        _ => Err(CutsetError::CertificateInvalid(
            "no-path witness does not match graph proposition".to_owned(),
        )),
    }
}

/// Derive minimal completion and blocker families together with proof objects.
///
/// Every completion carries a recursive AND/OR derivation. Every cutset carries
/// a structural proof that it blocks every branch and a private completion path
/// for each blocker. Conversely every completion carries a private cutset per
/// member. The two mutual private-witness families certify the finite
/// transversal duality, not merely the correctness of the enumerator output.
pub fn derive_certified_proof_plan(
    graph: &ProofGraph,
    binding: &ProofGraphBindingV0_1,
    max_sets: usize,
) -> Result<CertifiedProofPlan, CutsetError> {
    let plan = derive_proof_plan(graph, max_sets)?;
    let canonical = canonical_graph(graph);
    let graph_sha256 = graph_commitment(graph, binding)?;
    let nodes = index_graph(&canonical)?;
    let mut reachability_stack = BTreeSet::new();
    let mut reachable = BTreeSet::new();
    validate_reachable_dag(
        &canonical.root_id,
        &nodes,
        &mut reachability_stack,
        &mut reachable,
    )?;
    let mut visiting = BTreeSet::new();
    let mut cache = BTreeMap::new();
    let _ = completion_sets(
        &canonical.root_id,
        &nodes,
        &mut visiting,
        &mut cache,
        max_sets,
    )?;

    let completion_sets = plan
        .proof_completion_sets
        .iter()
        .map(|items| items.iter().cloned().collect::<IdSet>())
        .collect::<Vec<_>>();
    let cutset_sets = plan
        .blocker_cutsets
        .iter()
        .map(|items| items.iter().cloned().collect::<IdSet>())
        .collect::<Vec<_>>();
    let search_limit = max_sets.saturating_mul(256).max(256);
    let mut search_steps = 0usize;

    let mut completion_witnesses = Vec::with_capacity(completion_sets.len());
    for completion_set in &completion_sets {
        let derivation = build_completion_derivation(
            &canonical.root_id,
            completion_set,
            &nodes,
            &cache,
            &mut search_steps,
            search_limit,
        )?
        .ok_or_else(|| {
            CutsetError::CertificateInvalid(
                "enumerated completion set has no derivation witness".to_owned(),
            )
        })?;
        let mut private_cutsets = Vec::with_capacity(completion_set.len());
        for blocker_id in completion_set {
            let private = cutset_sets.iter().find(|cutset| {
                let intersection = completion_set.intersection(cutset).cloned().collect::<IdSet>();
                intersection == BTreeSet::from([blocker_id.clone()])
            });
            let Some(cutset) = private else {
                return Err(CutsetError::CertificateInvalid(
                    "completion blocker has no private dual cutset".to_owned(),
                ));
            };
            let no_path = build_no_path_witness(
                &canonical.root_id,
                &nodes,
                cutset,
                &mut search_steps,
                search_limit,
            )?
            .ok_or_else(|| {
                CutsetError::CertificateInvalid(
                    "private cutset does not block every graph path".to_owned(),
                )
            })?;
            private_cutsets.push(PrivateCutsetWitness {
                blocker_id: blocker_id.clone(),
                cutset: cutset.iter().cloned().collect(),
                no_path,
            });
        }
        completion_witnesses.push(CompletionWitness {
            graph_sha256: graph_sha256.clone(),
            completion_set: completion_set.iter().cloned().collect(),
            derivation,
            private_cutsets,
        });
    }

    let mut cutset_witnesses = Vec::with_capacity(cutset_sets.len());
    for cutset in &cutset_sets {
        let no_path = build_no_path_witness(
            &canonical.root_id,
            &nodes,
            cutset,
            &mut search_steps,
            search_limit,
        )?
        .ok_or_else(|| {
            CutsetError::CertificateInvalid(
                "enumerated cutset does not block every graph path".to_owned(),
            )
        })?;
        let mut private_paths = Vec::with_capacity(cutset.len());
        for blocker_id in cutset {
            let private = completion_sets.iter().find(|completion| {
                let intersection = cutset.intersection(completion).cloned().collect::<IdSet>();
                intersection == BTreeSet::from([blocker_id.clone()])
            });
            let Some(completion) = private else {
                return Err(CutsetError::CertificateInvalid(
                    "cutset blocker has no private completion path".to_owned(),
                ));
            };
            let derivation = build_completion_derivation(
                &canonical.root_id,
                completion,
                &nodes,
                &cache,
                &mut search_steps,
                search_limit,
            )?
            .ok_or_else(|| {
                CutsetError::CertificateInvalid(
                    "private completion path has no derivation witness".to_owned(),
                )
            })?;
            private_paths.push(PrivatePathWitness {
                blocker_id: blocker_id.clone(),
                completion_set: completion.iter().cloned().collect(),
                derivation,
            });
        }
        cutset_witnesses.push(CutsetWitness {
            graph_sha256: graph_sha256.clone(),
            cutset: cutset.iter().cloned().collect(),
            no_path,
            private_paths,
        });
    }

    Ok(CertifiedProofPlan {
        schema: CERTIFIED_PLAN_SCHEMA_V0_1.to_owned(),
        canonicalization_profile: CANONICALIZATION_PROFILE_V0_1.to_owned(),
        binding: binding.clone(),
        graph_sha256,
        plan,
        completion_witnesses,
        cutset_witnesses,
    })
}


fn root_provable_after_resolution(
    node_id: &str,
    nodes: &BTreeMap<String, Proposition>,
    resolved_blockers: &IdSet,
    budget: &mut CertificateVerificationBudget,
) -> Result<bool, CutsetError> {
    budget.tick()?;
    let proposition = nodes
        .get(node_id)
        .expect("graph validated before exhaustive certificate completeness check");
    match proposition {
        Proposition::Satisfied => Ok(true),
        Proposition::Blocked { .. } => Ok(resolved_blockers.contains(node_id)),
        Proposition::Ineligible { .. } => Ok(false),
        Proposition::All { children } => {
            for child in children {
                if !root_provable_after_resolution(child, nodes, resolved_blockers, budget)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Proposition::Any { children } => {
            for child in children {
                if root_provable_after_resolution(child, nodes, resolved_blockers, budget)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}

fn exact_minimal_completions_by_bounded_powerset(
    root_id: &str,
    nodes: &BTreeMap<String, Proposition>,
    blocker_ids: &[String],
    budget: &mut CertificateVerificationBudget,
) -> Result<SetFamily, CutsetError> {
    let shift = u32::try_from(blocker_ids.len())
        .map_err(|_| CutsetError::CertificateVerificationLimitExceeded { limit: budget.limit })?;
    let count = 1usize
        .checked_shl(shift)
        .ok_or(CutsetError::CertificateVerificationLimitExceeded { limit: budget.limit })?;
    // Charge candidate enumeration up front. This is a deliberately simple,
    // independent completeness oracle; larger universes abstain.
    budget.consume(count)?;
    let mut minimal = Vec::new();
    for mask in 0..count {
        let candidate = blocker_ids
            .iter()
            .enumerate()
            .filter_map(|(index, blocker)| {
                (mask & (1usize << index) != 0).then(|| blocker.clone())
            })
            .collect::<IdSet>();
        if !root_provable_after_resolution(root_id, nodes, &candidate, budget)? {
            continue;
        }
        if minimal.iter().any(|existing: &IdSet| existing.is_subset(&candidate)) {
            continue;
        }
        minimal.push(candidate);
    }
    minimal.sort_by(|left, right| left.len().cmp(&right.len()).then_with(|| left.cmp(right)));
    Ok(minimal)
}

fn exact_minimal_cutsets_by_bounded_powerset(
    completions: &[IdSet],
    blocker_ids: &[String],
    budget: &mut CertificateVerificationBudget,
) -> Result<SetFamily, CutsetError> {
    let shift = u32::try_from(blocker_ids.len())
        .map_err(|_| CutsetError::CertificateVerificationLimitExceeded { limit: budget.limit })?;
    let count = 1usize
        .checked_shl(shift)
        .ok_or(CutsetError::CertificateVerificationLimitExceeded { limit: budget.limit })?;
    budget.consume(count)?;
    let mut minimal = Vec::new();
    for mask in 0..count {
        let candidate = blocker_ids
            .iter()
            .enumerate()
            .filter_map(|(index, blocker)| {
                (mask & (1usize << index) != 0).then(|| blocker.clone())
            })
            .collect::<IdSet>();
        if !completions
            .iter()
            .all(|completion| !completion.is_disjoint(&candidate))
        {
            continue;
        }
        if minimal.iter().any(|existing: &IdSet| existing.is_subset(&candidate)) {
            continue;
        }
        minimal.push(candidate);
    }
    minimal.sort_by(|left, right| left.len().cmp(&right.len()).then_with(|| left.cmp(right)));
    Ok(minimal)
}

/// Verify proof-carrying output without invoking the reference generator/minimizer.
/// a larger blocker universe returns an explicit verification-budget abstention.
pub fn verify_certified_proof_plan(
    graph: &ProofGraph,
    binding: &ProofGraphBindingV0_1,
    certified: &CertifiedProofPlan,
) -> Result<(), CutsetError> {
    verify_certified_proof_plan_with_limit(
        graph,
        binding,
        certified,
        DEFAULT_CERTIFICATE_VERIFICATION_STEPS_V0_1,
    )
}

/// Verify proof-carrying output with an explicit work bound. Exhaustion abstains.
pub fn verify_certified_proof_plan_with_limit(
    graph: &ProofGraph,
    binding: &ProofGraphBindingV0_1,
    certified: &CertifiedProofPlan,
    max_steps: usize,
) -> Result<(), CutsetError> {
    if max_steps == 0 {
        return Err(CutsetError::InvalidCertificateVerificationLimit);
    }
    let mut budget = CertificateVerificationBudget {
        steps: 0,
        limit: max_steps,
    };

    // Bound the input graph before sorting, hashing, indexing or traversing it.
    // One unit is charged per declared node and per child edge.
    for node in &graph.nodes {
        budget.tick()?;
        budget.consume(node.node_id.len())?;
        match &node.proposition {
            Proposition::All { children } | Proposition::Any { children } => {
                budget.consume(children.len())?;
                for child in children {
                    budget.consume(child.len())?;
                }
            }
            Proposition::Ineligible { reason } => {
                budget.consume(reason.len())?;
            }
            Proposition::Satisfied | Proposition::Blocked { .. } => {}
        }
    }
    validate_graph_binding(binding)?;
    let canonical = canonical_graph(graph);
    let graph_sha256 = graph_commitment(graph, binding)?;
    if certified.binding != *binding {
        return Err(CutsetError::CertificateInvalid(
            "claim/configuration/decision context binding mismatch".to_owned(),
        ));
    }
    if certified.schema != CERTIFIED_PLAN_SCHEMA_V0_1
        || certified.canonicalization_profile != CANONICALIZATION_PROFILE_V0_1
    {
        return Err(CutsetError::CertificateInvalid(
            "certificate schema or canonicalization profile mismatch".to_owned(),
        ));
    }
    if certified.graph_sha256 != graph_sha256 {
        return Err(CutsetError::CertificateInvalid(
            "graph digest mismatch".to_owned(),
        ));
    }
    let nodes = index_graph(&canonical)?;
    let mut stack = BTreeSet::new();
    let mut reachable = BTreeSet::new();
    validate_reachable_dag(&canonical.root_id, &nodes, &mut stack, &mut reachable)?;
    if reachable.len() != nodes.len() {
        return Err(CutsetError::CertificateInvalid(
            "graph contains an unreachable node".to_owned(),
        ));
    }

    let completion_sets = &certified.plan.proof_completion_sets;
    let cutset_sets = &certified.plan.blocker_cutsets;
    if completion_sets.is_empty() {
        return Err(CutsetError::CertificateInvalid(
            "certificate contains no admissible completion set".to_owned(),
        ));
    }
    if completion_sets.iter().any(Vec::is_empty)
        && (completion_sets.len() != 1 || !cutset_sets.is_empty())
    {
        return Err(CutsetError::CertificateInvalid(
            "already-satisfied proof path must be the sole completion and have no cutsets".to_owned(),
        ));
    }
    if !completion_sets.iter().any(|items| items.is_empty())
        && cutset_sets.iter().any(|items| items.is_empty())
    {
        return Err(CutsetError::CertificateInvalid(
            "empty blocker cutset cannot hit a non-empty completion family".to_owned(),
        ));
    }
    if certified.completion_witnesses.len() != completion_sets.len()
        || certified.cutset_witnesses.len() != cutset_sets.len()
    {
        return Err(CutsetError::CertificateInvalid(
            "certificate family cardinality mismatch".to_owned(),
        ));
    }
    let mut completion_ids = BTreeSet::new();
    let mut cutset_ids = BTreeSet::new();
    let blocker_ids = nodes
        .iter()
        .filter_map(|(node_id, proposition)| {
            matches!(proposition, Proposition::Blocked { .. }).then(|| node_id.clone())
        })
        .collect::<Vec<_>>();
    let expected_completions = exact_minimal_completions_by_bounded_powerset(
        &canonical.root_id,
        &nodes,
        &blocker_ids,
        &mut budget,
    )?;
    if expected_completions != certified.plan.proof_completion_sets
        .iter()
        .map(|items| items.iter().cloned().collect::<IdSet>())
        .collect::<Vec<_>>()
    {
        return Err(CutsetError::CertificateInvalid(
            "completion family is incomplete or contains a non-minimal/invalid set".to_owned(),
        ));
    }
    let expected_cutsets = exact_minimal_cutsets_by_bounded_powerset(
        &expected_completions,
        &blocker_ids,
        &mut budget,
    )?;
    if expected_cutsets != certified.plan.blocker_cutsets
        .iter()
        .map(|items| items.iter().cloned().collect::<IdSet>())
        .collect::<Vec<_>>()
    {
        return Err(CutsetError::CertificateInvalid(
            "blocker cutset family is incomplete or contains a non-minimal/invalid set".to_owned(),
        ));
    }
    let mut parsed_completions = Vec::new();
    let mut parsed_cutsets = Vec::new();
    for pair in completion_sets.windows(2) {
        budget.tick()?;
        if pair[0].len() > pair[1].len()
            || (pair[0].len() == pair[1].len() && pair[0] >= pair[1])
        {
            return Err(CutsetError::CertificateInvalid(
                "completion family ordering is not canonical".to_owned(),
            ));
        }
    }
    for pair in cutset_sets.windows(2) {
        budget.tick()?;
        if pair[0].len() > pair[1].len()
            || (pair[0].len() == pair[1].len() && pair[0] >= pair[1])
        {
            return Err(CutsetError::CertificateInvalid(
                "cutset family ordering is not canonical".to_owned(),
            ));
        }
    }
    for set in completion_sets {
        budget.tick()?;
        budget.consume(set.len())?;
        budget.consume(set.iter().map(String::len).sum())?;
        if set.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(CutsetError::CertificateInvalid(
                "completion set is not canonical".to_owned(),
            ));
        }
        if !completion_ids.insert(set.clone()) {
            return Err(CutsetError::CertificateInvalid(
                "duplicate completion set".to_owned(),
            ));
        }
        parsed_completions.push(set.iter().cloned().collect::<IdSet>());
    }
    for set in cutset_sets {
        budget.tick()?;
        budget.consume(set.len())?;
        if set.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(CutsetError::CertificateInvalid(
                "cutset is not canonical".to_owned(),
            ));
        }
        if !cutset_ids.insert(set.clone()) {
            return Err(CutsetError::CertificateInvalid(
                "duplicate cutset".to_owned(),
            ));
        }
        parsed_cutsets.push(set.iter().cloned().collect::<IdSet>());
    }

    for (set, witness) in completion_sets.iter().zip(&certified.completion_witnesses) {
        budget.tick()?;
        if witness.graph_sha256 != graph_sha256 || &witness.completion_set != set {
            return Err(CutsetError::CertificateInvalid(
                "completion witness digest or set mismatch".to_owned(),
            ));
        }
        let leaves = verify_completion_derivation(
            &canonical.root_id,
            &witness.derivation,
            &nodes,
            &mut budget,
        )?;
        if leaves.iter().cloned().collect::<Vec<_>>().as_slice() != set.as_slice() {
            return Err(CutsetError::CertificateInvalid(
                "completion derivation leaves differ from completion set".to_owned(),
            ));
        }
        if witness.private_cutsets.len() != set.len() {
            return Err(CutsetError::CertificateInvalid(
                "completion private-cutset witness count mismatch".to_owned(),
            ));
        }
        for (blocker_id, private) in set.iter().zip(&witness.private_cutsets) {
            budget.tick()?;
            budget.consume(private.cutset.len())?;
            if &private.blocker_id != blocker_id
                || !cutset_sets.contains(&private.cutset)
                || private.cutset.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(CutsetError::CertificateInvalid(
                    "completion private-cutset identity mismatch".to_owned(),
                ));
            }
            let private_set = private.cutset.iter().cloned().collect::<IdSet>();
            let intersection = leaves.intersection(&private_set).cloned().collect::<IdSet>();
            if intersection != BTreeSet::from([blocker_id.clone()]) {
                return Err(CutsetError::CertificateInvalid(
                    "completion private cutset does not isolate its blocker".to_owned(),
                ));
            }
            verify_no_path_witness(
                &canonical.root_id,
                &private.no_path,
                &nodes,
                &private_set,
                &mut budget,
            )?;
        }
    }

    for (set, witness) in cutset_sets.iter().zip(&certified.cutset_witnesses) {
        budget.tick()?;
        if witness.graph_sha256 != graph_sha256 || &witness.cutset != set {
            return Err(CutsetError::CertificateInvalid(
                "cutset witness digest or set mismatch".to_owned(),
            ));
        }
        let cutset = set.iter().cloned().collect::<IdSet>();
        verify_no_path_witness(
            &canonical.root_id,
            &witness.no_path,
            &nodes,
            &cutset,
            &mut budget,
        )?;
        if witness.private_paths.len() != set.len() {
            return Err(CutsetError::CertificateInvalid(
                "cutset private-path witness count mismatch".to_owned(),
            ));
        }
        for (blocker_id, private) in set.iter().zip(&witness.private_paths) {
            budget.tick()?;
            budget.consume(private.completion_set.len())?;
            if &private.blocker_id != blocker_id
                || !completion_sets.contains(&private.completion_set)
                || private.completion_set.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(CutsetError::CertificateInvalid(
                    "cutset private-path identity mismatch".to_owned(),
                ));
            }
            let completion = private
                .completion_set
                .iter()
                .cloned()
                .collect::<IdSet>();
            let intersection = cutset.intersection(&completion).cloned().collect::<IdSet>();
            if intersection != BTreeSet::from([blocker_id.clone()]) {
                return Err(CutsetError::CertificateInvalid(
                    "cutset private path does not isolate its blocker".to_owned(),
                ));
            }
            let leaves = verify_completion_derivation(
                &canonical.root_id,
                &private.derivation,
                &nodes,
                &mut budget,
            )?;
            if leaves != completion {
                return Err(CutsetError::CertificateInvalid(
                    "cutset private-path derivation leaves mismatch".to_owned(),
                ));
            }
        }
    }

    // Mutual minimal-transversal relations establish finite blocker duality:
    // every completion hits every cutset, and each member has a private edge.
    for completion in &parsed_completions {
        budget.tick()?;
        for cutset in &parsed_cutsets {
            budget.tick()?;
            if completion.is_disjoint(cutset) {
                return Err(CutsetError::CertificateInvalid(
                    "completion does not hit every blocker cutset".to_owned(),
                ));
            }
        }
    }

    // Every cutset element must be an actual unresolved blocker in the graph.
    for cutset in &parsed_cutsets {
        budget.tick()?;
        for blocker in cutset {
            budget.tick()?;
            if !matches!(nodes.get(blocker), Some(Proposition::Blocked { .. })) {
                return Err(CutsetError::CertificateInvalid(
                    "cutset contains a non-blocker node".to_owned(),
                ));
            }
        }
    }
    Ok(())
}

pub fn derive_proof_plan(graph: &ProofGraph, max_sets: usize) -> Result<ProofPlan, CutsetError> {
    if max_sets == 0 {
        return Err(CutsetError::InvalidEnumerationLimit);
    }
    let nodes = index_graph(graph)?;
    let mut reachability_stack = BTreeSet::new();
    let mut reachable = BTreeSet::new();
    validate_reachable_dag(
        &graph.root_id,
        &nodes,
        &mut reachability_stack,
        &mut reachable,
    )?;
    if let Some(unreachable) = nodes.keys().find(|node_id| !reachable.contains(*node_id)) {
        return Err(CutsetError::UnreachableNode(unreachable.clone()));
    }

    let mut visiting = BTreeSet::new();
    let mut cache = BTreeMap::new();
    let completions = completion_sets(&graph.root_id, &nodes, &mut visiting, &mut cache, max_sets)?;
    if completions.is_empty() {
        return Err(CutsetError::NoAdmissibleProofPath);
    }
    let cuts = minimal_hitting_sets(&completions, max_sets)?;
    Ok(ProofPlan {
        proof_completion_sets: completions
            .into_iter()
            .map(|set| set.into_iter().collect())
            .collect(),
        blocker_cutsets: cuts
            .into_iter()
            .map(|set| set.into_iter().collect())
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, proposition: Proposition) -> ProofNode {
        ProofNode {
            node_id: id.to_owned(),
            proposition,
        }
    }

    fn binding() -> ProofGraphBindingV0_1 {
        ProofGraphBindingV0_1 {
            claim_ref: "claim:aero-proof-certificate-test".into(),
            subject_ref: "subject:fixture-airframe".into(),
            configuration_ref: "configuration:fixture-v0".into(),
            claim_profile_sha256: "1".repeat(64),
            operating_envelope_sha256: "2".repeat(64),
            decision_context_sha256: "3".repeat(64),
            obligation_universe_sha256: "4".repeat(64),
            trust_policy_sha256: "5".repeat(64),
            authority_state_sha256: "6".repeat(64),
            source_state_sha256: "7".repeat(64),
            as_known_at_unix_ms: 1_767_225_600_000,
        }
    }

    fn or_of_ands() -> ProofGraph {
        ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::Any {
                        children: vec!["left".into(), "right".into()],
                    },
                ),
                node(
                    "left",
                    Proposition::All {
                        children: vec!["a".into(), "b".into()],
                    },
                ),
                node(
                    "right",
                    Proposition::All {
                        children: vec!["c".into(), "d".into()],
                    },
                ),
                node(
                    "a",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
                node(
                    "b",
                    Proposition::Blocked {
                        class: BlockerClass::Incomplete,
                    },
                ),
                node(
                    "c",
                    Proposition::Blocked {
                        class: BlockerClass::Unverified,
                    },
                ),
                node(
                    "d",
                    Proposition::Blocked {
                        class: BlockerClass::Stale,
                    },
                ),
            ],
        }
    }

    fn brute_force_minimal_hitting_sets(paths: &[IdSet], universe: &[String]) -> BTreeSet<IdSet> {
        let mut result = BTreeSet::new();
        for mask in 0usize..(1usize << universe.len()) {
            let candidate: IdSet = universe
                .iter()
                .enumerate()
                .filter(|(index, _)| (mask & (1usize << index)) != 0)
                .map(|(_, value)| value.clone())
                .collect();
            if !paths.iter().all(|path| !candidate.is_disjoint(path)) {
                continue;
            }
            let inclusion_minimal = candidate.iter().all(|removed| {
                let smaller: IdSet = candidate
                    .iter()
                    .filter(|value| *value != removed)
                    .cloned()
                    .collect();
                !paths.iter().all(|path| !smaller.is_disjoint(path))
            });
            if inclusion_minimal {
                result.insert(candidate);
            }
        }
        result
    }

    #[test]
    fn hitting_set_enumerator_matches_bruteforce_for_all_three_node_hypergraphs() {
        let universe = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        let edges: Vec<IdSet> = (1usize..(1usize << universe.len()))
            .map(|mask| {
                universe
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| (mask & (1usize << index)) != 0)
                    .map(|(_, value)| value.clone())
                    .collect()
            })
            .collect();

        for family_mask in 1usize..(1usize << edges.len()) {
            let paths: Vec<IdSet> = edges
                .iter()
                .enumerate()
                .filter(|(index, _)| (family_mask & (1usize << index)) != 0)
                .map(|(_, edge)| edge.clone())
                .collect();
            let observed_vec = minimal_hitting_sets(&paths, 128).unwrap();
            let observed: BTreeSet<IdSet> = observed_vec.iter().cloned().collect();
            let expected = brute_force_minimal_hitting_sets(&paths, &universe);
            assert_eq!(observed, expected, "family mask {family_mask}");

            // Finite hypergraph transversal duality: T(T(H)) is the
            // inclusion-minimal antichain of H for non-empty hyperedges.
            let reverse = minimal_hitting_sets(&observed_vec, 128).unwrap();
            assert_eq!(
                reverse,
                minimal_antichain(paths.clone()),
                "duality family mask {family_mask}"
            );
        }
    }

    #[test]
    fn derives_dual_completion_sets_and_blocker_cutsets() {
        let plan = derive_proof_plan(&or_of_ands(), 32).unwrap();
        assert_eq!(
            plan.proof_completion_sets,
            vec![
                vec!["a".to_owned(), "b".to_owned()],
                vec!["c".to_owned(), "d".to_owned()]
            ]
        );
        assert_eq!(
            plan.blocker_cutsets,
            vec![
                vec!["a".to_owned(), "c".to_owned()],
                vec!["a".to_owned(), "d".to_owned()],
                vec!["b".to_owned(), "c".to_owned()],
                vec!["b".to_owned(), "d".to_owned()],
            ]
        );
    }

    #[test]
    fn shared_common_cause_produces_singleton_cutset() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::Any {
                        children: vec!["path_a".into(), "path_b".into()],
                    },
                ),
                node(
                    "path_a",
                    Proposition::All {
                        children: vec!["a".into(), "shared".into()],
                    },
                ),
                node(
                    "path_b",
                    Proposition::All {
                        children: vec!["b".into(), "shared".into()],
                    },
                ),
                node(
                    "a",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
                node(
                    "b",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
                node(
                    "shared",
                    Proposition::Blocked {
                        class: BlockerClass::Unverified,
                    },
                ),
            ],
        };
        let plan = derive_proof_plan(&graph, 32).unwrap();
        assert_eq!(
            plan.proof_completion_sets,
            vec![
                vec![String::from("a"), String::from("shared")],
                vec![String::from("b"), String::from("shared")],
            ]
        );
        assert!(plan.blocker_cutsets.contains(&vec![String::from("shared")]));
    }

    #[test]
    fn satisfied_alternative_means_no_blocker_cutset() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::Any {
                        children: vec!["verified".into(), "missing".into()],
                    },
                ),
                node("verified", Proposition::Satisfied),
                node(
                    "missing",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
            ],
        };
        let plan = derive_proof_plan(&graph, 16).unwrap();
        assert_eq!(plan.proof_completion_sets, vec![Vec::<String>::new()]);
        assert!(plan.blocker_cutsets.is_empty());
    }

    #[test]
    fn rejects_oversized_node_ids_and_ineligibility_reasons() {
        let oversized_id = "x".repeat(MAX_PROOF_NODE_ID_BYTES_V0_1 + 1);
        let graph = ProofGraph {
            root_id: oversized_id.clone(),
            nodes: vec![node(
                &oversized_id,
                Proposition::Blocked {
                    class: BlockerClass::Missing,
                },
            )],
        };
        assert!(matches!(
            derive_proof_plan(&graph, 16),
            Err(CutsetError::EmptyNodeId)
        ));

        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![node(
                "root",
                Proposition::Ineligible {
                    reason: "x".repeat(MAX_INELIGIBILITY_REASON_BYTES_V0_1 + 1),
                },
            )],
        };
        assert!(matches!(
            derive_proof_plan(&graph, 16),
            Err(CutsetError::EmptyIneligibilityReason(id)) if id == "root"
        ));
    }

    #[test]
    fn rejects_empty_ineligibility_reason() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![node(
                "root",
                Proposition::Ineligible {
                    reason: "   ".into(),
                },
            )],
        };
        assert!(matches!(
            derive_proof_plan(&graph, 16),
            Err(CutsetError::EmptyIneligibilityReason(id)) if id == "root"
        ));
    }

    #[test]
    fn impossible_branch_does_not_hide_an_admissible_or_alternative() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::Any {
                        children: vec!["impossible".into(), "possible".into()],
                    },
                ),
                node(
                    "impossible",
                    Proposition::Ineligible {
                        reason: "out of scope".into(),
                    },
                ),
                node(
                    "possible",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
            ],
        };
        let plan = derive_proof_plan(&graph, 16).unwrap();
        assert_eq!(
            plan.proof_completion_sets,
            vec![vec!["possible".to_owned()]]
        );
        assert_eq!(plan.blocker_cutsets, vec![vec!["possible".to_owned()]]);
    }

    #[test]
    fn rejects_missing_references_cycles_and_duplicate_ids() {
        let missing = ProofGraph {
            root_id: "root".into(),
            nodes: vec![node(
                "root",
                Proposition::All {
                    children: vec!["absent".into()],
                },
            )],
        };
        assert!(matches!(
            derive_proof_plan(&missing, 16),
            Err(CutsetError::MissingChild { .. })
        ));

        let cycle = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::All {
                        children: vec!["child".into()],
                    },
                ),
                node(
                    "child",
                    Proposition::Any {
                        children: vec!["root".into()],
                    },
                ),
            ],
        };
        assert!(matches!(
            derive_proof_plan(&cycle, 16),
            Err(CutsetError::Cycle(_))
        ));

        let duplicate = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node("root", Proposition::Satisfied),
                node("root", Proposition::Satisfied),
            ],
        };
        assert!(matches!(
            derive_proof_plan(&duplicate, 16),
            Err(CutsetError::DuplicateNodeId(_))
        ));
    }

    #[test]
    fn validates_reachable_cycles_even_in_semantically_impossible_branches() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::All {
                        children: vec!["impossible".into(), "cycle-a".into()],
                    },
                ),
                node(
                    "impossible",
                    Proposition::Ineligible {
                        reason: "not applicable".into(),
                    },
                ),
                node(
                    "cycle-a",
                    Proposition::Any {
                        children: vec!["cycle-b".into()],
                    },
                ),
                node(
                    "cycle-b",
                    Proposition::All {
                        children: vec!["cycle-a".into()],
                    },
                ),
            ],
        };
        assert!(matches!(
            derive_proof_plan(&graph, 32),
            Err(CutsetError::Cycle(_))
        ));
    }

    #[test]
    fn structurally_reachable_nodes_are_not_called_orphans_after_impossible_and_child() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::All {
                        children: vec!["impossible".into(), "later".into()],
                    },
                ),
                node(
                    "impossible",
                    Proposition::Ineligible {
                        reason: "out of scope".into(),
                    },
                ),
                node(
                    "later",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
            ],
        };
        assert!(matches!(
            derive_proof_plan(&graph, 16),
            Err(CutsetError::NoAdmissibleProofPath)
        ));
    }

    #[test]
    fn rejects_uncommitted_unknown_graph_fields_and_noncanonical_ids() {
        let mut graph = or_of_ands();
        let mut value = serde_json::to_value(&graph).unwrap();
        value["unbound_extension"] = serde_json::json!("ignored-by-permissive-parser");
        assert!(serde_json::from_value::<ProofGraph>(value).is_err());

        graph.root_id = " root ".into();
        assert!(matches!(
            derive_proof_plan(&graph, 32),
            Err(CutsetError::EmptyNodeId)
        ));

        let mut graph = or_of_ands();
        let mut value = serde_json::to_value(&graph).unwrap();
        value["nodes"][0]["proposition"]["unbound_extension"] =
            serde_json::json!("ignored-by-permissive-parser");
        assert!(serde_json::from_value::<ProofGraph>(value).is_err());

        let mut graph = or_of_ands();
        if let Proposition::Any { children } = &mut graph.nodes[0].proposition {
            children[0] = " left ".into();
        }
        assert!(matches!(
            derive_proof_plan(&graph, 32),
            Err(CutsetError::EmptyNodeId)
        ));
    }

    #[test]
    fn rejects_nodes_outside_root_closure() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
                node(
                    "orphan",
                    Proposition::Blocked {
                        class: BlockerClass::Stale,
                    },
                ),
            ],
        };
        assert!(matches!(
            derive_proof_plan(&graph, 16),
            Err(CutsetError::UnreachableNode(id)) if id == "orphan"
        ));
    }

    #[test]
    fn abstains_when_enumeration_limit_is_exceeded() {
        let graph = or_of_ands();
        assert!(matches!(
            derive_proof_plan(&graph, 1),
            Err(CutsetError::EnumerationLimitExceeded { limit: 1 })
        ));
    }

    #[test]
    fn shared_json_fixture_matches_rust_completion_and_cutset_vectors() {
        #[derive(Deserialize)]
        struct Fixture {
            schema: String,
            cases: Vec<FixtureCase>,
        }
        #[derive(Deserialize)]
        struct FixtureCase {
            case_id: String,
            graph: ProofGraph,
            expected: ProofPlan,
        }

        let fixture: Fixture = serde_json::from_str(include_str!(
            "../../../../docs/research/aviation/examples/aero_proof_blocker_cutsets_v0_1.json"
        ))
        .unwrap();
        assert_eq!(fixture.schema, "AeroProofBlockerCutsetsFixtureV0_1");
        for case in fixture.cases {
            let result = derive_proof_plan(&case.graph, 128).unwrap();
            assert_eq!(result, case.expected, "fixture case {}", case.case_id);
        }
    }

    #[test]
    fn certified_plan_has_completion_derivations_and_dual_private_witnesses() {
        let graph = or_of_ands();
        let certified = derive_certified_proof_plan(&graph, &binding(), 32).unwrap();
        verify_certified_proof_plan(&graph, &binding(), &certified).unwrap();

        assert_eq!(certified.completion_witnesses.len(), 2);
        assert_eq!(certified.cutset_witnesses.len(), 4);
        for witness in &certified.completion_witnesses {
            assert_eq!(witness.private_cutsets.len(), witness.completion_set.len());
        }
        for witness in &certified.cutset_witnesses {
            assert_eq!(witness.private_paths.len(), witness.cutset.len());
        }
    }

    #[test]
    fn certificate_verifier_rejects_mutually_minimal_but_incomplete_dual_families() {
        let graph = or_of_ands();
        let mut certified = derive_certified_proof_plan(&graph, 32).unwrap();

        // A={a,b}, B={c,d}; the two retained cutsets {a,c} and {b,d}
        // both hit both completions and have private edges. Nevertheless
        // {a,d} and {b,c} are also minimal cutsets, so this certificate
        // must not be called complete.
        certified
            .plan
            .blocker_cutsets
            .retain(|cutset| cutset == &vec!["a".to_owned(), "c".to_owned()]
                || cutset == &vec!["b".to_owned(), "d".to_owned()]);
        certified
            .cutset_witnesses
            .retain(|witness| witness.cutset == vec!["a".to_owned(), "c".to_owned()]
                || witness.cutset == vec!["b".to_owned(), "d".to_owned()]);
        for witness in &mut certified.completion_witnesses {
            witness.private_cutsets.retain(|private| {
                private.cutset == vec!["a".to_owned(), "c".to_owned()]
                    || private.cutset == vec!["b".to_owned(), "d".to_owned()]
            });
        }
        assert!(matches!(
            verify_certified_proof_plan(&graph, &certified),
            Err(CutsetError::CertificateInvalid(reason))
                if reason.contains("cutset family is incomplete")
        ));
    }

    #[test]
    fn certificate_completeness_oracle_abstains_when_powerset_exceeds_budget() {
        let graph = or_of_ands();
        let certified = derive_certified_proof_plan(&graph, 32).unwrap();
        assert!(matches!(
            verify_certified_proof_plan_with_limit(&graph, &binding(), &certified, 8),
            Err(CutsetError::CertificateVerificationLimitExceeded { limit: 8 })
        ));
    }

    #[test]
    fn certificate_verification_budget_exhaustion_abstains() {
        let graph = or_of_ands();
        let certified = derive_certified_proof_plan(&graph, 32).unwrap();
        assert!(matches!(
            verify_certified_proof_plan_with_limit(&graph, &binding(), &certified, 0),
            Err(CutsetError::InvalidCertificateVerificationLimit)
        ));
        assert!(matches!(
            verify_certified_proof_plan_with_limit(&graph, &binding(), &certified, 1),
            Err(CutsetError::CertificateVerificationLimitExceeded { limit: 1 })
        ));
        verify_certified_proof_plan(&graph, &binding(), &certified).unwrap();
    }

    #[test]
    fn certificate_verifier_rejects_missing_completion_family() {
        let graph = or_of_ands();
        let mut certified = derive_certified_proof_plan(&graph, 32).unwrap();
        certified.plan.proof_completion_sets.clear();
        certified.completion_witnesses.clear();
        assert!(verify_certified_proof_plan(&graph, &certified).is_err());
    }

    #[test]
    fn certificate_verifier_rejects_graph_substitution_and_forged_completion_leaves() {
        let graph = or_of_ands();
        let certified = derive_certified_proof_plan(&graph, 32).unwrap();

        let mut other_graph = graph.clone();
        other_graph.nodes.push(node(
            "extra",
            Proposition::Blocked {
                class: BlockerClass::Stale,
            },
        ));
        assert!(verify_certified_proof_plan(&other_graph, &binding(), &certified).is_err());

        let mut forged = certified.clone();
        forged.completion_witnesses[0].completion_set.push("forged".to_owned());
        assert!(verify_certified_proof_plan(&graph, &forged).is_err());
    }

    #[test]
    fn certificate_verifier_rejects_missing_private_path_and_corrupt_no_path_tree() {
        let graph = or_of_ands();
        let certified = derive_certified_proof_plan(&graph, 32).unwrap();

        let mut missing_private = certified.clone();
        missing_private.cutset_witnesses[0].private_paths.pop();
        assert!(verify_certified_proof_plan(&graph, &binding(), &missing_private).is_err());

        let mut corrupt_no_path = certified.clone();
        corrupt_no_path.cutset_witnesses[0].no_path = NoPathWitness::Ineligible {
            node_id: "root".to_owned(),
            reason: "fabricated".to_owned(),
        };
        assert!(verify_certified_proof_plan(&graph, &binding(), &corrupt_no_path).is_err());
    }

    #[test]
    fn certified_common_cause_cutset_has_a_singleton_private_path() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::Any {
                        children: vec!["path_a".into(), "path_b".into()],
                    },
                ),
                node(
                    "path_a",
                    Proposition::All {
                        children: vec!["a".into(), "shared".into()],
                    },
                ),
                node(
                    "path_b",
                    Proposition::All {
                        children: vec!["b".into(), "shared".into()],
                    },
                ),
                node(
                    "a",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
                node(
                    "b",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
                node(
                    "shared",
                    Proposition::Blocked {
                        class: BlockerClass::Unverified,
                    },
                ),
            ],
        };
        let certified = derive_certified_proof_plan(&graph, 32).unwrap();
        verify_certified_proof_plan(&graph, &certified).unwrap();
        let shared_cutset = certified
            .cutset_witnesses
            .iter()
            .find(|witness| witness.cutset == vec!["shared".to_owned()])
            .expect("shared common cause is a singleton cutset");
        assert_eq!(shared_cutset.private_paths.len(), 1);
        assert_eq!(
            shared_cutset.private_paths[0].completion_set,
            vec!["a".to_owned(), "shared".to_owned()]
        );
    }

    #[test]
    fn shared_known_answer_certificates_match_independent_fixtures() {
        #[derive(Deserialize)]
        struct Fixture {
            schema: String,
            cases: Vec<FixtureCase>,
        }
        #[derive(Deserialize)]
        struct FixtureCase {
            case_id: String,
            graph: ProofGraph,
            binding: ProofGraphBindingV0_1,
            certified: CertifiedProofPlan,
        }

        let fixture: Fixture = serde_json::from_str(include_str!(
            "../../../../docs/research/aviation/examples/aero_certified_proof_plan_v0_1.json"
        ))
        .unwrap();
        assert_eq!(fixture.schema, "AeroCertifiedProofPlanFixtureV0_1");
        assert_eq!(fixture.cases.len(), 3);
        for case in fixture.cases {
            let generated = derive_certified_proof_plan(&case.graph, &case.binding, 32)
                .unwrap_or_else(|error| panic!("case {}: {error}", case.case_id));
            assert_eq!(generated, case.certified, "fixture case {}", case.case_id);
            verify_certified_proof_plan(&case.graph, &case.binding, &case.certified)
                .unwrap_or_else(|error| panic!("case {}: {error}", case.case_id));
        }
    }

    #[test]
    fn certificate_graph_commitment_is_invariant_to_node_and_child_order() {
        let graph = or_of_ands();
        let certified = derive_certified_proof_plan(&graph, 32).unwrap();

        let mut reordered = graph.clone();
        reordered.nodes.reverse();
        for node in &mut reordered.nodes {
            if let Proposition::All { children } | Proposition::Any { children } =
                &mut node.proposition
            {
                children.reverse();
            }
        }
        verify_certified_proof_plan(&reordered, &binding(), &certified).unwrap();
    }

    #[test]
    fn certified_satisfied_alternative_has_no_blocker_cutsets() {
        let graph = ProofGraph {
            root_id: "root".into(),
            nodes: vec![
                node(
                    "root",
                    Proposition::Any {
                        children: vec!["verified".into(), "missing".into()],
                    },
                ),
                node("verified", Proposition::Satisfied),
                node(
                    "missing",
                    Proposition::Blocked {
                        class: BlockerClass::Missing,
                    },
                ),
            ],
        };
        let certified = derive_certified_proof_plan(&graph, &binding(), 16).unwrap();
        verify_certified_proof_plan(&graph, &certified).unwrap();
        assert_eq!(certified.plan.blocker_cutsets, Vec::<Vec<String>>::new());
        assert_eq!(certified.completion_witnesses[0].completion_set, Vec::<String>::new());
    }

    #[test]
    fn input_node_order_does_not_change_results() {
        let mut graph = or_of_ands();
        let expected = derive_proof_plan(&graph, 32).unwrap();
        graph.nodes.reverse();
        assert_eq!(derive_proof_plan(&graph, 32).unwrap(), expected);
    }
}
