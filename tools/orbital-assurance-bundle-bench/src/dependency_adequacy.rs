//! Independent dependency-graph adequacy challenge for assurance claims.
//!
//! This module compares declared producer/consumer/composed edges against a
//! separately authored typed dependency grammar. It detects omissions and
//! common-mode omissions in the finite declared profile. It does not prove
//! open-world graph completeness, validate physical truth, or grant authority.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

const SCHEMA: &str = "luminous.orbital-dependency-adequacy.corpus.v0.1";
const CLAIM_CEILING: &str = "synthetic-independent-dependency-grammar-adequacy-only";
const MAX_CASES: usize = 256;
const MAX_NODES: usize = 8192;
const MAX_EDGES: usize = 32768;
const MAX_REQUIREMENTS: usize = 16384;

fn valid_id(value: &str) -> bool {
    !value.trim().is_empty() && value.is_ascii()
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn edge_digest(edge: &DependencyEdge) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"LUMINOUS-DEPENDENCY-ADEQUACY-EDGE-V1\0");
    for value in [&edge.from_node_id, &edge.to_node_id] {
        hasher.update((value.len() as u64).to_be_bytes());
        hasher.update(value.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

fn hash_field(hasher: &mut Sha256, value: &str) {
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value.as_bytes());
}

fn sorted_edges(edges: &[DependencyEdge]) -> Vec<&DependencyEdge> {
    let mut sorted = edges.iter().collect::<Vec<_>>();
    sorted.sort_by(|left, right| {
        (&left.from_node_id, &left.to_node_id)
            .cmp(&(&right.from_node_id, &right.to_node_id))
    });
    sorted
}

fn edge_set_digest(domain: &[u8], scope_sha256: &str, edges: &[DependencyEdge]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(domain);
    hash_field(&mut hasher, scope_sha256);
    let sorted = sorted_edges(edges);
    hasher.update((sorted.len() as u64).to_be_bytes());
    for edge in sorted {
        hash_field(&mut hasher, &edge.from_node_id);
        hash_field(&mut hasher, &edge.to_node_id);
    }
    format!("{:x}", hasher.finalize())
}

fn composed_graph_digest(case: &AdequacyCase) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"LUMINOUS-DEPENDENCY-ADEQUACY-COMPOSED-GRAPH-V1\0");
    hash_field(&mut hasher, &case.graph_scope_sha256);
    let mut nodes = case.nodes.iter().collect::<Vec<_>>();
    nodes.sort_by(|left, right| left.node_id.cmp(&right.node_id));
    hasher.update((nodes.len() as u64).to_be_bytes());
    for node in nodes {
        hash_field(&mut hasher, &node.node_id);
        hash_field(&mut hasher, &node.node_kind);
        hash_field(&mut hasher, &node.subject_id);
        hash_field(&mut hasher, &node.scope_sha256);
    }
    let edges = sorted_edges(&case.composed_edges);
    hasher.update((edges.len() as u64).to_be_bytes());
    for edge in edges {
        hash_field(&mut hasher, &edge.from_node_id);
        hash_field(&mut hasher, &edge.to_node_id);
    }
    format!("{:x}", hasher.finalize())
}

fn independent_grammar_digest(case: &AdequacyCase) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"LUMINOUS-DEPENDENCY-ADEQUACY-INDEPENDENT-GRAMMAR-V1\0");
    hash_field(&mut hasher, &case.graph_scope_sha256);
    let mut requirements = case.independent_requirements.iter().collect::<Vec<_>>();
    requirements.sort_by(|left, right| left.requirement_id.cmp(&right.requirement_id));
    hasher.update((requirements.len() as u64).to_be_bytes());
    for requirement in requirements {
        hash_field(&mut hasher, &requirement.requirement_id);
        hash_field(&mut hasher, &requirement.rule_id);
        hash_field(&mut hasher, &requirement.producer_kind);
        hash_field(&mut hasher, &requirement.producer_subject_id);
        hash_field(&mut hasher, &requirement.producer_scope_sha256);
        hash_field(&mut hasher, &requirement.consumer_kind);
        hash_field(&mut hasher, &requirement.consumer_subject_id);
        hash_field(&mut hasher, &requirement.consumer_scope_sha256);
    }
    format!("{:x}", hasher.finalize())
}


