//! FAS-DEC-01 control-domain failure and compromise model.
//!
//! Dependencies in this graph are explicit research fixtures, not discovered
//! facts about a real deployment. This model does not prove beneficial ownership
//! or actual infrastructure independence.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;

pub type DomainLabel = String;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DomainId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ValidatorId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ServiceId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DomainKind {
    Operator,
    CloudProvider,
    CloudAccount,
    Region,
    AutonomousSystem,
    KeyCustody,
    BuildPipeline,
    IdentityIssuer,
    Relay,
    Bootstrap,
    EvidenceStore,
    Governance,
    Unknown,
    Other,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlDomain {
    pub id: DomainId,
    pub kind: DomainKind,
    pub label: DomainLabel,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatorProfile {
    pub id: ValidatorId,
    pub operator_domain: DomainId,
    /// Compromise of any listed domain allows the adversary to control this
    /// validator's vote/signing behavior in this bounded model.
    pub compromise_dependencies: BTreeSet<DomainId>,
    /// Outage of any listed domain makes this validator unavailable.
    pub availability_dependencies: BTreeSet<DomainId>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ServiceRole {
    Finality,
    EpochTransition,
    Evidence,
    Optional,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CriticalService {
    pub id: ServiceId,
    pub label: DomainLabel,
    pub role: ServiceRole,
    /// Every listed dependency is required for this service instance.
    /// Model redundant service instances separately; this is not an OR set.
    pub failure_dependencies: BTreeSet<DomainId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CutTarget {
    ExceedByzantineBudget,
    LoseQuorum,
    DisableFinality,
    DisableEpochTransition,
    DisableEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CutSet {
    pub domains: Vec<DomainId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenarioResult {
    pub selected_domains: BTreeSet<DomainId>,
    pub compromised_validators: BTreeSet<ValidatorId>,
    pub unavailable_validators: BTreeSet<ValidatorId>,
    pub active_validators: BTreeSet<ValidatorId>,
    pub failed_services: BTreeSet<ServiceId>,
    pub declared_operator_domain_count: usize,
    pub fault_budget: usize,
    pub quorum: usize,
    pub safety_assumption_maintained: bool,
    pub quorum_available: bool,
    pub finality_available: bool,
    pub epoch_transition_available: bool,
    pub evidence_available: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelError {
    InvalidCommitteeShape {
        validators: usize,
        fault_budget: usize,
    },
    DuplicateDomain(DomainId),
    DuplicateValidator(ValidatorId),
    DuplicateService(ServiceId),
    MissingDomain(DomainId),
    OperatorDomainWrongKind(DomainId),
    ValidatorHasNoOperator(ValidatorId),
    OperatorNotCompromiseDependency(ValidatorId),
    ServiceHasNoDependencies(ServiceId),
    DuplicateServiceRole(ServiceRole),
    DuplicateSelectedDomain(DomainId),
    TooManyDomainsForExhaustiveCutSets {
        domains: usize,
        maximum: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlDomainModel {
    domains: Vec<ControlDomain>,
    validators: Vec<ValidatorProfile>,
    services: Vec<CriticalService>,
    domain_ids: BTreeSet<DomainId>,
    fault_budget: usize,
    quorum: usize,
}

impl ControlDomainModel {
    pub const MAX_EXHAUSTIVE_DOMAINS: usize = 20;

    pub fn new(
        fault_budget: usize,
        mut domains: Vec<ControlDomain>,
        mut validators: Vec<ValidatorProfile>,
        mut services: Vec<CriticalService>,
    ) -> Result<Self, ModelError> {
        let expected_validators = fault_budget
            .checked_mul(3)
            .and_then(|value| value.checked_add(1))
            .unwrap_or(usize::MAX);
        if validators.len() != expected_validators {
            return Err(ModelError::InvalidCommitteeShape {
                validators: validators.len(),
                fault_budget,
            });
        }

        let mut domain_ids = BTreeSet::new();
        for domain in &domains {
            if !domain_ids.insert(domain.id) {
                return Err(ModelError::DuplicateDomain(domain.id));
            }
        }

        let mut validator_ids = BTreeSet::new();
        for validator in &validators {
            if !validator_ids.insert(validator.id) {
                return Err(ModelError::DuplicateValidator(validator.id));
            }
            if !domain_ids.contains(&validator.operator_domain) {
                return Err(ModelError::ValidatorHasNoOperator(validator.id));
            }
            let operator = domains
                .iter()
                .find(|domain| domain.id == validator.operator_domain)
                .expect("operator domain was checked above");
            if operator.kind != DomainKind::Operator {
                return Err(ModelError::OperatorDomainWrongKind(
                    validator.operator_domain,
                ));
            }
            if !validator
                .compromise_dependencies
                .contains(&validator.operator_domain)
            {
                return Err(ModelError::OperatorNotCompromiseDependency(validator.id));
            }
            for dependency in validator
                .compromise_dependencies
                .iter()
                .chain(validator.availability_dependencies.iter())
            {
                if !domain_ids.contains(dependency) {
                    return Err(ModelError::MissingDomain(*dependency));
                }
            }
        }

        let mut service_ids = BTreeSet::new();
        let mut service_roles = BTreeSet::new();
        for service in &services {
            if !service_ids.insert(service.id) {
                return Err(ModelError::DuplicateService(service.id));
            }
            if service.failure_dependencies.is_empty() {
                return Err(ModelError::ServiceHasNoDependencies(service.id));
            }
            if service.role != ServiceRole::Optional
                && !service_roles.insert(service.role)
            {
                return Err(ModelError::DuplicateServiceRole(service.role));
            }
            for dependency in &service.failure_dependencies {
                if !domain_ids.contains(dependency) {
                    return Err(ModelError::MissingDomain(*dependency));
                }
            }
        }

        domains.sort_by_key(|domain| domain.id);
        validators.sort_by_key(|validator| validator.id);
        services.sort_by_key(|service| service.id);

        let quorum = fault_budget
            .checked_mul(2)
            .and_then(|value| value.checked_add(1))
            .ok_or(ModelError::InvalidCommitteeShape {
                validators: validators.len(),
                fault_budget,
            })?;

        Ok(Self {
            domains,
            validators,
            services,
            domain_ids,
            fault_budget,
            quorum,
        })
    }

    pub fn fault_budget(&self) -> usize {
        self.fault_budget
    }

    pub fn quorum(&self) -> usize {
        self.quorum
    }

    pub fn validator_count(&self) -> usize {
        self.validators.len()
    }

    pub fn domain_count(&self) -> usize {
        self.domains.len()
    }

    /// Count distinct operator control domains, not public keys or validator
    /// identities. Other shared dependencies are reported separately.
    pub fn declared_operator_domain_count(&self) -> usize {
        self.validators
            .iter()
            .map(|validator| validator.operator_domain)
            .collect::<BTreeSet<_>>()
            .len()
    }

    pub fn domains(&self) -> &[ControlDomain] {
        &self.domains
    }

    /// Evaluate control-domain compromise. Any compromised dependency listed
    /// for a validator gives the adversary control over that validator.
    pub fn evaluate_compromise(
        &self,
        selected: &[DomainId],
    ) -> Result<ScenarioResult, ModelError> {
        let selected_domains = self.validate_selection(selected)?;
        let compromised_validators = self
            .validators
            .iter()
            .filter(|validator| {
                validator
                    .compromise_dependencies
                    .iter()
                    .any(|domain| selected_domains.contains(domain))
            })
            .map(|validator| validator.id)
            .collect::<BTreeSet<_>>();

        Ok(self.build_result(
            selected_domains,
            compromised_validators,
            BTreeSet::new(),
            BTreeSet::new(),
        ))
    }

    /// Evaluate control-domain outage. A validator is unavailable if any
    /// declared availability dependency fails. Services fail if any required
    /// dependency fails. Evidence outage does not itself block state finality.
    pub fn evaluate_outage(
        &self,
        selected: &[DomainId],
    ) -> Result<ScenarioResult, ModelError> {
        let selected_domains = self.validate_selection(selected)?;
        let unavailable_validators = self
            .validators
            .iter()
            .filter(|validator| {
                validator
                    .availability_dependencies
                    .iter()
                    .any(|domain| selected_domains.contains(domain))
            })
            .map(|validator| validator.id)
            .collect::<BTreeSet<_>>();
        let failed_services = self
            .services
            .iter()
            .filter(|service| {
                service
                    .failure_dependencies
                    .iter()
                    .any(|domain| selected_domains.contains(domain))
            })
            .map(|service| service.id)
            .collect::<BTreeSet<_>>();

        Ok(self.build_result(
            selected_domains,
            BTreeSet::new(),
            unavailable_validators,
            failed_services,
        ))
    }

    /// Enumerate inclusion-minimal cut sets in increasing cardinality.
    ///
    /// The cap is intentional: this is a bounded research tool, not an
    /// unbounded combinatorial service.
    pub fn minimal_cut_sets(
        &self,
        target: CutTarget,
        maximum_size: usize,
    ) -> Result<Vec<CutSet>, ModelError> {
        if self.domains.len() > Self::MAX_EXHAUSTIVE_DOMAINS {
            return Err(ModelError::TooManyDomainsForExhaustiveCutSets {
                domains: self.domains.len(),
                maximum: Self::MAX_EXHAUSTIVE_DOMAINS,
            });
        }
        let ids = self
            .domains
            .iter()
            .map(|domain| domain.id)
            .collect::<Vec<_>>();
        let max_size = maximum_size.min(ids.len());
        let mut minimal = Vec::<CutSet>::new();

        for size in 1..=max_size {
            let mut candidates = Vec::new();
            collect_combinations(&ids, 0, size, &mut Vec::new(), &mut candidates);
            for candidate in candidates {
                if minimal
                    .iter()
                    .any(|known| is_subset(&known.domains, &candidate))
                {
                    continue;
                }
                if self.reaches_target(&candidate, target)? {
                    minimal.push(CutSet { domains: candidate });
                }
            }
        }

        Ok(minimal)
    }

    fn reaches_target(
        &self,
        candidate: &[DomainId],
        target: CutTarget,
    ) -> Result<bool, ModelError> {
        match target {
            CutTarget::ExceedByzantineBudget => Ok(!self
                .evaluate_compromise(candidate)?
                .safety_assumption_maintained),
            CutTarget::LoseQuorum => {
                Ok(!self.evaluate_outage(candidate)?.quorum_available)
            }
            CutTarget::DisableFinality => {
                Ok(!self.evaluate_outage(candidate)?.finality_available)
            }
            CutTarget::DisableEpochTransition => Ok(!self
                .evaluate_outage(candidate)?
                .epoch_transition_available),
            CutTarget::DisableEvidence => {
                Ok(!self.evaluate_outage(candidate)?.evidence_available)
            }
        }
    }

    fn validate_selection(
        &self,
        selected: &[DomainId],
    ) -> Result<BTreeSet<DomainId>, ModelError> {
        let mut selection = BTreeSet::new();
        for domain in selected {
            if !self.domain_ids.contains(domain) {
                return Err(ModelError::MissingDomain(*domain));
            }
            if !selection.insert(*domain) {
                return Err(ModelError::DuplicateSelectedDomain(*domain));
            }
        }
        Ok(selection)
    }

    fn build_result(
        &self,
        selected_domains: BTreeSet<DomainId>,
        compromised_validators: BTreeSet<ValidatorId>,
        unavailable_validators: BTreeSet<ValidatorId>,
        failed_services: BTreeSet<ServiceId>,
    ) -> ScenarioResult {
        let active_validators = self
            .validators
            .iter()
            .map(|validator| validator.id)
            .filter(|validator| !unavailable_validators.contains(validator))
            .collect::<BTreeSet<_>>();
        let quorum_available = active_validators.len() >= self.quorum;

        let service_failed = |role: ServiceRole| {
            self.services.iter().any(|service| {
                service.role == role && failed_services.contains(&service.id)
            })
        };
        let finality_available =
            quorum_available && !service_failed(ServiceRole::Finality);
        let epoch_transition_available =
            finality_available && !service_failed(ServiceRole::EpochTransition);
        let evidence_available = !service_failed(ServiceRole::Evidence);

        let safety_assumption_maintained =
            compromised_validators.len() <= self.fault_budget;

        ScenarioResult {
            declared_operator_domain_count: self.declared_operator_domain_count(),
            selected_domains,
            compromised_validators,
            unavailable_validators,
            active_validators,
            failed_services,
            fault_budget: self.fault_budget,
            quorum: self.quorum,
            safety_assumption_maintained,
            quorum_available,
            finality_available,
            epoch_transition_available,
            evidence_available,
        }
    }
}

fn collect_combinations<T: Copy>(
    items: &[T],
    start: usize,
    remaining: usize,
    current: &mut Vec<T>,
    output: &mut Vec<Vec<T>>,
) {
    if remaining == 0 {
        output.push(current.clone());
        return;
    }
    if items.len().saturating_sub(start) < remaining {
        return;
    }

    let last_start = items.len() - remaining;
    for index in start..=last_start {
        current.push(items[index]);
        collect_combinations(items, index + 1, remaining - 1, current, output);
        current.pop();
    }
}

fn is_subset<T: Eq>(subset: &[T], superset: &[T]) -> bool {
    subset.iter().all(|item| superset.contains(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    const V1: ValidatorId = ValidatorId(1);
    const V2: ValidatorId = ValidatorId(2);
    const V3: ValidatorId = ValidatorId(3);
    const V4: ValidatorId = ValidatorId(4);

    const OP1: DomainId = DomainId(1);
    const OP2: DomainId = DomainId(2);
    const OP3: DomainId = DomainId(3);
    const OP4: DomainId = DomainId(4);
    const CLOUD_X: DomainId = DomainId(5);
    const CLOUD_Y: DomainId = DomainId(6);
    const CLOUD_Z: DomainId = DomainId(7);
    const KEY1: DomainId = DomainId(8);
    const KEY2: DomainId = DomainId(9);
    const KEY3: DomainId = DomainId(10);
    const KEY4: DomainId = DomainId(11);
    const BUILD: DomainId = DomainId(12);
    const RELAY: DomainId = DomainId(13);
    const IDENTITY: DomainId = DomainId(14);
    const EVIDENCE: DomainId = DomainId(15);

    fn domain(id: DomainId, kind: DomainKind, label: &str) -> ControlDomain {
        ControlDomain { id, kind, label: label.to_owned() }
    }

    fn set(ids: &[DomainId]) -> BTreeSet<DomainId> {
        ids.iter().copied().collect()
    }

    fn profile(
        id: ValidatorId,
        operator: DomainId,
        compromise: &[DomainId],
        outage: &[DomainId],
    ) -> ValidatorProfile {
        ValidatorProfile {
            id,
            operator_domain: operator,
            compromise_dependencies: set(compromise),
            availability_dependencies: set(outage),
        }
    }

    fn fixture() -> ControlDomainModel {
        let domains = vec![
            domain(OP1, DomainKind::Operator, "operator-a"),
            domain(OP2, DomainKind::Operator, "operator-b"),
            domain(OP3, DomainKind::Operator, "operator-c"),
            domain(OP4, DomainKind::Operator, "operator-d"),
            domain(CLOUD_X, DomainKind::CloudProvider, "provider-x"),
            domain(CLOUD_Y, DomainKind::CloudProvider, "provider-y"),
            domain(CLOUD_Z, DomainKind::CloudProvider, "provider-z"),
            domain(KEY1, DomainKind::KeyCustody, "key-custody-a"),
            domain(KEY2, DomainKind::KeyCustody, "key-custody-b"),
            domain(KEY3, DomainKind::KeyCustody, "key-custody-c"),
            domain(KEY4, DomainKind::KeyCustody, "key-custody-d"),
            domain(BUILD, DomainKind::BuildPipeline, "shared-build"),
            domain(RELAY, DomainKind::Relay, "relay-only-path"),
            domain(IDENTITY, DomainKind::IdentityIssuer, "membership-issuer"),
            domain(EVIDENCE, DomainKind::EvidenceStore, "replay-store"),
        ];
        let validators = vec![
            profile(V1, OP1, &[OP1, KEY1, BUILD], &[CLOUD_X]),
            profile(V2, OP2, &[OP2, KEY2, BUILD], &[CLOUD_X]),
            profile(V3, OP3, &[OP3, KEY3, BUILD], &[CLOUD_Y]),
            profile(V4, OP4, &[OP4, KEY4, BUILD], &[CLOUD_Z]),
        ];
        let services = vec![
            CriticalService {
                id: ServiceId(1),
                label: "quorum-message-path".to_owned(),
                role: ServiceRole::Finality,
                failure_dependencies: set(&[RELAY]),
            },
            CriticalService {
                id: ServiceId(2),
                label: "next-epoch-membership".to_owned(),
                role: ServiceRole::EpochTransition,
                failure_dependencies: set(&[IDENTITY]),
            },
            CriticalService {
                id: ServiceId(3),
                label: "independent-replay-retrieval".to_owned(),
                role: ServiceRole::Evidence,
                failure_dependencies: set(&[EVIDENCE]),
            },
        ];
        ControlDomainModel::new(1, domains, validators, services)
            .expect("fixture dependency graph is well-formed")
    }

    #[test]
    fn raw_key_count_and_declared_operator_domain_count_are_distinct() {
        let model = fixture();
        assert_eq!(model.validator_count(), 4);
        assert_eq!(model.declared_operator_domain_count(), 4);

        let shared_owner_validators = vec![
            profile(V1, OP1, &[OP1, KEY1, BUILD], &[CLOUD_X]),
            profile(V2, OP1, &[OP1, KEY2, BUILD], &[CLOUD_X]),
            profile(V3, OP3, &[OP3, KEY3, BUILD], &[CLOUD_Y]),
            profile(V4, OP4, &[OP4, KEY4, BUILD], &[CLOUD_Z]),
        ];
        let domains = model.domains().to_vec();
        let grouped = ControlDomainModel::new(1, domains, shared_owner_validators, Vec::new())
            .expect("the shared operator domain is explicit");
        assert_eq!(grouped.validator_count(), 4);
        assert_eq!(grouped.declared_operator_domain_count(), 3);

        let owner_compromise = grouped
            .evaluate_compromise(&[OP1])
            .expect("operator domain is known");
        assert_eq!(
            owner_compromise.compromised_validators,
            set_validator_ids(&[V1, V2])
        );
        assert!(!owner_compromise.safety_assumption_maintained);
    }

    #[test]
    fn unresolved_shared_dependency_can_be_grouped_conservatively() {
        let base = fixture();
        let unknown = DomainId(16);
        let mut domains = base.domains().to_vec();
        domains.push(domain(
            unknown,
            DomainKind::Unknown,
            "unresolved-shared-signing-or-build-control",
        ));

        let mut validators = base.validators.clone();
        validators[0].compromise_dependencies.insert(unknown);
        validators[1].compromise_dependencies.insert(unknown);

        let model = ControlDomainModel::new(
            1,
            domains,
            validators,
            base.services.clone(),
        )
        .expect("unknown dependency is explicitly represented");
        let result = model
            .evaluate_compromise(&[unknown])
            .expect("declared unknown control domain");

        assert_eq!(result.compromised_validators, set_validator_ids(&[V1, V2]));
        assert!(!result.safety_assumption_maintained);
    }

    #[test]
    fn shared_build_pipeline_compromise_exceeds_fault_budget() {
        let model = fixture();
        let result = model.evaluate_compromise(&[BUILD]).expect("known domain");

        assert_eq!(
            result.compromised_validators,
            set_validator_ids(&[V1, V2, V3, V4])
        );
        assert!(!result.safety_assumption_maintained);
        assert_eq!(result.fault_budget, 1);
    }

    #[test]
    fn one_operator_compromise_stays_within_the_one_fault_budget() {
        let model = fixture();
        let result = model.evaluate_compromise(&[OP1]).expect("known domain");

        assert_eq!(result.compromised_validators, set_validator_ids(&[V1]));
        assert!(result.safety_assumption_maintained);
    }

    #[test]
    fn shared_cloud_provider_outage_removes_quorum() {
        let model = fixture();
        let result = model.evaluate_outage(&[CLOUD_X]).expect("known domain");

        assert_eq!(result.unavailable_validators, set_validator_ids(&[V1, V2]));
        assert_eq!(result.active_validators, set_validator_ids(&[V3, V4]));
        assert!(!result.quorum_available);
        assert!(!result.finality_available);
    }

    #[test]
    fn relay_outage_blocks_finality_without_disabling_validators() {
        let model = fixture();
        let result = model.evaluate_outage(&[RELAY]).expect("known domain");

        assert_eq!(result.active_validators.len(), 4);
        assert!(result.quorum_available);
        assert!(!result.finality_available);
        assert!(result.evidence_available);
    }

    #[test]
    fn identity_and_evidence_outages_have_distinct_effects() {
        let model = fixture();

        let identity = model.evaluate_outage(&[IDENTITY]).expect("known domain");
        assert!(identity.finality_available);
        assert!(!identity.epoch_transition_available);
        assert!(identity.evidence_available);

        let evidence = model.evaluate_outage(&[EVIDENCE]).expect("known domain");
        assert!(evidence.finality_available);
        assert!(evidence.epoch_transition_available);
        assert!(!evidence.evidence_available);
    }

    #[test]
    fn cut_set_search_finds_single_domain_compromise_and_outage_cuts() {
        let model = fixture();

        let safety = model
            .minimal_cut_sets(CutTarget::ExceedByzantineBudget, 1)
            .expect("small model is exhaustively searchable");
        assert_eq!(safety.len(), 1);
        assert_eq!(safety[0].domains, vec![BUILD]);

        let quorum = model
            .minimal_cut_sets(CutTarget::LoseQuorum, 1)
            .expect("small model is exhaustively searchable");
        assert_eq!(quorum.len(), 1);
        assert_eq!(quorum[0].domains, vec![CLOUD_X]);

        let finality = model
            .minimal_cut_sets(CutTarget::DisableFinality, 1)
            .expect("small model is exhaustively searchable");
        assert_eq!(finality.len(), 2);
        assert!(finality.iter().any(|cut| cut.domains == vec![CLOUD_X]));
        assert!(finality.iter().any(|cut| cut.domains == vec![RELAY]));
    }

    #[test]
    fn cut_set_search_finds_multi_domain_compromise_and_outage_sets() {
        let model = fixture();

        let safety = model
            .minimal_cut_sets(CutTarget::ExceedByzantineBudget, 2)
            .expect("two-domain cuts are within the bounded search");
        assert!(safety.iter().any(|cut| cut.domains == vec![OP1, OP2]));
        assert!(safety.iter().any(|cut| cut.domains == vec![KEY1, KEY2]));
        assert!(!safety.iter().any(|cut| cut.domains == vec![OP1]));

        let quorum = model
            .minimal_cut_sets(CutTarget::LoseQuorum, 2)
            .expect("two-domain cuts are within the bounded search");
        assert!(quorum.iter().any(|cut| cut.domains == vec![CLOUD_Y, CLOUD_Z]));
        assert!(quorum.iter().any(|cut| cut.domains == vec![CLOUD_X]));
        assert!(!quorum.iter().any(|cut| cut.domains == vec![CLOUD_Y]));
    }

    #[test]
    fn cut_set_search_distinguishes_epoch_and_evidence_availability() {
        let model = fixture();

        let epoch = model
            .minimal_cut_sets(CutTarget::DisableEpochTransition, 1)
            .expect("small model is exhaustively searchable");
        assert_eq!(epoch.len(), 3);
        assert!(epoch.iter().any(|cut| cut.domains == vec![IDENTITY]));
        assert!(epoch.iter().any(|cut| cut.domains == vec![CLOUD_X]));
        assert!(epoch.iter().any(|cut| cut.domains == vec![RELAY]));

        let evidence = model
            .minimal_cut_sets(CutTarget::DisableEvidence, 1)
            .expect("small model is exhaustively searchable");
        assert_eq!(evidence, vec![CutSet { domains: vec![EVIDENCE] }]);
    }

    #[test]
    fn duplicate_and_unknown_scenario_domains_fail_closed() {
        let model = fixture();
        assert_eq!(
            model.evaluate_outage(&[CLOUD_X, CLOUD_X]),
            Err(ModelError::DuplicateSelectedDomain(CLOUD_X))
        );
        assert_eq!(
            model.evaluate_compromise(&[DomainId(999)]),
            Err(ModelError::MissingDomain(DomainId(999)))
        );
    }

    #[test]
    fn operator_must_be_in_each_validators_compromise_dependencies() {
        let base = fixture();
        let mut validators = base.validators.clone();
        validators[0].compromise_dependencies.remove(&OP1);

        assert_eq!(
            ControlDomainModel::new(
                1,
                base.domains().to_vec(),
                validators,
                base.services.clone(),
            ),
            Err(ModelError::OperatorNotCompromiseDependency(V1))
        );
    }

    #[test]
    fn duplicate_critical_service_roles_are_rejected() {
        let base = fixture();
        let mut services = base.services.clone();
        let mut duplicate = services[0].clone();
        duplicate.id = ServiceId(99);
        services.push(duplicate);

        assert_eq!(
            ControlDomainModel::new(
                1,
                base.domains().to_vec(),
                base.validators.clone(),
                services,
            ),
            Err(ModelError::DuplicateServiceRole(ServiceRole::Finality))
        );
    }

    #[test]
    fn exhaustive_cut_search_refuses_more_than_twenty_domains() {
        let base = fixture();
        let mut domains = base.domains().to_vec();
        for id in 17..=22 {
            domains.push(domain(
                DomainId(id),
                DomainKind::Other,
                "unreferenced-extra-domain",
            ));
        }
        let model = ControlDomainModel::new(
            1,
            domains,
            base.validators.clone(),
            base.services.clone(),
        )
        .expect("model with 21 explicit domains is valid");

        assert_eq!(
            model.minimal_cut_sets(CutTarget::LoseQuorum, 2),
            Err(ModelError::TooManyDomainsForExhaustiveCutSets {
                domains: 21,
                maximum: 20
            })
        );
    }

    #[test]
    fn unknown_dependencies_are_rejected_at_model_construction() {
        let domains = vec![domain(OP1, DomainKind::Operator, "operator-a")];
        let validators = vec![
            profile(V1, OP1, &[OP1], &[DomainId(99)]),
            profile(V2, OP1, &[OP1], &[OP1]),
            profile(V3, OP1, &[OP1], &[OP1]),
            profile(V4, OP1, &[OP1], &[OP1]),
        ];
        assert_eq!(
            ControlDomainModel::new(1, domains, validators, Vec::new()),
            Err(ModelError::MissingDomain(DomainId(99)))
        );
    }
    
    fn set_validator_ids(ids: &[ValidatorId]) -> BTreeSet<ValidatorId> {
        ids.iter().copied().collect()
    }
}
