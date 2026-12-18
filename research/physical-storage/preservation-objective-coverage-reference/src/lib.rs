//! Property-specific preservation capability projection.
//!
//! Consumes an owner-produced transitive dependency projection. Does not own
//! dependency graph semantics, graph traversal, common-cause analysis, cut sets,
//! reader qualification, evidence authentication, or remediation execution.

use std::collections::{BTreeMap, BTreeSet};

const OWNER: &str = "mycelix.lex-net-030";
const ADAPTER: &str = "mycelix.assure-dependency-projection-001/v0.1-proposed";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Status {
    Pass,
    Fail,
    Incomplete,
    NotEvaluated,
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ClaimDomain {
    SemanticPreservation,
    AuthenticityProvenance,
    FormatConformance,
    OperationalClosure,
    Accessibility,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Completeness {
    Complete,
    Partial,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyEffect {
    ClaimCritical,
    EvidentiaryLineage,
    Optional,
    RedundantOrFallback,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Currentness {
    Current,
    Stale,
    Revoked,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyState {
    Available,
    Lost,
    Stale,
    Unknown,
    NotEvaluated,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathMode {
    AllRequired,
    OwnerQualifiedAlternatives,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathQualification {
    Qualified,
    Disqualified,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LossDisposition {
    Fail,
    Incomplete,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScenarioState {
    Evaluated,
    NotEvaluated,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvidenceRef {
    pub id: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnerProjection {
    pub owner_id: String,
    pub adapter_contract_id: String,
    pub projection_id: String,
    pub projection_sha256: String,
    pub graph_snapshot_id: String,
    pub graph_snapshot_sha256: String,
    pub claim_id: String,
    pub profile_id: String,
    pub profile_sha256: String,
    pub object_id: String,
    pub object_sha256: String,
    pub as_of_unix: u64,
    pub closure_status: Completeness,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dependency {
    pub id: String,
    pub dimension: String,
    pub identity_sha256: String,
    pub effect: DependencyEffect,
    pub currentness: Currentness,
    pub source_evidence: EvidenceRef,
    pub closure_witnesses: Vec<EvidenceRef>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QualifiedAlternatives {
    pub assessment_id: String,
    pub assessment_sha256: String,
    pub status: Status,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Path {
    pub id: String,
    pub dependency_ids: Vec<String>,
    pub qualification: PathQualification,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Obligation {
    pub id: String,
    pub claim_domain: ClaimDomain,
    pub method_id: String,
    pub method_status: Status,
    pub dependency_completeness: Completeness,
    pub on_loss: LossDisposition,
    pub path_mode: PathMode,
    pub paths: Vec<Path>,
    pub alternatives: Option<QualifiedAlternatives>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Property {
    pub id: String,
    pub requirement_id: String,
    pub significance_rationale: String,
    pub required_domains: Vec<ClaimDomain>,
    pub obligations: Vec<Obligation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencyObservation {
    pub dependency_id: String,
    pub state: DependencyState,
    pub evidence: EvidenceRef,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObligationObservation {
    pub obligation_id: String,
    pub status: Status,
    pub evidence: EvidenceRef,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scenario {
    pub catalog_id: String,
    pub catalog_sha256: String,
    pub id: String,
    pub sha256: String,
    pub state: ScenarioState,
    pub dependencies: Vec<DependencyObservation>,
    pub obligations: Vec<ObligationObservation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub profile_id: String,
    pub profile_sha256: String,
    pub object_id: String,
    pub object_sha256: String,
    pub owner_projection: OwnerProjection,
    pub dependencies: Vec<Dependency>,
    pub properties: Vec<Property>,
    pub scenario: Scenario,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObligationResult {
    pub obligation_id: String,
    pub verification_method_id: String,
    pub method_status: Status,
    pub dependency_completeness: Completeness,
    pub on_loss: LossDisposition,
    pub path_mode: PathMode,
    pub status: Status,
    pub blockers: Vec<String>,
    pub unknowns: Vec<String>,
    pub viable_paths: Vec<String>,
    pub evidence: Vec<EvidenceRef>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimResult {
    pub domain: ClaimDomain,
    pub status: Status,
    pub obligations: Vec<ObligationResult>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PropertyResult {
    pub property_id: String,
    pub requirement_id: String,
    pub significance_rationale: String,
    pub claims: Vec<ClaimResult>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimSummary {
    pub property_id: String,
    pub domain: ClaimDomain,
    pub status: Status,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencyReference {
    pub id: String,
    pub dimension: String,
    pub identity_sha256: String,
    pub effect: DependencyEffect,
    pub currentness: Currentness,
    pub source_evidence: EvidenceRef,
    pub closure_witnesses: Vec<EvidenceRef>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub profile_id: String,
    pub profile_sha256: String,
    pub object_id: String,
    pub object_sha256: String,
    pub projection_owner: String,
    pub adapter_contract_id: String,
    pub projection_id: String,
    pub projection_sha256: String,
    pub graph_snapshot_id: String,
    pub graph_snapshot_sha256: String,
    pub projection_closure_status: Completeness,
    pub scenario_catalog_id: String,
    pub scenario_catalog_sha256: String,
    pub scenario_id: String,
    pub scenario_sha256: String,
    /// Canonical owner-projected dependency identities and their source/path witnesses.
    pub dependencies: Vec<DependencyReference>,
    pub scenario_dependency_observations: Vec<DependencyObservation>,
    pub scenario_obligation_observations: Vec<ObligationObservation>,
    pub properties: Vec<PropertyResult>,
    /// A vector of property/claim results, not a global trust or resilience score.
    pub claim_summary: Vec<ClaimSummary>,
    pub remediation_authorized: bool,
    pub source_retention_required: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidId,
    InvalidDigest,
    WrongOwner,
    WrongAdapter,
    BindingMismatch,
    EmptyDependencies,
    DuplicateDependencyId,
    DuplicateCanonicalIdentity,
    InvalidEvidenceRef,
    MissingClosureWitness,
    EmptyProperties,
    DuplicateProperty,
    MissingClaimDomain,
    DuplicateClaimDomain,
    DuplicateObligation,
    InvalidPath,
    DuplicatePath,
    DuplicatePathDependency,
    UnknownDependency,
    DuplicateDependencyObservation,
    DuplicateObligationObservation,
    UnknownScenarioDependency,
    UnknownScenarioObligation,
    ObservationsOnUnrunScenario,
}

fn valid_id(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 160
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-' | b'/'))
}
fn valid_digest(v: &str) -> bool {
    v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit())
}
fn validate_ref(r: &EvidenceRef) -> Result<(), Error> {
    if !valid_id(&r.id) {
        return Err(Error::InvalidEvidenceRef);
    }
    if !valid_digest(&r.sha256) {
        return Err(Error::InvalidDigest);
    }
    Ok(())
}
fn aggregate(values: &[Status]) -> Status {
    if values.contains(&Status::Fail) {
        Status::Fail
    } else if !values.is_empty() && values.iter().all(|x| *x == Status::NotEvaluated) {
        Status::NotEvaluated
    } else if !values.is_empty() && values.iter().all(|x| *x == Status::Pass) {
        Status::Pass
    } else {
        Status::Incomplete
    }
}
fn loss_status(loss: LossDisposition) -> Status {
    match loss {
        LossDisposition::Fail => Status::Fail,
        LossDisposition::Incomplete => Status::Incomplete,
    }
}

fn validate(request: &Request) -> Result<(), Error> {
    for id in [
        &request.profile_id,
        &request.object_id,
        &request.owner_projection.projection_id,
        &request.owner_projection.graph_snapshot_id,
        &request.owner_projection.claim_id,
        &request.scenario.catalog_id,
        &request.scenario.id,
    ] {
        if !valid_id(id) {
            return Err(Error::InvalidId);
        }
    }
    for hash in [
        &request.profile_sha256,
        &request.object_sha256,
        &request.owner_projection.projection_sha256,
        &request.owner_projection.graph_snapshot_sha256,
        &request.owner_projection.profile_sha256,
        &request.owner_projection.object_sha256,
        &request.scenario.catalog_sha256,
        &request.scenario.sha256,
    ] {
        if !valid_digest(hash) {
            return Err(Error::InvalidDigest);
        }
    }
    if request.owner_projection.owner_id != OWNER {
        return Err(Error::WrongOwner);
    }
    if request.owner_projection.adapter_contract_id != ADAPTER {
        return Err(Error::WrongAdapter);
    }
    if request.owner_projection.profile_id != request.profile_id
        || request.owner_projection.profile_sha256 != request.profile_sha256
        || request.owner_projection.object_id != request.object_id
        || request.owner_projection.object_sha256 != request.object_sha256
    {
        return Err(Error::BindingMismatch);
    }
    if request.dependencies.is_empty() {
        return Err(Error::EmptyDependencies);
    }

    let mut dependency_ids = BTreeSet::new();
    let mut canonical = BTreeSet::new();
    for dep in &request.dependencies {
        if !valid_id(&dep.id) || !valid_id(&dep.dimension) || !valid_digest(&dep.identity_sha256) {
            return Err(Error::InvalidId);
        }
        if !dependency_ids.insert(dep.id.as_str()) {
            return Err(Error::DuplicateDependencyId);
        }
        if !canonical.insert((dep.dimension.as_str(), dep.identity_sha256.as_str())) {
            return Err(Error::DuplicateCanonicalIdentity);
        }
        validate_ref(&dep.source_evidence)?;
        if dep.closure_witnesses.is_empty() {
            return Err(Error::MissingClosureWitness);
        }
        for witness in &dep.closure_witnesses {
            validate_ref(witness)?;
        }
    }

    if request.properties.is_empty() {
        return Err(Error::EmptyProperties);
    }
    let mut property_ids = BTreeSet::new();
    let mut obligation_ids = BTreeSet::new();
    let mut path_ids = BTreeSet::new();
    for property in &request.properties {
        if !valid_id(&property.id)
            || !valid_id(&property.requirement_id)
            || property.significance_rationale.trim().is_empty()
        {
            return Err(Error::InvalidId);
        }
        if !property_ids.insert(property.id.as_str()) {
            return Err(Error::DuplicateProperty);
        }
        if property.required_domains.is_empty() {
            return Err(Error::MissingClaimDomain);
        }
        let mut required = BTreeSet::new();
        for domain in &property.required_domains {
            if !required.insert(*domain) {
                return Err(Error::DuplicateClaimDomain);
            }
        }
        let mut observed = BTreeSet::new();
        for obligation in &property.obligations {
            if !valid_id(&obligation.id) || !valid_id(&obligation.method_id) {
                return Err(Error::InvalidId);
            }
            if !obligation_ids.insert(obligation.id.as_str()) {
                return Err(Error::DuplicateObligation);
            }
            observed.insert(obligation.claim_domain);
            match obligation.path_mode {
                PathMode::AllRequired => {
                    if obligation.paths.len() != 1
                        || obligation.alternatives.is_some()
                        || obligation.paths[0].qualification != PathQualification::Qualified
                    {
                        return Err(Error::InvalidPath);
                    }
                }
                PathMode::OwnerQualifiedAlternatives => {
                    if obligation.paths.len() < 2 || obligation.alternatives.is_none() {
                        return Err(Error::InvalidPath);
                    }
                    let a = obligation.alternatives.as_ref().unwrap();
                    if !valid_id(&a.assessment_id) {
                        return Err(Error::InvalidId);
                    }
                    if !valid_digest(&a.assessment_sha256) {
                        return Err(Error::InvalidDigest);
                    }
                }
            }
            for path in &obligation.paths {
                if !valid_id(&path.id) {
                    return Err(Error::InvalidId);
                }
                if !path_ids.insert(path.id.as_str()) {
                    return Err(Error::DuplicatePath);
                }
                if path.dependency_ids.is_empty() {
                    return Err(Error::InvalidPath);
                }
                let mut seen = BTreeSet::new();
                for dep_id in &path.dependency_ids {
                    if !seen.insert(dep_id.as_str()) {
                        return Err(Error::DuplicatePathDependency);
                    }
                    if !dependency_ids.contains(dep_id.as_str()) {
                        return Err(Error::UnknownDependency);
                    }
                }
            }
        }
        if required != observed {
            return Err(Error::MissingClaimDomain);
        }
    }

    let mut dependency_observations = BTreeSet::new();
    for observation in &request.scenario.dependencies {
        if !dependency_observations.insert(observation.dependency_id.as_str()) {
            return Err(Error::DuplicateDependencyObservation);
        }
        if !dependency_ids.contains(observation.dependency_id.as_str()) {
            return Err(Error::UnknownScenarioDependency);
        }
        validate_ref(&observation.evidence)?;
    }
    let mut obligation_observations = BTreeSet::new();
    for observation in &request.scenario.obligations {
        if !obligation_observations.insert(observation.obligation_id.as_str()) {
            return Err(Error::DuplicateObligationObservation);
        }
        if !obligation_ids.contains(observation.obligation_id.as_str()) {
            return Err(Error::UnknownScenarioObligation);
        }
        validate_ref(&observation.evidence)?;
    }
    if request.scenario.state == ScenarioState::NotEvaluated
        && (!request.scenario.dependencies.is_empty() || !request.scenario.obligations.is_empty())
    {
        return Err(Error::ObservationsOnUnrunScenario);
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PathResult {
    status: Status,
    blockers: Vec<String>,
    unknowns: Vec<String>,
    viable: Vec<String>,
}

fn evaluate_one_path(
    path: &Path,
    obligation: &Obligation,
    deps: &BTreeMap<&str, &Dependency>,
    observations: &BTreeMap<&str, &DependencyObservation>,
    allow_owner_effects: bool,
) -> PathResult {
    let mut blockers = BTreeSet::new();
    let mut unknowns = BTreeSet::new();
    let mut statuses = Vec::new();
    for id in &path.dependency_ids {
        let dep = deps[id.as_str()];
        if !allow_owner_effects
            && matches!(
                dep.effect,
                DependencyEffect::Optional | DependencyEffect::RedundantOrFallback
            )
        {
            unknowns.insert(id.clone());
            statuses.push(Status::Incomplete);
            continue;
        }
        if dep.currentness == Currentness::Revoked {
            blockers.insert(id.clone());
            statuses.push(loss_status(obligation.on_loss));
            continue;
        }
        if matches!(dep.currentness, Currentness::Stale | Currentness::Unknown) {
            unknowns.insert(id.clone());
            statuses.push(Status::Incomplete);
            continue;
        }
        match observations.get(id.as_str()) {
            None => {
                unknowns.insert(id.clone());
                statuses.push(Status::Incomplete);
            }
            Some(observation) => match observation.state {
                DependencyState::Available => statuses.push(Status::Pass),
                DependencyState::Lost => {
                    blockers.insert(id.clone());
                    statuses.push(loss_status(obligation.on_loss));
                }
                DependencyState::Stale
                | DependencyState::Unknown
                | DependencyState::NotEvaluated => {
                    unknowns.insert(id.clone());
                    statuses.push(Status::Incomplete);
                }
            },
        }
    }
    let status = aggregate(&statuses);
    PathResult {
        status,
        blockers: blockers.into_iter().collect(),
        unknowns: unknowns.into_iter().collect(),
        viable: if status == Status::Pass {
            vec![path.id.clone()]
        } else {
            Vec::new()
        },
    }
}

fn evaluate_paths(
    obligation: &Obligation,
    deps: &BTreeMap<&str, &Dependency>,
    observations: &BTreeMap<&str, &DependencyObservation>,
) -> PathResult {
    if obligation.path_mode == PathMode::AllRequired {
        return evaluate_one_path(&obligation.paths[0], obligation, deps, observations, false);
    }
    let assessment = obligation.alternatives.as_ref().unwrap();
    if assessment.status != Status::Pass {
        return PathResult {
            status: assessment.status,
            blockers: Vec::new(),
            unknowns: if assessment.status == Status::Incomplete {
                vec![assessment.assessment_id.clone()]
            } else {
                Vec::new()
            },
            viable: Vec::new(),
        };
    }
    let mut statuses = Vec::new();
    let mut blockers = BTreeSet::new();
    let mut unknowns = BTreeSet::new();
    let mut viable = BTreeSet::new();
    for path in &obligation.paths {
        match path.qualification {
            PathQualification::Disqualified => {}
            PathQualification::Unknown => {
                unknowns.insert(path.id.clone());
                statuses.push(Status::Incomplete);
            }
            PathQualification::Qualified => {
                let result = evaluate_one_path(path, obligation, deps, observations, true);
                statuses.push(result.status);
                blockers.extend(result.blockers);
                unknowns.extend(result.unknowns);
                if result.status == Status::Pass {
                    viable.insert(path.id.clone());
                }
            }
        }
    }
    let status = if !viable.is_empty() {
        Status::Pass
    } else if statuses.contains(&Status::Incomplete) {
        // An unresolved candidate path means the OR-set has not been ruled
        // out, even when another candidate is known to fail.
        Status::Incomplete
    } else if statuses.is_empty() {
        // Every path was explicitly disqualified.
        Status::Fail
    } else {
        aggregate(&statuses)
    };
    PathResult {
        status,
        blockers: blockers.into_iter().collect(),
        unknowns: unknowns.into_iter().collect(),
        viable: viable.into_iter().collect(),
    }
}

fn evaluate_obligation(
    obligation: &Obligation,
    deps: &BTreeMap<&str, &Dependency>,
    dep_observations: &BTreeMap<&str, &DependencyObservation>,
    obligation_observations: &BTreeMap<&str, &ObligationObservation>,
) -> ObligationResult {
    let mut path = evaluate_paths(obligation, deps, dep_observations);
    if obligation.dependency_completeness != Completeness::Complete {
        path.unknowns.push("property-dependency-closure".into());
        path.unknowns.sort();
        path.unknowns.dedup();
        if path.status == Status::Pass {
            path.status = Status::Incomplete;
            path.viable.clear();
        }
    }
    let scenario_status = obligation_observations
        .get(obligation.id.as_str())
        .map(|item| item.status)
        .unwrap_or(Status::Incomplete);
    let status = if scenario_status == Status::NotEvaluated {
        Status::NotEvaluated
    } else {
        aggregate(&[path.status, obligation.method_status, scenario_status])
    };
    let mut evidence = Vec::new();
    if let Some(item) = obligation_observations.get(obligation.id.as_str()) {
        evidence.push(item.evidence.clone());
    }
    if let Some(assessment) = &obligation.alternatives {
        evidence.push(EvidenceRef {
            id: assessment.assessment_id.clone(),
            sha256: assessment.assessment_sha256.clone(),
        });
    }
    for path in &obligation.paths {
        for dependency_id in &path.dependency_ids {
            if let Some(dependency) = deps.get(dependency_id.as_str()) {
                evidence.push(dependency.source_evidence.clone());
                evidence.extend(dependency.closure_witnesses.iter().cloned());
                if let Some(observation) = dep_observations.get(dependency_id.as_str()) {
                    evidence.push(observation.evidence.clone());
                }
            }
        }
    }
    evidence.sort_by(|a, b| a.id.cmp(&b.id));
    evidence.dedup_by(|left, right| left.id == right.id && left.sha256 == right.sha256);
    ObligationResult {
        obligation_id: obligation.id.clone(),
        verification_method_id: obligation.method_id.clone(),
        method_status: obligation.method_status,
        dependency_completeness: obligation.dependency_completeness,
        on_loss: obligation.on_loss,
        path_mode: obligation.path_mode,
        status,
        blockers: path.blockers,
        unknowns: path.unknowns,
        viable_paths: path.viable,
        evidence,
    }
}

pub fn evaluate(request: &Request) -> Result<Receipt, Error> {
    validate(request)?;
    let deps: BTreeMap<&str, &Dependency> = request
        .dependencies
        .iter()
        .map(|d| (d.id.as_str(), d))
        .collect();
    let dep_observations: BTreeMap<&str, &DependencyObservation> = request
        .scenario
        .dependencies
        .iter()
        .map(|d| (d.dependency_id.as_str(), d))
        .collect();
    let obligation_observations: BTreeMap<&str, &ObligationObservation> = request
        .scenario
        .obligations
        .iter()
        .map(|o| (o.obligation_id.as_str(), o))
        .collect();

    let mut properties = request.properties.clone();
    properties.sort_by(|a, b| a.id.cmp(&b.id));
    let mut property_results = Vec::new();
    let mut claim_summary = Vec::new();

    for property in &properties {
        let mut domains = property.required_domains.clone();
        domains.sort();
        let mut claims = Vec::new();
        for domain in domains {
            let mut obligations: Vec<&Obligation> = property
                .obligations
                .iter()
                .filter(|o| o.claim_domain == domain)
                .collect();
            obligations.sort_by(|a, b| a.id.cmp(&b.id));
            let results: Vec<ObligationResult> = if request.scenario.state
                == ScenarioState::NotEvaluated
            {
                obligations
                    .iter()
                    .map(|o| ObligationResult {
                        obligation_id: o.id.clone(),
                        verification_method_id: o.method_id.clone(),
                        method_status: o.method_status,
                        dependency_completeness: o.dependency_completeness,
                        on_loss: o.on_loss,
                        path_mode: o.path_mode,
                        status: Status::NotEvaluated,
                        blockers: Vec::new(),
                        unknowns: Vec::new(),
                        viable_paths: Vec::new(),
                        evidence: o
                            .alternatives
                            .iter()
                            .map(|a| EvidenceRef {
                                id: a.assessment_id.clone(),
                                sha256: a.assessment_sha256.clone(),
                            })
                            .collect(),
                    })
                    .collect()
            } else {
                obligations
                    .iter()
                    .map(|o| {
                        evaluate_obligation(o, &deps, &dep_observations, &obligation_observations)
                    })
                    .collect()
            };
            let status = aggregate(&results.iter().map(|r| r.status).collect::<Vec<_>>());
            claim_summary.push(ClaimSummary {
                property_id: property.id.clone(),
                domain,
                status,
            });
            claims.push(ClaimResult {
                domain,
                status,
                obligations: results,
            });
        }
        property_results.push(PropertyResult {
            property_id: property.id.clone(),
            requirement_id: property.requirement_id.clone(),
            significance_rationale: property.significance_rationale.clone(),
            claims,
        });
    }
    claim_summary.sort_by(|a, b| {
        (a.property_id.as_str(), a.domain).cmp(&(b.property_id.as_str(), b.domain))
    });

    let mut dependency_references: Vec<DependencyReference> = request
        .dependencies
        .iter()
        .map(|dependency| DependencyReference {
            id: dependency.id.clone(),
            dimension: dependency.dimension.clone(),
            identity_sha256: dependency.identity_sha256.clone(),
            effect: dependency.effect,
            currentness: dependency.currentness,
            source_evidence: dependency.source_evidence.clone(),
            closure_witnesses: dependency.closure_witnesses.clone(),
        })
        .collect();
    dependency_references.sort_by(|left, right| left.id.cmp(&right.id));
    let mut scenario_dependency_observations = request.scenario.dependencies.clone();
    scenario_dependency_observations
        .sort_by(|left, right| left.dependency_id.cmp(&right.dependency_id));
    let mut scenario_obligation_observations = request.scenario.obligations.clone();
    scenario_obligation_observations
        .sort_by(|left, right| left.obligation_id.cmp(&right.obligation_id));

    Ok(Receipt {
        profile_id: request.profile_id.clone(),
        profile_sha256: request.profile_sha256.clone(),
        object_id: request.object_id.clone(),
        object_sha256: request.object_sha256.clone(),
        projection_owner: request.owner_projection.owner_id.clone(),
        adapter_contract_id: request.owner_projection.adapter_contract_id.clone(),
        projection_id: request.owner_projection.projection_id.clone(),
        projection_sha256: request.owner_projection.projection_sha256.clone(),
        graph_snapshot_id: request.owner_projection.graph_snapshot_id.clone(),
        graph_snapshot_sha256: request.owner_projection.graph_snapshot_sha256.clone(),
        projection_closure_status: request.owner_projection.closure_status,
        scenario_catalog_id: request.scenario.catalog_id.clone(),
        scenario_catalog_sha256: request.scenario.catalog_sha256.clone(),
        scenario_id: request.scenario.id.clone(),
        scenario_sha256: request.scenario.sha256.clone(),
        dependencies: dependency_references,
        scenario_dependency_observations,
        scenario_obligation_observations,
        properties: property_results,
        claim_summary,
        remediation_authorized: false,
        source_retention_required: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn digest(c: char) -> String {
        std::iter::repeat_n(c, 64).collect()
    }
    fn evidence(id: &str, c: char) -> EvidenceRef {
        EvidenceRef {
            id: id.into(),
            sha256: digest(c),
        }
    }
    fn dep(id: &str, dim: &str, identity: char, effect: DependencyEffect) -> Dependency {
        Dependency {
            id: id.into(),
            dimension: dim.into(),
            identity_sha256: digest(identity),
            effect,
            currentness: Currentness::Current,
            source_evidence: evidence(&format!("src-{id}"), 'a'),
            closure_witnesses: vec![evidence(&format!("witness-{id}"), 'b')],
        }
    }
    fn obligation(
        id: &str,
        domain: ClaimDomain,
        deps: &[&str],
        loss: LossDisposition,
    ) -> Obligation {
        Obligation {
            id: id.into(),
            claim_domain: domain,
            method_id: format!("method-{id}"),
            method_status: Status::Pass,
            dependency_completeness: Completeness::Complete,
            on_loss: loss,
            path_mode: PathMode::AllRequired,
            paths: vec![Path {
                id: format!("path-{id}"),
                dependency_ids: deps.iter().map(|s| (*s).into()).collect(),
                qualification: PathQualification::Qualified,
            }],
            alternatives: None,
        }
    }
    fn prop(id: &str, domain: ClaimDomain, obligations: Vec<Obligation>) -> Property {
        Property {
            id: id.into(),
            requirement_id: format!("REQ-{id}"),
            significance_rationale: format!("The community requires {id}."),
            required_domains: vec![domain],
            obligations,
        }
    }
    fn base() -> Request {
        let dependencies = vec![
            dep("reader-a", "reader", '1', DependencyEffect::ClaimCritical),
            dep("reader-b", "reader", '2', DependencyEffect::ClaimCritical),
            dep(
                "shared-library",
                "runtime",
                '3',
                DependencyEffect::ClaimCritical,
            ),
            dep(
                "font",
                "representation_information",
                '4',
                DependencyEffect::ClaimCritical,
            ),
            dep(
                "text-parser",
                "runtime",
                '5',
                DependencyEffect::ClaimCritical,
            ),
            dep(
                "trust-root",
                "trust_root",
                '6',
                DependencyEffect::EvidentiaryLineage,
            ),
            dep(
                "schema",
                "representation_information",
                '7',
                DependencyEffect::ClaimCritical,
            ),
            dep(
                "human-reviewer",
                "operator",
                '8',
                DependencyEffect::ClaimCritical,
            ),
            dep(
                "color-plugin",
                "runtime",
                '9',
                DependencyEffect::ClaimCritical,
            ),
        ];
        let properties = vec![
            Property {
                id: "layout".into(),
                requirement_id: "REQ-LAYOUT".into(),
                significance_rationale: "Table and annotation layout matters.".into(),
                required_domains: vec![ClaimDomain::SemanticPreservation],
                obligations: vec![
                    obligation(
                        "layout-a",
                        ClaimDomain::SemanticPreservation,
                        &["reader-a", "shared-library", "font"],
                        LossDisposition::Incomplete,
                    ),
                    obligation(
                        "layout-b",
                        ClaimDomain::SemanticPreservation,
                        &["reader-b", "shared-library", "font"],
                        LossDisposition::Incomplete,
                    ),
                ],
            },
            Property {
                id: "text".into(),
                requirement_id: "REQ-TEXT".into(),
                significance_rationale: "Normalized text must remain recoverable.".into(),
                required_domains: vec![
                    ClaimDomain::SemanticPreservation,
                    ClaimDomain::AuthenticityProvenance,
                ],
                obligations: vec![
                    obligation(
                        "text-a",
                        ClaimDomain::SemanticPreservation,
                        &["reader-a", "shared-library", "text-parser"],
                        LossDisposition::Incomplete,
                    ),
                    obligation(
                        "text-b",
                        ClaimDomain::SemanticPreservation,
                        &["reader-b", "shared-library", "text-parser"],
                        LossDisposition::Incomplete,
                    ),
                    obligation(
                        "auth",
                        ClaimDomain::AuthenticityProvenance,
                        &["trust-root"],
                        LossDisposition::Incomplete,
                    ),
                ],
            },
        ];
        let dependencies_observed = dependencies
            .iter()
            .map(|d| DependencyObservation {
                dependency_id: d.id.clone(),
                state: DependencyState::Available,
                evidence: evidence(&format!("scenario-{}", d.id), 'c'),
            })
            .collect();
        let obligations_observed = properties
            .iter()
            .flat_map(|p| &p.obligations)
            .map(|o| ObligationObservation {
                obligation_id: o.id.clone(),
                status: Status::Pass,
                evidence: evidence(&format!("obs-{}", o.id), 'd'),
            })
            .collect();
        Request {
            profile_id: "pdf-records-v0.1".into(),
            profile_sha256: digest('e'),
            object_id: "document-0001".into(),
            object_sha256: digest('f'),
            owner_projection: OwnerProjection {
                owner_id: OWNER.into(),
                adapter_contract_id: ADAPTER.into(),
                projection_id: "projection-1".into(),
                projection_sha256: digest('1'),
                graph_snapshot_id: "graph-snapshot-1".into(),
                graph_snapshot_sha256: digest('2'),
                claim_id: "claim-1".into(),
                profile_id: "pdf-records-v0.1".into(),
                profile_sha256: digest('e'),
                object_id: "document-0001".into(),
                object_sha256: digest('f'),
                as_of_unix: 1_797_000_000,
                closure_status: Completeness::Complete,
            },
            dependencies,
            properties,
            scenario: Scenario {
                catalog_id: "loss-catalog-v0.1".into(),
                catalog_sha256: digest('3'),
                id: "all-available".into(),
                sha256: digest('4'),
                state: ScenarioState::Evaluated,
                dependencies: dependencies_observed,
                obligations: obligations_observed,
            },
        }
    }
    fn status(r: &Receipt, p: &str, d: ClaimDomain) -> Status {
        r.claim_summary
            .iter()
            .find(|s| s.property_id == p && s.domain == d)
            .unwrap()
            .status
    }
    fn set_dep(r: &mut Request, id: &str, state: DependencyState) {
        r.scenario
            .dependencies
            .iter_mut()
            .find(|d| d.dependency_id == id)
            .unwrap()
            .state = state;
    }

    #[test]
    fn healthy_projection_passes_separate_claims() {
        let r = evaluate(&base()).unwrap();
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Pass
        );
        assert_eq!(
            status(&r, "text", ClaimDomain::SemanticPreservation),
            Status::Pass
        );
        assert_eq!(
            status(&r, "text", ClaimDomain::AuthenticityProvenance),
            Status::Pass
        );
        assert!(!r.remediation_authorized && r.source_retention_required);
    }
    #[test]
    fn font_loss_affects_layout_but_not_text() {
        let mut q = base();
        set_dep(&mut q, "font", DependencyState::Lost);
        q.properties[0]
            .obligations
            .iter_mut()
            .for_each(|o| o.on_loss = LossDisposition::Fail);
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Fail
        );
        assert_eq!(
            status(&r, "text", ClaimDomain::SemanticPreservation),
            Status::Pass
        );
    }
    #[test]
    fn one_lost_reader_is_incomplete_not_pass() {
        let mut q = base();
        set_dep(&mut q, "reader-a", DependencyState::Lost);
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Incomplete
        );
        assert_eq!(
            status(&r, "text", ClaimDomain::SemanticPreservation),
            Status::Incomplete
        );
    }
    #[test]
    fn common_library_loss_impacts_only_declared_consumers() {
        let mut q = base();
        set_dep(&mut q, "shared-library", DependencyState::Lost);
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Incomplete
        );
        assert_eq!(
            status(&r, "text", ClaimDomain::SemanticPreservation),
            Status::Incomplete
        );
        let layout = r
            .properties
            .iter()
            .find(|p| p.property_id == "layout")
            .unwrap();
        assert!(
            layout.claims[0]
                .obligations
                .iter()
                .all(|o| o.blockers.contains(&"shared-library".into()))
        );
    }
    #[test]
    fn private_plugin_loss_is_property_specific() {
        let mut q = base();
        q.properties.push(prop(
            "color-accuracy",
            ClaimDomain::SemanticPreservation,
            vec![obligation(
                "color-reader",
                ClaimDomain::SemanticPreservation,
                &["color-plugin"],
                LossDisposition::Fail,
            )],
        ));
        q.scenario.obligations.push(ObligationObservation {
            obligation_id: "color-reader".into(),
            status: Status::Pass,
            evidence: evidence("color-obs", 'd'),
        });
        set_dep(&mut q, "color-plugin", DependencyState::Lost);
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "color-accuracy", ClaimDomain::SemanticPreservation),
            Status::Fail
        );
        assert_eq!(
            status(&r, "text", ClaimDomain::SemanticPreservation),
            Status::Pass
        );
    }
    #[test]
    fn schema_loss_fails_structured_units_only() {
        let mut q = base();
        q.properties.push(prop(
            "table-units",
            ClaimDomain::SemanticPreservation,
            vec![obligation(
                "units-reader",
                ClaimDomain::SemanticPreservation,
                &["schema"],
                LossDisposition::Fail,
            )],
        ));
        q.scenario.obligations.push(ObligationObservation {
            obligation_id: "units-reader".into(),
            status: Status::Pass,
            evidence: evidence("units-obs", 'd'),
        });
        set_dep(&mut q, "schema", DependencyState::Lost);
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "table-units", ClaimDomain::SemanticPreservation),
            Status::Fail
        );
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Pass
        );
    }
    #[test]
    fn trust_root_loss_does_not_conflate_authenticity_with_semantics() {
        let mut q = base();
        set_dep(&mut q, "trust-root", DependencyState::Lost);
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "text", ClaimDomain::SemanticPreservation),
            Status::Pass
        );
        assert_eq!(
            status(&r, "text", ClaimDomain::AuthenticityProvenance),
            Status::Incomplete
        );
    }
    #[test]
    fn unperformed_human_review_is_not_evaluated() {
        let mut q = base();
        q.properties.push(prop(
            "human-meaning",
            ClaimDomain::SemanticPreservation,
            vec![obligation(
                "human-review",
                ClaimDomain::SemanticPreservation,
                &["human-reviewer"],
                LossDisposition::Incomplete,
            )],
        ));
        q.scenario.obligations.push(ObligationObservation {
            obligation_id: "human-review".into(),
            status: Status::NotEvaluated,
            evidence: evidence("human-not-run", 'd'),
        });
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "human-meaning", ClaimDomain::SemanticPreservation),
            Status::NotEvaluated
        );
    }
    #[test]
    fn partial_property_closure_cannot_pass() {
        let mut q = base();
        q.properties[0].obligations[0].dependency_completeness = Completeness::Partial;
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Incomplete
        );
    }
    #[test]
    fn owner_qualified_alternative_path_can_preserve_coverage() {
        let mut q = base();
        let o = &mut q.properties[0].obligations[0];
        o.path_mode = PathMode::OwnerQualifiedAlternatives;
        o.paths = vec![
            Path {
                id: "renderer-a".into(),
                dependency_ids: vec!["reader-a".into(), "shared-library".into(), "font".into()],
                qualification: PathQualification::Qualified,
            },
            Path {
                id: "renderer-b".into(),
                dependency_ids: vec!["reader-b".into(), "shared-library".into(), "font".into()],
                qualification: PathQualification::Qualified,
            },
        ];
        o.alternatives = Some(QualifiedAlternatives {
            assessment_id: "alternative-assessment".into(),
            assessment_sha256: digest('7'),
            status: Status::Pass,
        });
        set_dep(&mut q, "reader-a", DependencyState::Lost);
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Pass
        );
        assert!(
            r.properties[0].claims[0].obligations[0]
                .viable_paths
                .contains(&"renderer-b".into())
        );
    }
    #[test]
    fn unresolved_alternative_blocks_failure_promotion() {
        let mut q = base();
        {
            let o = &mut q.properties[0].obligations[0];
            o.path_mode = PathMode::OwnerQualifiedAlternatives;
            o.on_loss = LossDisposition::Fail;
            o.paths = vec![
                Path {
                    id: "renderer-a".into(),
                    dependency_ids: vec!["reader-a".into(), "shared-library".into(), "font".into()],
                    qualification: PathQualification::Qualified,
                },
                Path {
                    id: "renderer-b".into(),
                    dependency_ids: vec!["reader-b".into(), "shared-library".into(), "font".into()],
                    qualification: PathQualification::Qualified,
                },
            ];
            o.alternatives = Some(QualifiedAlternatives {
                assessment_id: "alternative-assessment-mixed".into(),
                assessment_sha256: digest('8'),
                status: Status::Pass,
            });
        }
        set_dep(&mut q, "reader-a", DependencyState::Lost);
        set_dep(&mut q, "reader-b", DependencyState::Unknown);
        let mixed = evaluate(&q).unwrap();
        let mixed_obligation = &mixed.properties[0].claims[0].obligations[0];
        assert_eq!(mixed_obligation.status, Status::Incomplete);
        assert!(mixed_obligation.blockers.contains(&"reader-a".to_owned()));
        assert!(mixed_obligation.unknowns.contains(&"reader-b".to_owned()));

        // Once every owner-qualified path is observed lost, FAIL is justified.
        set_dep(&mut q, "reader-b", DependencyState::Lost);
        let ruled_out = evaluate(&q).unwrap();
        assert_eq!(
            ruled_out.properties[0].claims[0].obligations[0].status,
            Status::Fail
        );
    }
    #[test]
    fn stale_or_unknown_dependency_is_incomplete() {
        let mut q = base();
        q.dependencies
            .iter_mut()
            .find(|d| d.id == "font")
            .unwrap()
            .currentness = Currentness::Stale;
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "layout", ClaimDomain::SemanticPreservation),
            Status::Incomplete
        );
    }
    #[test]
    fn unrun_scenario_retains_full_denominator() {
        let mut q = base();
        q.scenario.state = ScenarioState::NotEvaluated;
        q.scenario.dependencies.clear();
        q.scenario.obligations.clear();
        let r = evaluate(&q).unwrap();
        assert_eq!(r.properties.len(), q.properties.len());
        assert!(
            r.claim_summary
                .iter()
                .all(|x| x.status == Status::NotEvaluated)
        );
    }
    #[test]
    fn duplicate_scenario_observation_is_rejected() {
        let mut q = base();
        q.scenario
            .dependencies
            .push(q.scenario.dependencies[0].clone());
        assert_eq!(evaluate(&q), Err(Error::DuplicateDependencyObservation));
    }
    #[test]
    fn unknown_property_dependency_reference_is_rejected() {
        let mut q = base();
        q.properties[0].obligations[0].paths[0]
            .dependency_ids
            .push("missing".into());
        assert_eq!(evaluate(&q), Err(Error::UnknownDependency));
    }
    #[test]
    fn unsupported_optional_or_fallback_path_cannot_pass() {
        let mut q = base();
        q.dependencies
            .iter_mut()
            .find(|d| d.id == "color-plugin")
            .unwrap()
            .effect = DependencyEffect::RedundantOrFallback;
        q.properties.push(prop(
            "unsupported-path",
            ClaimDomain::SemanticPreservation,
            vec![obligation(
                "unsupported-reader",
                ClaimDomain::SemanticPreservation,
                &["color-plugin"],
                LossDisposition::Fail,
            )],
        ));
        q.scenario.obligations.push(ObligationObservation {
            obligation_id: "unsupported-reader".into(),
            status: Status::Pass,
            evidence: evidence("unsupported-obs", 'd'),
        });
        let r = evaluate(&q).unwrap();
        assert_eq!(
            status(&r, "unsupported-path", ClaimDomain::SemanticPreservation),
            Status::Incomplete
        );
    }
    #[test]
    fn projection_binding_must_match_profile_and_object() {
        let mut q = base();
        q.owner_projection.object_sha256 = digest('0');
        assert_eq!(evaluate(&q), Err(Error::BindingMismatch));
    }
    #[test]
    fn duplicate_canonical_identity_is_rejected_not_double_counted() {
        let mut q = base();
        let mut alias = q.dependencies[0].clone();
        alias.id = "reader-a-alias".into();
        q.dependencies.push(alias);
        assert_eq!(evaluate(&q), Err(Error::DuplicateCanonicalIdentity));
    }
    #[test]
    fn input_order_does_not_change_receipt() {
        let a = evaluate(&base()).unwrap();
        let mut q = base();
        q.properties.reverse();
        q.dependencies.reverse();
        q.scenario.dependencies.reverse();
        q.scenario.obligations.reverse();
        assert_eq!(a, evaluate(&q).unwrap());
        assert_eq!(a.dependencies.len(), q.dependencies.len());
        assert!(
            a.properties
                .iter()
                .flat_map(|p| &p.claims)
                .flat_map(|c| &c.obligations)
                .any(|o| o
                    .evidence
                    .iter()
                    .any(|item| item.id.starts_with("witness-")))
        );
    }
}