#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum AdequacyStatus {
    GraphCompleteWithinDeclaredGrammar,
    MissingDependencyEdge,
    CommonModeDependencyOmission,
    DependencyModelInadequate,
    DependencySourceUnavailable,
    InvalidGraph,
    Indeterminate,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DependencyNode {
    pub node_id: String,
    pub node_kind: String,
    pub subject_id: String,
    pub scope_sha256: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct DependencyEdge {
    pub from_node_id: String,
    pub to_node_id: String,
}

/// An independently authored requirement rule. It describes the producer and
/// consumer by typed identity, subject and scope rather than copying a declared
/// edge. Exactly one node must satisfy each endpoint selector.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct IndependentDependencyRequirement {
    pub requirement_id: String,
    pub rule_id: String,
    pub producer_kind: String,
    pub producer_subject_id: String,
    pub producer_scope_sha256: String,
    pub consumer_kind: String,
    pub consumer_subject_id: String,
    pub consumer_scope_sha256: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdequacyCase {
    pub case_id: String,
    pub graph_scope_sha256: String,
    pub producer_manifest_sha256: String,
    pub consumer_manifest_sha256: String,
    pub composed_graph_sha256: String,
    pub independent_grammar_sha256: String,
    pub required_root_node_ids: Vec<String>,
    pub nodes: Vec<DependencyNode>,
    pub producer_manifest_edges: Vec<DependencyEdge>,
    pub consumer_manifest_edges: Vec<DependencyEdge>,
    pub composed_edges: Vec<DependencyEdge>,
    pub independent_requirements: Vec<IndependentDependencyRequirement>,
    pub expected_status: AdequacyStatus,
    pub expected_missing_edges: Vec<DependencyEdge>,
    pub expected_common_mode_edges: Vec<DependencyEdge>,
    pub expected_extra_composed_edges: Vec<DependencyEdge>,
    pub expected_ambiguous_requirement_ids: Vec<String>,
    pub expected_unavailable_requirement_ids: Vec<String>,
    pub expected_uncovered_required_root_node_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AdequacyCorpus {
    pub schema: String,
    pub claim_ceiling: String,
    pub cases: Vec<AdequacyCase>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RequirementResolution {
    pub requirement_id: String,
    pub rule_id: String,
    pub producer_node_id: Option<String>,
    pub consumer_node_id: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CaseResult {
    pub case_id: String,
    pub status: AdequacyStatus,
    pub node_count: usize,
    pub composed_edge_count: usize,
    pub independently_required_edge_count: usize,
    pub missing_edge_ids: Vec<String>,
    pub common_mode_missing_edge_ids: Vec<String>,
    pub extra_composed_edge_ids: Vec<String>,
    pub ambiguous_requirement_ids: Vec<String>,
    pub unavailable_requirement_ids: Vec<String>,
    pub uncovered_required_root_node_ids: Vec<String>,
    pub resolutions: Vec<RequirementResolution>,
    pub invalid_graph_detail: Option<String>,
    pub authority_granted: bool,
    pub expected_result_matched: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Summary {
    pub case_count: usize,
    pub graph_complete_cases: usize,
    pub missing_edge_cases: usize,
    pub common_mode_omission_cases: usize,
    pub dependency_model_inadequate_cases: usize,
    pub dependency_source_unavailable_cases: usize,
    pub invalid_graph_cases: usize,
    pub missing_edges: usize,
    pub common_mode_missing_edges: usize,
    pub extra_composed_edges: usize,
    pub ambiguous_requirements: usize,
    pub unavailable_requirements: usize,
    pub uncovered_required_roots: usize,
    pub expected_result_mismatches: usize,
    pub authority_grants: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AdequacyEvaluation {
    pub result: String,
    pub schema: String,
    pub claim_ceiling: String,
    pub summary: Summary,
    pub cases: Vec<CaseResult>,
    pub authority_granted: bool,
}

fn invalid_case(case: &AdequacyCase, detail: &str) -> CaseResult {
    CaseResult {
        case_id: case.case_id.clone(),
        status: AdequacyStatus::InvalidGraph,
        node_count: case.nodes.len(),
        composed_edge_count: case.composed_edges.len(),
        independently_required_edge_count: 0,
        missing_edge_ids: Vec::new(),
        common_mode_missing_edge_ids: Vec::new(),
        extra_composed_edge_ids: Vec::new(),
        ambiguous_requirement_ids: Vec::new(),
        unavailable_requirement_ids: Vec::new(),
        uncovered_required_root_node_ids: Vec::new(),
        resolutions: Vec::new(),
        invalid_graph_detail: Some(detail.to_string()),
        authority_granted: false,
        expected_result_matched: case.expected_status == AdequacyStatus::InvalidGraph,
    }
}

fn validate_edge_list(
    edges: &[DependencyEdge],
    node_ids: &BTreeSet<&str>,
    label: &str,
) -> Result<BTreeSet<DependencyEdge>, String> {
    if edges.len() > MAX_EDGES {
        return Err(format!("{label} exceeds edge bound"));
    }
    let mut result = BTreeSet::new();
    for edge in edges {
        if !valid_id(&edge.from_node_id)
            || !valid_id(&edge.to_node_id)
            || edge.from_node_id == edge.to_node_id
            || !node_ids.contains(edge.from_node_id.as_str())
            || !node_ids.contains(edge.to_node_id.as_str())
            || !result.insert(edge.clone())
        {
            return Err(format!("{label} contains a malformed, missing-endpoint or duplicate edge"));
        }
    }
    Ok(result)
}

fn resolve_requirement(
    requirement: &IndependentDependencyRequirement,
    nodes: &[DependencyNode],
) -> Result<(DependencyEdge, RequirementResolution), RequirementResolution> {
    let producers = nodes
        .iter()
        .filter(|node| {
            node.node_kind == requirement.producer_kind
                && node.subject_id == requirement.producer_subject_id
                && node.scope_sha256 == requirement.producer_scope_sha256
        })
        .collect::<Vec<_>>();
    let consumers = nodes
        .iter()
        .filter(|node| {
            node.node_kind == requirement.consumer_kind
                && node.subject_id == requirement.consumer_subject_id
                && node.scope_sha256 == requirement.consumer_scope_sha256
        })
        .collect::<Vec<_>>();

    if producers.len() > 1 || consumers.len() > 1 {
        return Err(RequirementResolution {
            requirement_id: requirement.requirement_id.clone(),
            rule_id: requirement.rule_id.clone(),
            producer_node_id: producers.first().map(|node| node.node_id.clone()),
            consumer_node_id: consumers.first().map(|node| node.node_id.clone()),
            status: "AMBIGUOUS_ENDPOINT".to_string(),
        });
    }
    if producers.is_empty() || consumers.is_empty() {
        return Err(RequirementResolution {
            requirement_id: requirement.requirement_id.clone(),
            rule_id: requirement.rule_id.clone(),
            producer_node_id: None,
            consumer_node_id: None,
            status: "REQUIRED_ENDPOINT_UNAVAILABLE".to_string(),
        });
    }

    let producer = producers[0];
    let consumer = consumers[0];
    Ok((
        DependencyEdge {
            from_node_id: producer.node_id.clone(),
            to_node_id: consumer.node_id.clone(),
        },
        RequirementResolution {
            requirement_id: requirement.requirement_id.clone(),
            rule_id: requirement.rule_id.clone(),
            producer_node_id: Some(producer.node_id.clone()),
            consumer_node_id: Some(consumer.node_id.clone()),
            status: "RESOLVED".to_string(),
        },
    ))
}

fn evaluate_case(case: &AdequacyCase) -> CaseResult {
    if !valid_id(&case.case_id)
        || !valid_sha256(&case.graph_scope_sha256)
        || !valid_sha256(&case.producer_manifest_sha256)
        || !valid_sha256(&case.consumer_manifest_sha256)
        || !valid_sha256(&case.composed_graph_sha256)
        || !valid_sha256(&case.independent_grammar_sha256)
        || case.nodes.is_empty()
        || case.nodes.len() > MAX_NODES
        || case.independent_requirements.len() > MAX_REQUIREMENTS
        || case.required_root_node_ids.is_empty()
    {
        return invalid_case(case, "invalid case identity, digest or bounds");
    }

    let mut nodes_by_id = BTreeMap::new();
    let mut node_ids = BTreeSet::new();
    for node in &case.nodes {
        if !valid_id(&node.node_id)
            || !valid_id(&node.node_kind)
            || !valid_id(&node.subject_id)
            || !valid_sha256(&node.scope_sha256)
            || !node_ids.insert(node.node_id.as_str())
        {
            return invalid_case(case, "duplicate node or malformed node identity/scope");
        }
        nodes_by_id.insert(node.node_id.as_str(), node);
    }

    let roots = case.required_root_node_ids.iter().collect::<BTreeSet<_>>();
    if roots.len() != case.required_root_node_ids.len()
        || case.required_root_node_ids.iter().any(|root| !node_ids.contains(root.as_str()))
    {
        return invalid_case(case, "required root is missing or duplicated");
    }

    let producer_edges = match validate_edge_list(&case.producer_manifest_edges, &node_ids, "producer manifest") {
        Ok(edges) => edges,
        Err(detail) => return invalid_case(case, &detail),
    };
    let consumer_edges = match validate_edge_list(&case.consumer_manifest_edges, &node_ids, "consumer manifest") {
        Ok(edges) => edges,
        Err(detail) => return invalid_case(case, &detail),
    };
    let composed_edges = match validate_edge_list(&case.composed_edges, &node_ids, "composed graph") {
        Ok(edges) => edges,
        Err(detail) => return invalid_case(case, &detail),
    };

    if edge_set_digest(
        b"LUMINOUS-DEPENDENCY-ADEQUACY-PRODUCER-EDGES-V1\0",
        &case.graph_scope_sha256,
        &case.producer_manifest_edges,
    ) != case.producer_manifest_sha256
    {
        return invalid_case(case, "producer edge-manifest digest mismatch");
    }
    if edge_set_digest(
        b"LUMINOUS-DEPENDENCY-ADEQUACY-CONSUMER-EDGES-V1\0",
        &case.graph_scope_sha256,
        &case.consumer_manifest_edges,
    ) != case.consumer_manifest_sha256
    {
        return invalid_case(case, "consumer edge-manifest digest mismatch");
    }
    if composed_graph_digest(case) != case.composed_graph_sha256 {
        return invalid_case(case, "composed graph content digest mismatch");
    }
    if independent_grammar_digest(case) != case.independent_grammar_sha256 {
        return invalid_case(case, "independent grammar content digest mismatch");
    }

    let mut requirement_ids = BTreeSet::new();
    let mut required_edges = BTreeSet::new();
    let mut resolutions = Vec::new();
    let mut ambiguous_requirement_ids = Vec::new();
    let mut unavailable_requirement_ids = Vec::new();

    for requirement in &case.independent_requirements {
        if !valid_id(&requirement.requirement_id)
            || !valid_id(&requirement.rule_id)
            || !valid_id(&requirement.producer_kind)
            || !valid_id(&requirement.producer_subject_id)
            || !valid_sha256(&requirement.producer_scope_sha256)
            || !valid_id(&requirement.consumer_kind)
            || !valid_id(&requirement.consumer_subject_id)
            || !valid_sha256(&requirement.consumer_scope_sha256)
            || !requirement_ids.insert(requirement.requirement_id.as_str())
        {
            return invalid_case(case, "duplicate or malformed independent dependency rule");
        }

        match resolve_requirement(requirement, &case.nodes) {
            Ok((edge, resolution)) => {
                if !required_edges.insert(edge) {
                    return invalid_case(case, "independent grammar resolves duplicate required edges");
                }
                resolutions.push(resolution);
            }
            Err(resolution) if resolution.status == "AMBIGUOUS_ENDPOINT" => {
                ambiguous_requirement_ids.push(requirement.requirement_id.clone());
                resolutions.push(resolution);
            }
            Err(resolution) => {
                unavailable_requirement_ids.push(requirement.requirement_id.clone());
                resolutions.push(resolution);
            }
        }
    }

    let covered_root_node_ids = resolutions
        .iter()
        .filter_map(|resolution| resolution.consumer_node_id.as_deref())
        .collect::<BTreeSet<_>>();
    let uncovered_required_root_node_ids = case
        .required_root_node_ids
        .iter()
        .filter(|root| !covered_root_node_ids.contains(root.as_str()))
        .cloned()
        .collect::<Vec<_>>();

    let missing_edges = required_edges
        .difference(&composed_edges)
        .cloned()
        .collect::<Vec<_>>();
    let common_mode_edges = missing_edges
        .iter()
        .filter(|edge| {
            !producer_edges.contains(*edge)
                && !consumer_edges.contains(*edge)
                && !composed_edges.contains(*edge)
        })
        .cloned()
        .collect::<Vec<_>>();
    // Until every requirement endpoint resolves uniquely, the independent
    // grammar does not define a complete required-edge set. Do not label any
    // composed edge "extra" against an incomplete/ambiguous grammar.
    let extra_edges = if ambiguous_requirement_ids.is_empty()
        && unavailable_requirement_ids.is_empty()
    {
        composed_edges
            .difference(&required_edges)
            .cloned()
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let missing_edge_ids = missing_edges.iter().map(edge_digest).collect::<Vec<_>>();
    let common_mode_missing_edge_ids =
        common_mode_edges.iter().map(edge_digest).collect::<Vec<_>>();
    let extra_composed_edge_ids = extra_edges.iter().map(edge_digest).collect::<Vec<_>>();

    ambiguous_requirement_ids.sort();
    unavailable_requirement_ids.sort();
    uncovered_required_root_node_ids.sort();

    let status = if !ambiguous_requirement_ids.is_empty()
        || !uncovered_required_root_node_ids.is_empty()
    {
        AdequacyStatus::DependencyModelInadequate
    } else if !unavailable_requirement_ids.is_empty() {
        AdequacyStatus::DependencySourceUnavailable
    } else if !common_mode_edges.is_empty() {
        AdequacyStatus::CommonModeDependencyOmission
    } else if !missing_edges.is_empty() {
        AdequacyStatus::MissingDependencyEdge
    } else {
        AdequacyStatus::GraphCompleteWithinDeclaredGrammar
    };

    let mut resolutions = resolutions;
    resolutions.sort_by(|left, right| left.requirement_id.cmp(&right.requirement_id));
    let expected_missing = case.expected_missing_edges.iter().map(edge_digest).collect::<BTreeSet<_>>();
    let expected_common = case.expected_common_mode_edges.iter().map(edge_digest).collect::<BTreeSet<_>>();
    let expected_ambiguous = case.expected_ambiguous_requirement_ids.iter().cloned().collect::<BTreeSet<_>>();
    let expected_unavailable = case.expected_unavailable_requirement_ids.iter().cloned().collect::<BTreeSet<_>>();
    let expected_extra = case.expected_extra_composed_edges.iter().map(edge_digest).collect::<BTreeSet<_>>();
    let expected_uncovered_roots = case
        .expected_uncovered_required_root_node_ids
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let matched = status == case.expected_status
        && expected_missing == missing_edge_ids.iter().cloned().collect()
        && expected_common == common_mode_missing_edge_ids.iter().cloned().collect()
        && expected_ambiguous == ambiguous_requirement_ids.iter().cloned().collect()
        && expected_unavailable == unavailable_requirement_ids.iter().cloned().collect()
        && expected_extra == extra_composed_edge_ids.iter().cloned().collect()
        && expected_uncovered_roots
            == uncovered_required_root_node_ids.iter().cloned().collect();

    CaseResult {
        case_id: case.case_id.clone(),
        status,
        node_count: nodes_by_id.len(),
        composed_edge_count: composed_edges.len(),
        independently_required_edge_count: required_edges.len(),
        missing_edge_ids,
        common_mode_missing_edge_ids,
        extra_composed_edge_ids,
        ambiguous_requirement_ids,
        unavailable_requirement_ids,
        uncovered_required_root_node_ids,
        resolutions,
        invalid_graph_detail: None,
        authority_granted: false,
        expected_result_matched: matched,
    }
}

pub fn evaluate(corpus: &AdequacyCorpus) -> Result<AdequacyEvaluation, String> {
    if corpus.schema != SCHEMA
        || corpus.claim_ceiling != CLAIM_CEILING
        || corpus.cases.is_empty()
        || corpus.cases.len() > MAX_CASES
    {
        return Err("unsupported dependency-adequacy corpus or claim ceiling".to_string());
    }

    let mut case_ids = BTreeSet::new();
    let mut cases = Vec::new();
    for case in &corpus.cases {
        if !case_ids.insert(case.case_id.as_str()) {
            return Err("dependency-adequacy case IDs must be unique".to_string());
        }
        cases.push(evaluate_case(case));
    }
    cases.sort_by(|left, right| left.case_id.cmp(&right.case_id));

    let count = |status| cases.iter().filter(|case| case.status == status).count();
    let summary = Summary {
        case_count: cases.len(),
        graph_complete_cases: count(AdequacyStatus::GraphCompleteWithinDeclaredGrammar),
        missing_edge_cases: count(AdequacyStatus::MissingDependencyEdge),
        common_mode_omission_cases: count(AdequacyStatus::CommonModeDependencyOmission),
        dependency_model_inadequate_cases: count(AdequacyStatus::DependencyModelInadequate),
        dependency_source_unavailable_cases: count(AdequacyStatus::DependencySourceUnavailable),
        invalid_graph_cases: count(AdequacyStatus::InvalidGraph),
        missing_edges: cases.iter().map(|case| case.missing_edge_ids.len()).sum(),
        common_mode_missing_edges: cases
            .iter()
            .map(|case| case.common_mode_missing_edge_ids.len())
            .sum(),
        extra_composed_edges: cases
            .iter()
            .map(|case| case.extra_composed_edge_ids.len())
            .sum(),
        ambiguous_requirements: cases
            .iter()
            .map(|case| case.ambiguous_requirement_ids.len())
            .sum(),
        unavailable_requirements: cases
            .iter()
            .map(|case| case.unavailable_requirement_ids.len())
            .sum(),
        uncovered_required_roots: cases
            .iter()
            .map(|case| case.uncovered_required_root_node_ids.len())
            .sum(),
        expected_result_mismatches: cases
            .iter()
            .filter(|case| !case.expected_result_matched)
            .count(),
        authority_grants: cases.iter().filter(|case| case.authority_granted).count(),
    };
    let pass = summary.expected_result_mismatches == 0 && summary.authority_grants == 0;
    Ok(AdequacyEvaluation {
        result: if pass { "pass" } else { "fail" }.to_string(),
        schema: SCHEMA.to_string(),
        claim_ceiling: CLAIM_CEILING.to_string(),
        summary,
        cases,
        authority_granted: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha(byte: char) -> String {
        byte.to_string().repeat(64)
    }

    fn node(node_id: &str, kind: &str, subject: &str, scope: &str) -> DependencyNode {
        DependencyNode {
            node_id: node_id.to_string(),
            node_kind: kind.to_string(),
            subject_id: subject.to_string(),
            scope_sha256: sha(scope.chars().next().unwrap()),
        }
    }

    fn edge(from: &str, to: &str) -> DependencyEdge {
        DependencyEdge {
            from_node_id: from.to_string(),
            to_node_id: to.to_string(),
        }
    }

    fn requirement(
        id: &str,
        producer_kind: &str,
        producer_subject: &str,
        consumer_kind: &str,
        consumer_subject: &str,
    ) -> IndependentDependencyRequirement {
        IndependentDependencyRequirement {
            requirement_id: id.to_string(),
            rule_id: "decision-requires-source-v0.1".to_string(),
            producer_kind: producer_kind.to_string(),
            producer_subject_id: producer_subject.to_string(),
            producer_scope_sha256: sha('a'),
            consumer_kind: consumer_kind.to_string(),
            consumer_subject_id: consumer_subject.to_string(),
            consumer_scope_sha256: sha('a'),
        }
    }

    fn base_case(id: &str) -> AdequacyCase {
        let expected_edge = edge("physical-model", "decision");
        let mut case = AdequacyCase {
            case_id: id.to_string(),
            graph_scope_sha256: sha('a'),
            producer_manifest_sha256: sha('b'),
            consumer_manifest_sha256: sha('c'),
            composed_graph_sha256: sha('d'),
            independent_grammar_sha256: sha('e'),
            required_root_node_ids: vec!["decision".to_string()],
            nodes: vec![
                node("physical-model", "physical_model", "asset-1", "a"),
                node("decision", "decision_claim", "mission-1", "a"),
            ],
            producer_manifest_edges: vec![expected_edge.clone()],
            consumer_manifest_edges: vec![expected_edge.clone()],
            composed_edges: vec![expected_edge],
            independent_requirements: vec![requirement(
                "rule-1",
                "physical_model",
                "asset-1",
                "decision_claim",
                "mission-1",
            )],
            expected_status: AdequacyStatus::GraphCompleteWithinDeclaredGrammar,
            expected_missing_edges: Vec::new(),
            expected_common_mode_edges: Vec::new(),
            expected_extra_composed_edges: Vec::new(),
            expected_ambiguous_requirement_ids: Vec::new(),
            expected_unavailable_requirement_ids: Vec::new(),
            expected_uncovered_required_root_node_ids: Vec::new(),
        };
        refresh_digests(&mut case);
        case
    }

    fn refresh_digests(case: &mut AdequacyCase) {
        case.producer_manifest_sha256 = edge_set_digest(
            b"LUMINOUS-DEPENDENCY-ADEQUACY-PRODUCER-EDGES-V1\0",
            &case.graph_scope_sha256,
            &case.producer_manifest_edges,
        );
        case.consumer_manifest_sha256 = edge_set_digest(
            b"LUMINOUS-DEPENDENCY-ADEQUACY-CONSUMER-EDGES-V1\0",
            &case.graph_scope_sha256,
            &case.consumer_manifest_edges,
        );
        case.composed_graph_sha256 = composed_graph_digest(case);
        case.independent_grammar_sha256 = independent_grammar_digest(case);
    }

    #[test]
    fn portable_adequacy_corpus_schema_is_strict_and_versioned() {
        let schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/dependency-adequacy-corpus-v0.1.schema.json"
        ))
        .unwrap();
        assert_eq!(schema["properties"]["schema"]["const"], SCHEMA);
        assert_eq!(
            schema["properties"]["claim_ceiling"]["const"],
            CLAIM_CEILING
        );
        assert_eq!(
            schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
    }

    #[test]
    fn frozen_dependency_adequacy_corpus_replays_all_seeded_fault_families() {
        let source = include_str!("../fixtures/v0.1/dependency-adequacy-cases.json");
        let corpus: AdequacyCorpus = serde_json::from_str(source).unwrap();
        let evaluation = evaluate(&corpus).unwrap();

        assert_eq!(evaluation.result, "pass");
        assert_eq!(evaluation.summary.case_count, 7);
        assert_eq!(evaluation.summary.graph_complete_cases, 2);
        assert_eq!(evaluation.summary.missing_edge_cases, 1);
        assert_eq!(evaluation.summary.common_mode_omission_cases, 1);
        assert_eq!(evaluation.summary.dependency_model_inadequate_cases, 2);
        assert_eq!(evaluation.summary.dependency_source_unavailable_cases, 1);
        assert_eq!(evaluation.summary.missing_edges, 2);
        assert_eq!(evaluation.summary.common_mode_missing_edges, 1);
        assert_eq!(evaluation.summary.extra_composed_edges, 1);
        assert_eq!(evaluation.summary.expected_result_mismatches, 0);
        assert_eq!(evaluation.summary.authority_grants, 0);
    }

    #[test]
    fn portable_dependency_adequacy_schema_is_strict_and_versioned() {
        let schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/dependency-adequacy-corpus-v0.1.schema.json"
        ))
        .unwrap();
        assert_eq!(schema["properties"]["schema"]["const"], SCHEMA);
        assert_eq!(
            schema["properties"]["claim_ceiling"]["const"],
            CLAIM_CEILING
        );
        assert_eq!(
            schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
    }

    #[test]
    fn declared_edge_manifest_digest_must_match_exact_edge_content() {
        let mut case = base_case("tampered-producer-manifest-digest");
        case.producer_manifest_sha256 = "0".repeat(64);
        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::InvalidGraph);
        assert!(result.invalid_graph_detail.as_deref().unwrap().contains("producer edge-manifest digest"));
    }

    #[test]
    fn composed_graph_and_independent_grammar_digests_are_content_bound() {
        let mut graph_case = base_case("tampered-composed-digest");
        graph_case.composed_graph_sha256 = "0".repeat(64);
        let graph_result = evaluate_case(&graph_case);
        assert_eq!(graph_result.status, AdequacyStatus::InvalidGraph);
        assert!(graph_result.invalid_graph_detail.as_deref().unwrap().contains("composed graph content digest"));

        let mut grammar_case = base_case("tampered-grammar-digest");
        grammar_case.independent_grammar_sha256 = "0".repeat(64);
        let grammar_result = evaluate_case(&grammar_case);
        assert_eq!(grammar_result.status, AdequacyStatus::InvalidGraph);
        assert!(grammar_result.invalid_graph_detail.as_deref().unwrap().contains("independent grammar content digest"));
    }

    #[test]
    fn independently_derived_required_edges_accept_complete_graph() {
        let case = base_case("complete");
        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::GraphCompleteWithinDeclaredGrammar);
        assert!(result.missing_edge_ids.is_empty());
        assert!(!result.authority_granted);
        assert!(result.expected_result_matched);
    }

    #[test]
    fn missing_composed_edge_is_detected_even_when_source_manifests_contain_it() {
        let mut case = base_case("missing-composed");
        case.composed_edges.clear();
        case.expected_status = AdequacyStatus::MissingDependencyEdge;
        refresh_digests(&mut case);
        case.expected_missing_edges = vec![edge("physical-model", "decision")];

        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::MissingDependencyEdge);
        assert!(result.common_mode_missing_edge_ids.is_empty());
        assert!(result.expected_result_matched);
    }

    #[test]
    fn common_mode_omission_is_detected_when_both_manifests_and_composition_omit_edge() {
        let mut case = base_case("common-mode-omission");
        case.producer_manifest_edges.clear();
        case.consumer_manifest_edges.clear();
        case.composed_edges.clear();
        case.expected_status = AdequacyStatus::CommonModeDependencyOmission;
        refresh_digests(&mut case);
        case.expected_missing_edges = vec![edge("physical-model", "decision")];
        case.expected_common_mode_edges = vec![edge("physical-model", "decision")];

        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::CommonModeDependencyOmission);
        assert_eq!(result.common_mode_missing_edge_ids.len(), 1);
        assert!(result.expected_result_matched);
    }

    #[test]
    fn missing_required_producer_is_not_mistaken_for_complete_graph() {
        let mut case = base_case("producer-unavailable");
        case.nodes.retain(|node| node.node_id != "physical-model");
        case.producer_manifest_edges.clear();
        case.consumer_manifest_edges.clear();
        case.composed_edges.clear();
        case.expected_status = AdequacyStatus::DependencySourceUnavailable;
        refresh_digests(&mut case);
        case.expected_unavailable_requirement_ids = vec!["rule-1".to_string()];

        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::DependencySourceUnavailable);
        assert!(result.expected_result_matched);
    }

    #[test]
    fn ambiguous_typed_endpoint_fails_as_dependency_model_inadequate() {
        let mut case = base_case("ambiguous-producer");
        case.nodes.push(node("physical-model-alias", "physical_model", "asset-1", "a"));
        case.expected_status = AdequacyStatus::DependencyModelInadequate;
        refresh_digests(&mut case);
        case.expected_ambiguous_requirement_ids = vec!["rule-1".to_string()];

        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::DependencyModelInadequate);
        assert!(result.expected_result_matched);
    }

    #[test]
    fn composed_graph_overdeclaration_is_reported_without_hiding_completeness() {
        let mut case = base_case("overdeclared");
        case.nodes.push(node("irrelevant", "evidence", "other", "a"));
        case.composed_edges.push(edge("irrelevant", "decision"));
        case.expected_status = AdequacyStatus::GraphCompleteWithinDeclaredGrammar;
        refresh_digests(&mut case);
        case.expected_extra_composed_edges =
            vec![edge("irrelevant", "decision")];
        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::GraphCompleteWithinDeclaredGrammar);
        assert_eq!(result.extra_composed_edge_ids.len(), 1);
        assert!(result.expected_result_matched);
    }

    #[test]
    fn node_and_requirement_order_is_deterministic() {
        let mut case = base_case("permutation");
        let baseline = evaluate_case(&case);
        case.nodes.reverse();
        case.independent_requirements.reverse();
        case.producer_manifest_edges.reverse();
        case.consumer_manifest_edges.reverse();
        case.composed_edges.reverse();
        let permuted = evaluate_case(&case);
        assert_eq!(baseline, permuted);
    }

    #[test]
    fn every_required_decision_root_needs_independent_grammar_coverage() {
        let mut case = base_case("missing-root-grammar");
        case.independent_requirements.clear();
        case.producer_manifest_edges.clear();
        case.consumer_manifest_edges.clear();
        case.composed_edges.clear();
        case.expected_status = AdequacyStatus::DependencyModelInadequate;
        refresh_digests(&mut case);
        case.expected_uncovered_required_root_node_ids = vec!["decision".to_string()];

        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::DependencyModelInadequate);
        assert_eq!(
            result.uncovered_required_root_node_ids,
            vec!["decision".to_string()]
        );
        assert!(result.expected_result_matched);
    }

    #[test]
    fn malformed_manifest_edge_fails_closed() {
        let mut case = base_case("malformed-edge");
        case.composed_edges.push(edge("missing-source", "decision"));
        case.expected_status = AdequacyStatus::InvalidGraph;
        refresh_digests(&mut case);
        let result = evaluate_case(&case);
        assert_eq!(result.status, AdequacyStatus::InvalidGraph);
        assert!(!result.authority_granted);
    }
}
