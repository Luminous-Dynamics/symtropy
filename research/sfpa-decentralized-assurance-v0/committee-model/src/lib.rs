//! FAS-003 bounded committee model.
//!
//! This is an abstract research model, not a network protocol. It intentionally
//! contains no cryptography, I/O, timers, consensus implementation, or external
//! dependencies. Its purpose is to make the four-validator / one-fault safety
//! assumptions executable and reviewable.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

pub type ShardId = u32;
pub type Epoch = u64;
pub type PlayerId = u32;

const MAX_SCORE_DELTA_PER_INTENT: i64 = 10;

/// Stable identity in this model only. Production identity/key binding is out of
/// scope and must not reuse this integer as a security credential.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ValidatorId(pub u16);

/// The consensus slot is a shard-local position in one authority epoch.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Slot {
    pub shard: ShardId,
    pub epoch: Epoch,
    pub height: u64,
}

/// The intentionally tiny deterministic state machine used as an oracle.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GameState {
    pub height: u64,
    pub score: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    AddScore(i64),
}

/// Player intent is data, not proof of human origin or endpoint integrity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Intent {
    pub player: PlayerId,
    pub sequence: u64,
    pub command: Command,
}

/// Context fields bound into the toy proposal. Production wire encoding and
/// cryptographic authentication remain separate requirements.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProposalContext {
    pub proposer: ValidatorId,
    pub shard: ShardId,
    pub epoch: Epoch,
    pub prior_state: GameState,
    pub player: PlayerId,
    pub intent_sequence: u64,
    pub ruleset_digest: [u8; 32],
    pub execution_profile_digest: [u8; 32],
}

/// Every field is bound by equality in this model. A production wire format
/// still needs canonical serialization and domain-separated cryptographic
/// digests before signatures can safely cover this tuple.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proposal {
    pub proposer: ValidatorId,
    pub slot: Slot,
    pub intent: Intent,
    pub prior_state: GameState,
    pub resulting_state: GameState,
    pub ruleset_digest: [u8; 32],
    pub execution_profile_digest: [u8; 32],
}

impl Proposal {
    /// Construct a valid toy score transition from a prior state.
    pub fn score_update(context: ProposalContext, delta: i64) -> Option<Self> {
        let height = context.prior_state.height.checked_add(1)?;
        let score = context.prior_state.score.checked_add(delta)?;
        Some(Self {
            proposer: context.proposer,
            slot: Slot {
                shard: context.shard,
                epoch: context.epoch,
                height,
            },
            intent: Intent {
                player: context.player,
                sequence: context.intent_sequence,
                command: Command::AddScore(delta),
            },
            prior_state: context.prior_state,
            resulting_state: GameState { height, score },
            ruleset_digest: context.ruleset_digest,
            execution_profile_digest: context.execution_profile_digest,
        })
    }
}

/// Immutable membership and fault-budget snapshot for one shard and epoch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Committee {
    shard: ShardId,
    epoch: Epoch,
    members: BTreeSet<ValidatorId>,
    byzantine: BTreeSet<ValidatorId>,
    fault_budget: usize,
    quorum: usize,
}

impl Committee {
    /// Construct an n = 3f + 1 committee with at most f modeled Byzantine
    /// identities. Duplicate identities and out-of-committee Byzantine IDs are
    /// rejected rather than silently normalized.
    pub fn new(
        shard: ShardId,
        epoch: Epoch,
        members: &[ValidatorId],
        byzantine: &[ValidatorId],
        fault_budget: usize,
    ) -> Result<Self, ModelError> {
        let expected_members = fault_budget
            .checked_mul(3)
            .and_then(|value| value.checked_add(1))
            .ok_or(ModelError::InvalidCommitteeShape {
                members: members.len(),
                fault_budget,
            })?;

        if members.len() != expected_members {
            return Err(ModelError::InvalidCommitteeShape {
                members: members.len(),
                fault_budget,
            });
        }

        let member_set: BTreeSet<_> = members.iter().copied().collect();
        if member_set.len() != members.len() {
            return Err(ModelError::DuplicateMember);
        }

        let byzantine_set: BTreeSet<_> = byzantine.iter().copied().collect();
        if byzantine_set.len() != byzantine.len() {
            return Err(ModelError::DuplicateByzantineMember);
        }
        if byzantine_set.len() > fault_budget {
            return Err(ModelError::TooManyByzantine {
                actual: byzantine_set.len(),
                allowed: fault_budget,
            });
        }
        if byzantine_set.iter().any(|id| !member_set.contains(id)) {
            return Err(ModelError::ByzantineNotMember);
        }

        let quorum = fault_budget
            .checked_mul(2)
            .and_then(|value| value.checked_add(1))
            .ok_or(ModelError::InvalidCommitteeShape {
                members: members.len(),
                fault_budget,
            })?;

        Ok(Self {
            shard,
            epoch,
            members: member_set,
            byzantine: byzantine_set,
            fault_budget,
            quorum,
        })
    }

