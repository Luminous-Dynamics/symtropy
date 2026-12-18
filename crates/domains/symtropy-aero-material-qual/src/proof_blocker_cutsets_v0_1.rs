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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertifiedProofPlan {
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

fn valid_node_id(value: &str) -> bool {
    !value.trim().is_empty()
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
                if reason.trim().is_empty() {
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
    fn input_node_order_does_not_change_results() {
        let mut graph = or_of_ands();
        let expected = derive_proof_plan(&graph, 32).unwrap();
        graph.nodes.reverse();
        assert_eq!(derive_proof_plan(&graph, 32).unwrap(), expected);
    }
}
