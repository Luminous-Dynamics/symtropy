//! FAS-CONF-01 declared knowledge-boundary model.
//!
//! This crate accounts for which actors a profile declares to hold plaintext,
//! shares, commitments, proof artifacts, ciphertext, disclosures or
//! attestations. It does not implement cryptography or verify the properties
//! claimed by those artifact labels.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ActorId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SecretId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ControlDomainId(pub u16);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ActorKind {
    Validator,
    Player,
    Prover,
    Enclave,
    Host,
    Relay,
    Service,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Actor {
    pub id: ActorId,
    pub kind: ActorKind,
    pub label: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SecretDefinition {
    pub id: SecretId,
    pub label: String,
    /// Number of distinct secret shares required to reconstruct this secret.
    /// None means this profile does not declare a share-reconstruction group.
    pub share_reconstruction_threshold: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlDomain {
    pub id: ControlDomainId,
    pub label: String,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ActorControlBinding {
    pub actor: ActorId,
    pub domain: ControlDomainId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MinimalControlDomainCompromiseSet {
    pub domains: Vec<ControlDomainId>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum KnowledgeForm {
    Plaintext,
    SecretShare,
    Commitment,
    DeclaredZeroKnowledgeProof,
    Ciphertext,
    PublicProjection,
    Attestation,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct KnowledgeEntry {
    pub actor: ActorId,
    pub secret: SecretId,
    pub form: KnowledgeForm,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExposureResult {
    pub compromised_actors: BTreeSet<ActorId>,
    pub direct_plaintext_secrets: BTreeSet<SecretId>,
    pub share_reconstructed_secrets: BTreeSet<SecretId>,
    pub unreconstructed_secrets: BTreeSet<SecretId>,
}

impl ExposureResult {
    pub fn exposes(&self, secret: SecretId) -> bool {
        self.direct_plaintext_secrets.contains(&secret)
            || self.share_reconstructed_secrets.contains(&secret)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MinimalCompromiseSet {
    pub actors: Vec<ActorId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelError {
    DuplicateActor(ActorId),
    DuplicateSecret(SecretId),
    UnknownActor(ActorId),
    UnknownSecret(SecretId),
    DuplicateKnowledgeEntry(KnowledgeEntry),
    DuplicateControlDomain(ControlDomainId),
    UnknownControlDomain(ControlDomainId),
    DuplicateActorControlBinding(ActorControlBinding),
    UnmappedValidatorControlDomain(ActorId),
    SecretShareWithoutThreshold(SecretId),
    InvalidShareThreshold(SecretId),
    ThresholdExceedsShareHolders {
        secret: SecretId,
        threshold: usize,
        share_holders: usize,
    },
    DuplicateAdversaryActor(ActorId),
    TooManyValidatorsForEnumeration {
        validators: usize,
        maximum: usize,
    },
    TooManyControlDomainsForEnumeration {
        domains: usize,
        maximum: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExposureModel {
    actors: Vec<Actor>,
    secrets: Vec<SecretDefinition>,
    knowledge: BTreeSet<KnowledgeEntry>,
    actor_ids: BTreeSet<ActorId>,
    secret_ids: BTreeSet<SecretId>,
    control_domains: Vec<ControlDomain>,
    control_domain_bindings: BTreeMap<ActorId, BTreeSet<ControlDomainId>>,
}

impl ExposureModel {
    pub const MAX_VALIDATORS_FOR_ENUMERATION: usize = 20;

    pub fn new(
        mut actors: Vec<Actor>,
        mut secrets: Vec<SecretDefinition>,
        knowledge: impl IntoIterator<Item = KnowledgeEntry>,
    ) -> Result<Self, ModelError> {
        let mut actor_ids = BTreeSet::new();
        for actor in &actors {
            if !actor_ids.insert(actor.id) {
                return Err(ModelError::DuplicateActor(actor.id));
            }
        }

        let mut secret_ids = BTreeSet::new();
        for secret in &secrets {
            if !secret_ids.insert(secret.id) {
                return Err(ModelError::DuplicateSecret(secret.id));
            }
        }

        let mut knowledge_set = BTreeSet::new();
        let mut share_holders: BTreeMap<SecretId, BTreeSet<ActorId>> = BTreeMap::new();

        for entry in knowledge {
            if !actor_ids.contains(&entry.actor) {
                return Err(ModelError::UnknownActor(entry.actor));
            }
            if !secret_ids.contains(&entry.secret) {
                return Err(ModelError::UnknownSecret(entry.secret));
            }
            if !knowledge_set.insert(entry) {
                return Err(ModelError::DuplicateKnowledgeEntry(entry));
            }
            if entry.form == KnowledgeForm::SecretShare {
                share_holders
                    .entry(entry.secret)
                    .or_default()
                    .insert(entry.actor);
            }
        }

        for secret in &secrets {
            let holders = share_holders
                .get(&secret.id)
                .map(BTreeSet::len)
                .unwrap_or(0);
            match secret.share_reconstruction_threshold {
                Some(0) => {
                    return Err(ModelError::InvalidShareThreshold(secret.id));
                }
                Some(threshold) if threshold > holders => {
                    return Err(ModelError::ThresholdExceedsShareHolders {
                        secret: secret.id,
                        threshold,
                        share_holders: holders,
                    });
                }
                None if holders > 0 => {
                    return Err(ModelError::SecretShareWithoutThreshold(secret.id));
                }
                _ => {}
            }
        }

        actors.sort_by_key(|actor| actor.id);
        secrets.sort_by_key(|secret| secret.id);

        Ok(Self {
            actors,
            secrets,
            knowledge: knowledge_set,
            actor_ids,
            secret_ids,
            control_domains: Vec::new(),
            control_domain_bindings: BTreeMap::new(),
        })
    }

    /// Attach explicit operator/build/key-custody/unknown control-domain
    /// relationships. These are declared assumptions, not verified beneficial
    /// ownership. One actor may belong to several compromise domains.
    pub fn with_control_domains(
        mut self,
        mut domains: Vec<ControlDomain>,
        bindings: impl IntoIterator<Item = ActorControlBinding>,
    ) -> Result<Self, ModelError> {
        let mut domain_ids = BTreeSet::new();
        for domain in &domains {
            if !domain_ids.insert(domain.id) {
                return Err(ModelError::DuplicateControlDomain(domain.id));
            }
        }

        let mut actor_bindings = BTreeMap::<ActorId, BTreeSet<ControlDomainId>>::new();
        let mut seen_bindings = BTreeSet::new();
        for binding in bindings {
            if !self.actor_ids.contains(&binding.actor) {
                return Err(ModelError::UnknownActor(binding.actor));
            }
            if !domain_ids.contains(&binding.domain) {
                return Err(ModelError::UnknownControlDomain(binding.domain));
            }
            if !seen_bindings.insert(binding) {
                return Err(ModelError::DuplicateActorControlBinding(binding));
            }
            actor_bindings
                .entry(binding.actor)
                .or_default()
                .insert(binding.domain);
        }

        for actor in self
            .actors
            .iter()
            .filter(|actor| actor.kind == ActorKind::Validator)
        {
            if !actor_bindings.contains_key(&actor.id) {
                return Err(ModelError::UnmappedValidatorControlDomain(actor.id));
            }
        }

        domains.sort_by_key(|domain| domain.id);
        self.control_domains = domains;
        self.control_domain_bindings = actor_bindings;
        Ok(self)
    }

    pub fn actors(&self) -> &[Actor] {
        &self.actors
    }

    pub fn secrets(&self) -> &[SecretDefinition] {
        &self.secrets
    }

    pub fn validator_ids(&self) -> Vec<ActorId> {
        self.actors
            .iter()
            .filter(|actor| actor.kind == ActorKind::Validator)
            .map(|actor| actor.id)
            .collect()
    }

    pub fn evaluate(&self, adversary: &[ActorId]) -> Result<ExposureResult, ModelError> {
        let mut compromised_actors = BTreeSet::new();
        for actor in adversary {
            if !self.actor_ids.contains(actor) {
                return Err(ModelError::UnknownActor(*actor));
            }
            if !compromised_actors.insert(*actor) {
                return Err(ModelError::DuplicateAdversaryActor(*actor));
            }
        }

        let mut direct_plaintext_secrets = BTreeSet::new();
        let mut compromised_shares: BTreeMap<SecretId, BTreeSet<ActorId>> =
            BTreeMap::new();

        for entry in &self.knowledge {
            if !compromised_actors.contains(&entry.actor) {
                continue;
            }
            match entry.form {
                KnowledgeForm::Plaintext => {
                    direct_plaintext_secrets.insert(entry.secret);
                }
                KnowledgeForm::SecretShare => {
                    compromised_shares
                        .entry(entry.secret)
                        .or_default()
                        .insert(entry.actor);
                }
                KnowledgeForm::Commitment
                | KnowledgeForm::DeclaredZeroKnowledgeProof
                | KnowledgeForm::Ciphertext
                | KnowledgeForm::PublicProjection
                | KnowledgeForm::Attestation => {}
            }
        }

        let thresholds = self
            .secrets
            .iter()
            .map(|secret| (secret.id, secret.share_reconstruction_threshold))
            .collect::<BTreeMap<_, _>>();

        let mut share_reconstructed_secrets = BTreeSet::new();
        for (secret, holders) in compromised_shares {
            if let Some(Some(threshold)) = thresholds.get(&secret) {
                if holders.len() >= *threshold {
                    share_reconstructed_secrets.insert(secret);
                }
            }
        }

        let unreconstructed_secrets = self
            .secret_ids
            .iter()
            .filter(|secret| {
                !direct_plaintext_secrets.contains(secret)
                    && !share_reconstructed_secrets.contains(secret)
            })
            .copied()
            .collect();

        Ok(ExposureResult {
            compromised_actors,
            direct_plaintext_secrets,
            share_reconstructed_secrets,
            unreconstructed_secrets,
        })
    }

    /// Find inclusion-minimal sets of compromised validators that reconstruct
    /// the selected secret under the profile's declared knowledge assignment.
    pub fn minimal_validator_compromise_sets(
        &self,
        secret: SecretId,
        maximum_size: usize,
    ) -> Result<Vec<MinimalCompromiseSet>, ModelError> {
        if !self.secret_ids.contains(&secret) {
            return Err(ModelError::UnknownSecret(secret));
        }

        let validators = self.validator_ids();
        if validators.len() > Self::MAX_VALIDATORS_FOR_ENUMERATION {
            return Err(ModelError::TooManyValidatorsForEnumeration {
                validators: validators.len(),
                maximum: Self::MAX_VALIDATORS_FOR_ENUMERATION,
            });
        }

        let mut minimal = Vec::<MinimalCompromiseSet>::new();
        let max_size = maximum_size.min(validators.len());
        for size in 1..=max_size {
            let mut candidates = Vec::new();
            collect_combinations(
                &validators,
                0,
                size,
                &mut Vec::new(),
                &mut candidates,
            );

            for candidate in candidates {
                if minimal
                    .iter()
                    .any(|known| is_subset(&known.actors, &candidate))
                {
                    continue;
                }

                let result = self.evaluate(&candidate)?;
                if result.exposes(secret) {
                    minimal.push(MinimalCompromiseSet { actors: candidate });
                }
            }
        }

        Ok(minimal)
    }

    /// Find inclusion-minimal sets of declared control domains whose
    /// compromise causes the selected secret to be reconstructed. Shared
    /// ownership/build/key-custody domains can therefore compromise multiple
    /// validator shares at once.
    pub fn minimal_control_domain_compromise_sets(
        &self,
        secret: SecretId,
        maximum_size: usize,
    ) -> Result<Vec<MinimalControlDomainCompromiseSet>, ModelError> {
        if !self.secret_ids.contains(&secret) {
            return Err(ModelError::UnknownSecret(secret));
        }
        if self.control_domains.len() > Self::MAX_VALIDATORS_FOR_ENUMERATION {
            return Err(ModelError::TooManyControlDomainsForEnumeration {
                domains: self.control_domains.len(),
                maximum: Self::MAX_VALIDATORS_FOR_ENUMERATION,
            });
        }

        let domain_ids = self
            .control_domains
            .iter()
            .map(|domain| domain.id)
            .collect::<Vec<_>>();
        let max_size = maximum_size.min(domain_ids.len());
        let mut minimal = Vec::<MinimalControlDomainCompromiseSet>::new();

        for size in 1..=max_size {
            let mut candidates = Vec::new();
            collect_combinations(
                &domain_ids,
                0,
                size,
                &mut Vec::new(),
                &mut candidates,
            );

            for candidate in candidates {
                if minimal
                    .iter()
                    .any(|known| is_subset(&known.domains, &candidate))
                {
                    continue;
                }

                let selected = candidate.iter().copied().collect::<BTreeSet<_>>();
                let compromised = self
                    .control_domain_bindings
                    .iter()
                    .filter(|(_, actor_domains)| {
                        actor_domains.iter().any(|domain| selected.contains(domain))
                    })
                    .map(|(actor, _)| *actor)
                    .collect::<Vec<_>>();
                let result = self.evaluate(&compromised)?;
                if result.exposes(secret) {
                    minimal.push(MinimalControlDomainCompromiseSet {
                        domains: candidate,
                    });
                }
            }
        }

        Ok(minimal)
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

    const V1: ActorId = ActorId(1);
    const V2: ActorId = ActorId(2);
    const V3: ActorId = ActorId(3);
    const V4: ActorId = ActorId(4);
    const PLAYER: ActorId = ActorId(10);
    const PROVER: ActorId = ActorId(11);
    const ENCLAVE: ActorId = ActorId(12);
    const HOST: ActorId = ActorId(13);
    const SECRET: SecretId = SecretId(1);

    fn actors() -> Vec<Actor> {
        vec![
            actor(V1, ActorKind::Validator, "validator-1"),
            actor(V2, ActorKind::Validator, "validator-2"),
            actor(V3, ActorKind::Validator, "validator-3"),
            actor(V4, ActorKind::Validator, "validator-4"),
            actor(PLAYER, ActorKind::Player, "state-owner-player"),
            actor(PROVER, ActorKind::Prover, "proof-prover"),
            actor(ENCLAVE, ActorKind::Enclave, "protected-enclave"),
            actor(HOST, ActorKind::Host, "untrusted-host"),
        ]
    }

    fn actor(id: ActorId, kind: ActorKind, label: &str) -> Actor {
        Actor {
            id,
            kind,
            label: label.to_owned(),
        }
    }

    fn secret(threshold: Option<usize>) -> SecretDefinition {
        SecretDefinition {
            id: SECRET,
            label: "hidden-opponent-position".to_owned(),
            share_reconstruction_threshold: threshold,
        }
    }

    fn entry(actor: ActorId, form: KnowledgeForm) -> KnowledgeEntry {
        KnowledgeEntry {
            actor,
            secret: SECRET,
            form,
        }
    }

    fn control_domain(id: u16, label: &str) -> ControlDomain {
        ControlDomain {
            id: ControlDomainId(id),
            label: label.to_owned(),
        }
    }

    fn binding(actor: ActorId, domain: u16) -> ActorControlBinding {
        ActorControlBinding {
            actor,
            domain: ControlDomainId(domain),
        }
    }

    fn plaintext_replication() -> ExposureModel {
        let knowledge = [V1, V2, V3, V4, PLAYER]
            .into_iter()
            .map(|id| entry(id, KnowledgeForm::Plaintext));
        ExposureModel::new(actors(), vec![secret(None)], knowledge)
            .expect("plaintext profile is structurally valid")
    }

    fn mpc_sharing() -> ExposureModel {
        let knowledge = [
            entry(V1, KnowledgeForm::SecretShare),
            entry(V2, KnowledgeForm::SecretShare),
            entry(V3, KnowledgeForm::SecretShare),
            entry(V4, KnowledgeForm::SecretShare),
            entry(PLAYER, KnowledgeForm::Plaintext),
        ];
        ExposureModel::new(actors(), vec![secret(Some(2))], knowledge)
            .expect("2-of-4 share profile is structurally valid")
    }

    fn zk_verification() -> ExposureModel {
        let knowledge = [
            entry(V1, KnowledgeForm::Commitment),
            entry(V2, KnowledgeForm::Commitment),
            entry(V3, KnowledgeForm::Commitment),
            entry(V4, KnowledgeForm::Commitment),
            entry(V1, KnowledgeForm::DeclaredZeroKnowledgeProof),
            entry(V2, KnowledgeForm::DeclaredZeroKnowledgeProof),
            entry(V3, KnowledgeForm::DeclaredZeroKnowledgeProof),
            entry(V4, KnowledgeForm::DeclaredZeroKnowledgeProof),
            entry(PROVER, KnowledgeForm::Plaintext),
        ];
        ExposureModel::new(actors(), vec![secret(None)], knowledge)
            .expect("ZK profile is structurally valid")
    }

    fn tee_isolation() -> ExposureModel {
        let knowledge = [
            entry(ENCLAVE, KnowledgeForm::Plaintext),
            entry(HOST, KnowledgeForm::Attestation),
            entry(V1, KnowledgeForm::Commitment),
            entry(V2, KnowledgeForm::Commitment),
            entry(V3, KnowledgeForm::Commitment),
            entry(V4, KnowledgeForm::Commitment),
        ];
        ExposureModel::new(actors(), vec![secret(None)], knowledge)
            .expect("TEE profile is structurally valid")
    }

    #[test]
    fn plaintext_replication_exposes_hidden_state_to_any_validator() {
        let model = plaintext_replication();
        for validator in [V1, V2, V3, V4] {
            let result = model.evaluate(&[validator]).expect("known validator");
            assert!(result.direct_plaintext_secrets.contains(&SECRET));
            assert!(result.exposes(SECRET));
        }

        let cuts = model
            .minimal_validator_compromise_sets(SECRET, 1)
            .expect("four validators fit the bounded search");
        assert_eq!(cuts.len(), 4);
        assert!(cuts.iter().any(|cut| cut.actors == vec![V1]));
        assert!(cuts.iter().any(|cut| cut.actors == vec![V2]));
        assert!(cuts.iter().any(|cut| cut.actors == vec![V3]));
        assert!(cuts.iter().any(|cut| cut.actors == vec![V4]));
    }

    #[test]
    fn one_byzantine_validator_share_does_not_reconstruct_two_of_four_secret() {
        let model = mpc_sharing();
        let result = model.evaluate(&[V1]).expect("known validator");

        assert!(!result.exposes(SECRET));
        assert_eq!(result.unreconstructed_secrets, [SECRET].into_iter().collect());
        assert!(model
            .minimal_validator_compromise_sets(SECRET, 1)
            .expect("bounded search")
            .is_empty());
    }

    #[test]
    fn two_colluding_validators_reconstruct_two_of_four_secret() {
        let model = mpc_sharing();
        let result = model.evaluate(&[V1, V2]).expect("known validators");

        assert!(!result.direct_plaintext_secrets.contains(&SECRET));
        assert!(result
            .share_reconstructed_secrets
            .contains(&SECRET));
        let cuts = model
            .minimal_validator_compromise_sets(SECRET, 2)
            .expect("bounded search");
        assert_eq!(cuts.len(), 6);
        assert!(cuts.iter().any(|cut| cut.actors == vec![V1, V2]));
        assert!(cuts.iter().any(|cut| cut.actors == vec![V3, V4]));
    }

    #[test]
    fn declared_zk_proof_and_commitments_do_not_give_validators_the_witness() {
        let model = zk_verification();
        let all_validators = [V1, V2, V3, V4];
        let result = model
            .evaluate(&all_validators)
            .expect("all validators exist");

        assert!(!result.exposes(SECRET));
        assert!(model
            .minimal_validator_compromise_sets(SECRET, 4)
            .expect("bounded search")
            .is_empty());

        let prover = model.evaluate(&[PROVER]).expect("prover exists");
        assert!(prover.direct_plaintext_secrets.contains(&SECRET));
    }

    #[test]
    fn tee_moves_the_plaintext_trust_boundary_into_the_enclave() {
        let model = tee_isolation();

        let host = model.evaluate(&[HOST]).expect("host exists");
        assert!(!host.exposes(SECRET));

        let validators = model
            .evaluate(&[V1, V2, V3, V4])
            .expect("validators exist");
        assert!(!validators.exposes(SECRET));

        let enclave = model.evaluate(&[ENCLAVE]).expect("enclave exists");
        assert!(enclave.direct_plaintext_secrets.contains(&SECRET));
    }

    #[test]
    fn public_projection_is_not_mistaken_for_full_plaintext() {
        let model = ExposureModel::new(
            actors(),
            vec![secret(None)],
            [entry(V1, KnowledgeForm::PublicProjection)],
        )
        .expect("projection fixture");
        let result = model.evaluate(&[V1]).expect("validator exists");
        assert!(!result.exposes(SECRET));
    }

    #[test]
    fn duplicate_and_unknown_knowledge_bindings_are_rejected() {
        let duplicate = entry(V1, KnowledgeForm::Plaintext);
        assert_eq!(
            ExposureModel::new(
                actors(),
                vec![secret(None)],
                [duplicate, duplicate]
            ),
            Err(ModelError::DuplicateKnowledgeEntry(duplicate))
        );

        assert_eq!(
            ExposureModel::new(
                actors(),
                vec![secret(None)],
                [entry(ActorId(999), KnowledgeForm::Plaintext)]
            ),
            Err(ModelError::UnknownActor(ActorId(999)))
        );

        assert_eq!(
            ExposureModel::new(
                actors(),
                vec![secret(None)],
                [KnowledgeEntry {
                    actor: V1,
                    secret: SecretId(999),
                    form: KnowledgeForm::Plaintext,
                }]
            ),
            Err(ModelError::UnknownSecret(SecretId(999)))
        );
    }

    #[test]
    fn share_threshold_must_not_exceed_distinct_share_holders() {
        assert_eq!(
            ExposureModel::new(
                actors(),
                vec![secret(Some(2))],
                [entry(V1, KnowledgeForm::SecretShare)]
            ),
            Err(ModelError::ThresholdExceedsShareHolders {
                secret: SECRET,
                threshold: 2,
                share_holders: 1,
            })
        );
    }

    #[test]
    fn player_retains_own_plaintext_without_exposing_it_to_a_single_validator() {
        let model = mpc_sharing();
        let player = model.evaluate(&[PLAYER]).expect("player exists");
        assert!(player.direct_plaintext_secrets.contains(&SECRET));

        let validator = model.evaluate(&[V1]).expect("validator exists");
        assert!(!validator.exposes(SECRET));
    }

    #[test]
    fn zero_share_threshold_is_rejected() {
        assert_eq!(
            ExposureModel::new(
                actors(),
                vec![secret(Some(0))],
                [
                    entry(V1, KnowledgeForm::SecretShare),
                    entry(V2, KnowledgeForm::SecretShare),
                ]
            ),
            Err(ModelError::InvalidShareThreshold(SECRET))
        );
    }

    #[test]
    fn share_entries_require_an_explicit_reconstruction_threshold() {
        assert_eq!(
            ExposureModel::new(
                actors(),
                vec![secret(None)],
                [entry(V1, KnowledgeForm::SecretShare)]
            ),
            Err(ModelError::SecretShareWithoutThreshold(SECRET))
        );
    }

    #[test]
    fn adversary_cannot_count_the_same_actor_twice() {
        let model = plaintext_replication();
        assert_eq!(
            model.evaluate(&[V1, V1]),
            Err(ModelError::DuplicateAdversaryActor(V1))
        );
    }

    #[test]
    fn independent_operator_domains_need_two_compromises_for_two_of_four_shares() {
        let model = mpc_sharing()
            .with_control_domains(
                vec![
                    control_domain(1, "operator-a"),
                    control_domain(2, "operator-b"),
                    control_domain(3, "operator-c"),
                    control_domain(4, "operator-d"),
                ],
                [
                    binding(V1, 1),
                    binding(V2, 2),
                    binding(V3, 3),
                    binding(V4, 4),
                ],
            )
            .expect("all validators have separate declared operator domains");

        let cuts = model
            .minimal_control_domain_compromise_sets(SECRET, 2)
            .expect("four control domains fit the bounded search");
        assert_eq!(cuts.len(), 6);
        assert!(cuts.iter().all(|cut| cut.domains.len() == 2));
        assert!(cuts.iter().any(|cut| {
            cut.domains == vec![ControlDomainId(1), ControlDomainId(2)]
        }));
    }

    #[test]
    fn one_operator_compromising_two_validator_keys_reconstructs_two_of_four_shares() {
        let model = mpc_sharing()
            .with_control_domains(
                vec![
                    control_domain(1, "shared-operator-a-b"),
                    control_domain(2, "operator-c"),
                    control_domain(3, "operator-d"),
                ],
                [
                    binding(V1, 1),
                    binding(V2, 1),
                    binding(V3, 2),
                    binding(V4, 3),
                ],
            )
            .expect("shared validator control is explicit");

        let result = model
            .evaluate(&[V1, V2])
            .expect("the two validator identities exist");
        assert!(result.share_reconstructed_secrets.contains(&SECRET));

        let cuts = model
            .minimal_control_domain_compromise_sets(SECRET, 2)
            .expect("three control domains fit the bounded search");
        assert_eq!(cuts.len(), 2);
        assert!(cuts.iter().any(|cut| cut.domains == vec![ControlDomainId(1)]));
        assert!(cuts.iter().any(|cut| {
            cut.domains == vec![ControlDomainId(2), ControlDomainId(3)]
        }));
    }

    #[test]
    fn unresolved_shared_control_domain_is_grouped_as_one_compromise() {
        let model = mpc_sharing()
            .with_control_domains(
                vec![
                    control_domain(1, "unknown shared beneficial owner or signing service"),
                    control_domain(2, "operator-c"),
                    control_domain(3, "operator-d"),
                ],
                [
                    binding(V1, 1),
                    binding(V2, 1),
                    binding(V3, 2),
                    binding(V4, 3),
                ],
            )
            .expect("unknown shared domain is conservatively represented");

        let cuts = model
            .minimal_control_domain_compromise_sets(SECRET, 1)
            .expect("three control domains fit the bounded search");
        assert_eq!(cuts.len(), 1);
        assert_eq!(cuts[0].domains, vec![ControlDomainId(1)]);
    }

    #[test]
    fn control_domain_profile_rejects_unmapped_validators() {
        assert_eq!(
            mpc_sharing().with_control_domains(
                vec![
                    control_domain(1, "operator-a"),
                    control_domain(2, "operator-b"),
                    control_domain(3, "operator-c"),
                ],
                [
                    binding(V1, 1),
                    binding(V2, 2),
                    binding(V3, 3),
                ],
            ),
            Err(ModelError::UnmappedValidatorControlDomain(V4))
        );
    }

    #[test]
    fn control_domain_bindings_reject_unknown_and_duplicate_relationships() {
        let base = mpc_sharing();
        assert_eq!(
            base.clone().with_control_domains(
                vec![control_domain(1, "operator-a")],
                [binding(ActorId(999), 1)],
            ),
            Err(ModelError::UnknownActor(ActorId(999)))
        );

        assert_eq!(
            base.clone().with_control_domains(
                vec![control_domain(1, "operator-a")],
                [binding(V1, 99)],
            ),
            Err(ModelError::UnknownControlDomain(ControlDomainId(99)))
        );

        assert_eq!(
            base.with_control_domains(
                vec![control_domain(1, "operator-a")],
                [binding(V1, 1), binding(V1, 1)],
            ),
            Err(ModelError::DuplicateActorControlBinding(binding(V1, 1)))
        );
    }

    #[test]
    fn minimal_control_domain_search_is_bounded_to_twenty_domains() {
        let model = mpc_sharing()
            .with_control_domains(
                (1..=21)
                    .map(|id| control_domain(id, "declared-domain"))
                    .collect(),
                [
                    binding(V1, 1),
                    binding(V2, 2),
                    binding(V3, 3),
                    binding(V4, 4),
                ],
            )
            .expect("the profile may declare 21 control domains");

        assert_eq!(
            model.minimal_control_domain_compromise_sets(SECRET, 2),
            Err(ModelError::TooManyControlDomainsForEnumeration {
                domains: 21,
                maximum: 20
            })
        );
    }

    #[test]
    fn shared_build_domain_compromises_every_validator_share_holder() {
        let model = mpc_sharing()
            .with_control_domains(
                vec![
                    control_domain(1, "operator-a"),
                    control_domain(2, "operator-b"),
                    control_domain(3, "operator-c"),
                    control_domain(4, "operator-d"),
                    control_domain(5, "shared-build-release"),
                ],
                [
                    binding(V1, 1),
                    binding(V1, 5),
                    binding(V2, 2),
                    binding(V2, 5),
                    binding(V3, 3),
                    binding(V3, 5),
                    binding(V4, 4),
                    binding(V4, 5),
                ],
            )
            .expect("operator and shared build dependencies are declared");

        let cuts = model
            .minimal_control_domain_compromise_sets(SECRET, 2)
            .expect("five domains fit the bounded search");
        assert_eq!(cuts.len(), 7);
        assert!(cuts.iter().any(|cut| cut.domains == vec![ControlDomainId(5)]));
        assert_eq!(cuts.iter().filter(|cut| cut.domains.len() == 2).count(), 6);
    }

    #[test]
    fn duplicate_control_domain_ids_are_rejected() {
        let model = mpc_sharing();
        assert_eq!(
            model.with_control_domains(
                vec![
                    control_domain(1, "operator-a"),
                    control_domain(1, "duplicate-operator-id"),
                ],
                [
                    binding(V1, 1),
                    binding(V2, 1),
                    binding(V3, 1),
                    binding(V4, 1),
                ],
            ),
            Err(ModelError::DuplicateControlDomain(ControlDomainId(1)))
        );
    }

    #[test]
    fn minimal_control_domain_search_is_bounded_to_twenty_domains() {
        let model = mpc_sharing()
            .with_control_domains(
                (1..=21)
                    .map(|id| control_domain(id, "declared-domain"))
                    .collect(),
                [
                    binding(V1, 1),
                    binding(V2, 2),
                    binding(V3, 3),
                    binding(V4, 4),
                ],
            )
            .expect("the profile may declare 21 domains");
        assert_eq!(
            model.minimal_control_domain_compromise_sets(SECRET, 2),
            Err(ModelError::TooManyControlDomainsForEnumeration {
                domains: 21,
                maximum: 20
            })
        );
    }

    #[test]
    fn minimal_validator_compromise_search_is_bounded_to_twenty_actors() {
        let mut actors = actors();
        for id in 20..=36 {
            actors.push(actor(
                ActorId(id),
                ActorKind::Validator,
                "additional-validator",
            ));
        }
        let mut knowledge = Vec::new();
        for actor in &actors {
            if actor.kind == ActorKind::Validator {
                knowledge.push(entry(actor.id, KnowledgeForm::Plaintext));
            }
        }
        let model = ExposureModel::new(actors, vec![secret(None)], knowledge)
            .expect("fixture contains unique actors");
        assert_eq!(
            model.minimal_validator_compromise_sets(SECRET, 1),
            Err(ModelError::TooManyValidatorsForEnumeration {
                validators: 21,
                maximum: 20
            })
        );
    }
}