    pub fn shard(&self) -> ShardId {
        self.shard
    }

    pub fn epoch(&self) -> Epoch {
        self.epoch
    }

    pub fn fault_budget(&self) -> usize {
        self.fault_budget
    }

    pub fn quorum(&self) -> usize {
        self.quorum
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    pub fn contains(&self, id: ValidatorId) -> bool {
        self.members.contains(&id)
    }

    fn is_byzantine(&self, id: ValidatorId) -> bool {
        self.byzantine.contains(&id)
    }
}

/// In-memory stand-in for an authenticated validator vote.
///
/// The fields are private so callers can only obtain a vote from this model's
/// `cast_vote` method. This does not replace a cryptographic signature.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Vote {
    signer: ValidatorId,
    proposal: Proposal,
}

impl Vote {
    pub fn signer(&self) -> ValidatorId {
        self.signer
    }

    pub fn proposal(&self) -> &Proposal {
        &self.proposal
    }
}

/// A collection of votes. Validation occurs only in `Model::finalize`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    votes: Vec<Vote>,
}

impl Certificate {
    pub fn from_votes(votes: Vec<Vote>) -> Self {
        Self { votes }
    }

    pub fn vote_count(&self) -> usize {
        self.votes.len()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelError {
    InvalidCommitteeShape { members: usize, fault_budget: usize },
    DuplicateMember,
    DuplicateByzantineMember,
    TooManyByzantine { actual: usize, allowed: usize },
    ByzantineNotMember,
    UnknownValidator(ValidatorId),
    InvalidProposer(ValidatorId),
    WrongShard { expected: ShardId, actual: ShardId },
    WrongEpoch { expected: Epoch, actual: Epoch },
    WrongRuleset,
    WrongExecutionProfile,
    StaleState,
    InvalidIntentSequence { expected: u64, actual: u64 },
    IntentNotAdmitted,
    IntentMismatch,
    AlreadyAdmitted,
    InvalidTransition,
    EquivocationPrevented(ValidatorId),
    EmptyCertificate,
    ConflictingVotes,
    DuplicateSigner(ValidatorId),
    InsufficientQuorum { required: usize, actual: usize },
    ConflictingFinality,
    AlreadyFinalized,
}

/// Deterministic committee state machine. This models safety, not a network
/// protocol or liveness under partial synchrony.
pub struct Model {
    committee: Committee,
    state: GameState,
    ruleset_digest: [u8; 32],
    execution_profile_digest: [u8; 32],
    last_intent_sequence: BTreeMap<PlayerId, u64>,
    admitted_intents: BTreeMap<(PlayerId, u64), Intent>,
    honest_votes: BTreeMap<Slot, Proposal>,
    finalized: BTreeMap<Slot, Proposal>,
}

impl Model {
    pub fn new(
        committee: Committee,
        ruleset_digest: [u8; 32],
        execution_profile_digest: [u8; 32],
    ) -> Self {
        Self {
            committee,
            state: GameState::default(),
            ruleset_digest,
            execution_profile_digest,
            last_intent_sequence: BTreeMap::new(),
            admitted_intents: BTreeMap::new(),
            honest_votes: BTreeMap::new(),
            finalized: BTreeMap::new(),
        }
    }

    pub fn committee(&self) -> &Committee {
        &self.committee
    }

    pub fn state(&self) -> GameState {
        self.state
    }

    pub fn finalized_count(&self) -> usize {
        self.finalized.len()
    }

    /// Record intent at the model's input boundary. This models prior
    /// authentication/admission as a fixture; it does not verify a client
    /// signature. A proposer cannot substitute another command for the same
    /// player/sequence after this intent has been admitted.
    pub fn admit_intent(&mut self, intent: Intent) -> Result<(), ModelError> {
        let last_sequence = self
            .last_intent_sequence
            .get(&intent.player)
            .copied()
            .unwrap_or(0);
        let expected_sequence =
            last_sequence
                .checked_add(1)
                .ok_or(ModelError::InvalidIntentSequence {
                    expected: u64::MAX,
                    actual: intent.sequence,
                })?;
        if intent.sequence != expected_sequence {
            return Err(ModelError::InvalidIntentSequence {
                expected: expected_sequence,
                actual: intent.sequence,
            });
        }

        let key = (intent.player, intent.sequence);
        match self.admitted_intents.get(&key) {
            Some(existing) if existing == &intent => Err(ModelError::AlreadyAdmitted),
            Some(_) => Err(ModelError::IntentMismatch),
            None => {
                self.admitted_intents.insert(key, intent);
                Ok(())
            }
        }
    }

    /// Model one validator's vote.
    ///
    /// Honest validators independently validate the full transition and lock
    /// one proposal per slot. Byzantine validators may equivocate or vote for
    /// invalid transitions, subject to the committee membership/epoch envelope.
    pub fn cast_vote(
        &mut self,
        signer: ValidatorId,
        proposal: &Proposal,
    ) -> Result<Vote, ModelError> {
        if !self.committee.contains(signer) {
            return Err(ModelError::UnknownValidator(signer));
        }
        self.validate_route(proposal)?;

        if !self.committee.is_byzantine(signer) {
            self.validate_transition(proposal)?;
            match self.honest_votes.get(&proposal.slot) {
                Some(existing) if existing != proposal => {
                    return Err(ModelError::EquivocationPrevented(signer));
                }
                Some(_) => {}
                None => {
                    self.honest_votes.insert(proposal.slot, proposal.clone());
                }
            }
        }

        Ok(Vote {
            signer,
            proposal: proposal.clone(),
        })
    }

    /// Independently validate a certificate and advance the modeled state.
    ///
    /// A certificate must contain a quorum of distinct committee identities
    /// voting for exactly the same proposal. The finalizer re-executes the
    /// transition checks rather than trusting the proposer or vote count.
    pub fn finalize(&mut self, certificate: Certificate) -> Result<(), ModelError> {
        let first_vote = certificate
            .votes
            .first()
            .ok_or(ModelError::EmptyCertificate)?;
        let proposal = first_vote.proposal.clone();
        self.validate_route(&proposal)?;

        let mut signers = BTreeSet::new();
        for vote in &certificate.votes {
            if !self.committee.contains(vote.signer) {
                return Err(ModelError::UnknownValidator(vote.signer));
            }
            if vote.proposal != proposal {
                return Err(ModelError::ConflictingVotes);
            }
            if !signers.insert(vote.signer) {
                return Err(ModelError::DuplicateSigner(vote.signer));
            }
        }

        if signers.len() < self.committee.quorum() {
            return Err(ModelError::InsufficientQuorum {
                required: self.committee.quorum(),
                actual: signers.len(),
            });
        }

        if let Some(existing) = self.finalized.get(&proposal.slot) {
            return if existing == &proposal {
                Err(ModelError::AlreadyFinalized)
            } else {
                Err(ModelError::ConflictingFinality)
            };
        }

        self.validate_transition(&proposal)?;
        self.state = proposal.resulting_state;
        self.last_intent_sequence
            .insert(proposal.intent.player, proposal.intent.sequence);
        self.admitted_intents
            .remove(&(proposal.intent.player, proposal.intent.sequence));
        self.finalized.insert(proposal.slot, proposal);
        Ok(())
    }

    fn validate_route(&self, proposal: &Proposal) -> Result<(), ModelError> {
        if proposal.slot.shard != self.committee.shard() {
            return Err(ModelError::WrongShard {
                expected: self.committee.shard(),
                actual: proposal.slot.shard,
            });
        }
        if proposal.slot.epoch != self.committee.epoch() {
            return Err(ModelError::WrongEpoch {
                expected: self.committee.epoch(),
                actual: proposal.slot.epoch,
            });
        }
        if !self.committee.contains(proposal.proposer) {
            return Err(ModelError::InvalidProposer(proposal.proposer));
        }
        Ok(())
    }

    fn validate_transition(&self, proposal: &Proposal) -> Result<(), ModelError> {
        self.validate_route(proposal)?;

        if proposal.ruleset_digest != self.ruleset_digest {
            return Err(ModelError::WrongRuleset);
        }
        if proposal.execution_profile_digest != self.execution_profile_digest {
            return Err(ModelError::WrongExecutionProfile);
        }
        if proposal.prior_state != self.state {
            return Err(ModelError::StaleState);
        }

        let expected_height = self
            .state
            .height
            .checked_add(1)
            .ok_or(ModelError::InvalidTransition)?;
        if proposal.slot.height != expected_height
            || proposal.resulting_state.height != expected_height
        {
            return Err(ModelError::InvalidTransition);
        }

        let last_sequence = self
            .last_intent_sequence
            .get(&proposal.intent.player)
            .copied()
            .unwrap_or(0);
        let expected_sequence =
            last_sequence
                .checked_add(1)
                .ok_or(ModelError::InvalidIntentSequence {
                    expected: u64::MAX,
                    actual: proposal.intent.sequence,
                })?;
        if proposal.intent.sequence != expected_sequence {
            return Err(ModelError::InvalidIntentSequence {
                expected: expected_sequence,
                actual: proposal.intent.sequence,
            });
        }

        match self
            .admitted_intents
            .get(&(proposal.intent.player, proposal.intent.sequence))
        {
            None => return Err(ModelError::IntentNotAdmitted),
            Some(admitted) if admitted != &proposal.intent => {
                return Err(ModelError::IntentMismatch);
            }
            Some(_) => {}
        }

        let Command::AddScore(delta) = proposal.intent.command;
        if !(-MAX_SCORE_DELTA_PER_INTENT..=MAX_SCORE_DELTA_PER_INTENT).contains(&delta) {
            return Err(ModelError::InvalidTransition);
        }
        let expected_score = self
            .state
            .score
            .checked_add(delta)
            .ok_or(ModelError::InvalidTransition)?;
        let expected_state = GameState {
            height: expected_height,
            score: expected_score,
        };
        if proposal.resulting_state != expected_state {
            return Err(ModelError::InvalidTransition);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHARD: ShardId = 7;
    const EPOCH: Epoch = 11;
    const RULESET: [u8; 32] = [0x11; 32];
    const EXECUTION: [u8; 32] = [0x22; 32];
    const HONEST: [ValidatorId; 3] = [ValidatorId(1), ValidatorId(2), ValidatorId(3)];
    const BYZANTINE: ValidatorId = ValidatorId(4);
    const HONEST_PAIRS: [[ValidatorId; 2]; 3] = [
        [ValidatorId(1), ValidatorId(2)],
        [ValidatorId(1), ValidatorId(3)],
        [ValidatorId(2), ValidatorId(3)],
    ];

    fn committee() -> Committee {
        Committee::new(
            SHARD,
            EPOCH,
            &[ValidatorId(1), ValidatorId(2), ValidatorId(3), BYZANTINE],
            &[BYZANTINE],
            1,
        )
        .expect("the four-validator / one-fault committee is valid")
    }

    fn model() -> Model {
        Model::new(committee(), RULESET, EXECUTION)
    }

    fn proposal(delta: i64) -> Proposal {
        proposal_for_player(99, delta)
    }

    fn proposal_for_player(player: PlayerId, delta: i64) -> Proposal {
        Proposal::score_update(
            ProposalContext {
                proposer: ValidatorId(1),
                shard: SHARD,
                epoch: EPOCH,
                prior_state: GameState::default(),
                player,
                intent_sequence: 1,
                ruleset_digest: RULESET,
                execution_profile_digest: EXECUTION,
            },
            delta,
        )
        .expect("test score update must not overflow")
    }

    fn admit(model: &mut Model, proposal: &Proposal) {
        model
            .admit_intent(proposal.intent)
            .expect("test fixture intent should be admitted once");
    }

    fn votes_from(model: &mut Model, proposal: &Proposal, signers: &[ValidatorId]) -> Vec<Vote> {
        signers
            .iter()
            .map(|signer| {
                model
                    .cast_vote(*signer, proposal)
                    .expect("the selected test validator should vote")
            })
            .collect()
    }

    #[test]
    fn committee_requires_n_equals_three_f_plus_one_and_unique_members() {
        assert!(matches!(
            Committee::new(SHARD, EPOCH, &[ValidatorId(1), ValidatorId(2)], &[], 1),
            Err(ModelError::InvalidCommitteeShape { .. })
        ));

        assert_eq!(
            Committee::new(
                SHARD,
                EPOCH,
                &[
                    ValidatorId(1),
                    ValidatorId(1),
                    ValidatorId(3),
                    ValidatorId(4)
                ],
                &[ValidatorId(4)],
                1
            )
            .unwrap_err(),
            ModelError::DuplicateMember
        );
    }

    #[test]
    fn committee_rejects_more_byzantine_members_than_its_fault_budget() {
        assert_eq!(
            Committee::new(
                SHARD,
                EPOCH,
                &[
                    ValidatorId(1),
                    ValidatorId(2),
                    ValidatorId(3),
                    ValidatorId(4)
                ],
                &[ValidatorId(3), ValidatorId(4)],
                1
            ),
            Err(ModelError::TooManyByzantine {
                actual: 2,
                allowed: 1
            })
        );
    }

    #[test]
    fn honest_validator_rejects_intent_that_was_not_admitted() {
        let mut model = model();
        let proposal = proposal(1);

        assert_eq!(
            model.cast_vote(ValidatorId(1), &proposal),
            Err(ModelError::IntentNotAdmitted)
        );
    }

    #[test]
    fn proposer_cannot_finalize_with_its_own_vote() {
        let mut model = model();
        let proposal = proposal(1);
        admit(&mut model, &proposal);
        let vote = model
            .cast_vote(ValidatorId(1), &proposal)
            .expect("proposer is a valid committee member");

        let result = model.finalize(Certificate::from_votes(vec![vote]));

        assert_eq!(
            result,
            Err(ModelError::InsufficientQuorum {
                required: 3,
                actual: 1
            })
        );
        assert_eq!(model.state(), GameState::default());
        assert_eq!(model.finalized_count(), 0);
    }

    #[test]
    fn minority_partition_cannot_finalize() {
        let mut model = model();
        let proposal = proposal(1);
        admit(&mut model, &proposal);
        let votes = votes_from(&mut model, &proposal, &[ValidatorId(1), ValidatorId(2)]);

        assert_eq!(
            model.finalize(Certificate::from_votes(votes)),
            Err(ModelError::InsufficientQuorum {
                required: 3,
                actual: 2
            })
        );
        assert_eq!(model.state(), GameState::default());
    }

    #[test]
    fn duplicate_signer_does_not_count_twice() {
        let mut model = model();
        let proposal = proposal(1);
        admit(&mut model, &proposal);
        let vote = model
            .cast_vote(ValidatorId(1), &proposal)
            .expect("first vote should be allowed");

        assert_eq!(
            model.finalize(Certificate::from_votes(vec![vote.clone(), vote])),
            Err(ModelError::DuplicateSigner(ValidatorId(1)))
        );
    }

    #[test]
    fn honest_validators_reject_invalid_transition_and_finalizer_reexecutes() {
        let mut model = model();
        let mut invalid = proposal(1);
        admit(&mut model, &invalid);
        invalid.resulting_state.score = 900;

        for signer in HONEST {
            assert_eq!(
                model.cast_vote(signer, &invalid),
                Err(ModelError::InvalidTransition)
            );
        }

        // Adversarial fixture: even if three identities appear in a certificate,
        // the independent finalizer must reject a transition that violates the
        // deterministic state machine. These in-memory votes are not signatures.
        let forged_for_test = Certificate::from_votes(
            [ValidatorId(1), ValidatorId(2), ValidatorId(3)]
                .into_iter()
                .map(|signer| Vote {
                    signer,
                    proposal: invalid.clone(),
                })
                .collect(),
        );

        assert_eq!(
            model.finalize(forged_for_test),
            Err(ModelError::InvalidTransition)
        );
        assert_eq!(model.state(), GameState::default());
    }

    #[test]
    fn proposer_cannot_substitute_a_different_command_for_an_admitted_intent() {
        let mut model = model();
        let admitted = proposal(1);
        admit(&mut model, &admitted);

        let substituted = proposal(2);
        assert_eq!(
            model.cast_vote(ValidatorId(1), &substituted),
            Err(ModelError::IntentMismatch)
        );
        assert_eq!(
            model.admit_intent(substituted.intent),
            Err(ModelError::IntentMismatch)
        );
    }

    #[test]
    fn honest_validator_will_not_equivocate_but_byzantine_validator_can() {
        let mut model = model();
        let first = proposal(1);
        let conflicting = proposal_for_player(100, 2);
        admit(&mut model, &first);
        admit(&mut model, &conflicting);

        model
            .cast_vote(ValidatorId(1), &first)
            .expect("first honest vote");
        assert_eq!(
            model.cast_vote(ValidatorId(1), &conflicting),
            Err(ModelError::EquivocationPrevented(ValidatorId(1)))
        );

        assert!(model.cast_vote(BYZANTINE, &first).is_ok());
        assert!(model.cast_vote(BYZANTINE, &conflicting).is_ok());
    }

    #[test]
    fn exhaustive_two_of_three_honest_quorum_intersections_block_conflicting_certificates() {
        // Each 3-of-4 certificate needs at least two of the three honest
        // validators. Every pair of two-element subsets of {1,2,3} intersects.
        // The one Byzantine validator (4) is allowed to sign both proposals.
        for first_pair in HONEST_PAIRS {
            for second_pair in HONEST_PAIRS {
                let mut model = model();
                let first = proposal(1);
                let conflicting = proposal_for_player(100, 2);
                admit(&mut model, &first);
                admit(&mut model, &conflicting);

                let mut first_votes = votes_from(&mut model, &first, &first_pair);
                first_votes.push(
                    model
                        .cast_vote(BYZANTINE, &first)
                        .expect("Byzantine may vote for the first proposal"),
                );

                let mut second_votes = Vec::new();
                for signer in second_pair {
                    match model.cast_vote(signer, &conflicting) {
                        Ok(vote) => second_votes.push(vote),
                        Err(ModelError::EquivocationPrevented(rejected)) if rejected == signer => {}
                        other => panic!("unexpected vote result: {other:?}"),
                    }
                }
                second_votes.push(
                    model
                        .cast_vote(BYZANTINE, &conflicting)
                        .expect("Byzantine may equivocate"),
                );

                assert_eq!(first_votes.len(), 3);
                assert!(second_votes.len() <= 2);

                let second_vote_count = second_votes.len();
                assert!(second_vote_count < 3);
                assert_eq!(
                    model.finalize(Certificate::from_votes(second_votes)),
                    Err(ModelError::InsufficientQuorum {
                        required: 3,
                        actual: second_vote_count
                    })
                );
                model
                    .finalize(Certificate::from_votes(first_votes))
                    .expect("the first valid quorum must finalize");
                assert_eq!(
                    model.state(),
                    GameState {
                        height: 1,
                        score: 1
                    }
                );
                assert_eq!(model.finalized_count(), 1);
            }
        }
    }

    #[test]
    fn non_member_and_wrong_epoch_are_rejected() {
        let mut model = model();
        let proposal = proposal(1);

        assert_eq!(
            model.cast_vote(ValidatorId(99), &proposal),
            Err(ModelError::UnknownValidator(ValidatorId(99)))
        );

        let mut stale_or_future = proposal;
        stale_or_future.slot.epoch = EPOCH + 1;
        assert_eq!(
            model.cast_vote(ValidatorId(1), &stale_or_future),
            Err(ModelError::WrongEpoch {
                expected: EPOCH,
                actual: EPOCH + 1
            })
        );
    }

    #[test]
    fn replayed_player_intent_sequence_is_rejected_after_finality() {
        let mut model = model();
        let first = proposal(1);
        admit(&mut model, &first);
        let mut votes = votes_from(&mut model, &first, &[ValidatorId(1), ValidatorId(2)]);
        votes.push(
            model
                .cast_vote(BYZANTINE, &first)
                .expect("Byzantine vote for first proposal"),
        );
        model
            .finalize(Certificate::from_votes(votes))
            .expect("valid first transition");

        let replay = Proposal::score_update(
            ProposalContext {
                proposer: ValidatorId(1),
                shard: SHARD,
                epoch: EPOCH,
                prior_state: model.state(),
                player: 99,
                intent_sequence: 1, // replay: the next required sequence is 2
                ruleset_digest: RULESET,
                execution_profile_digest: EXECUTION,
            },
            1,
        )
        .expect("second transition must not overflow");

        assert_eq!(
            model.cast_vote(ValidatorId(1), &replay),
            Err(ModelError::InvalidIntentSequence {
                expected: 2,
                actual: 1
            })
        );
    }

    #[test]
    fn valid_quorum_finalizes_and_identical_certificate_is_idempotently_detected() {
        let mut model = model();
        let proposal = proposal(3);
        admit(&mut model, &proposal);
        let mut votes = votes_from(&mut model, &proposal, &[ValidatorId(1), ValidatorId(2)]);
        votes.push(
            model
                .cast_vote(BYZANTINE, &proposal)
                .expect("Byzantine may vote for the valid transition"),
        );
        let certificate = Certificate::from_votes(votes);

        assert_eq!(model.finalize(certificate.clone()), Ok(()));
        assert_eq!(
            model.state(),
            GameState {
                height: 1,
                score: 3
            }
        );
        assert_eq!(
            model.finalize(certificate),
            Err(ModelError::AlreadyFinalized)
        );
    }
}
