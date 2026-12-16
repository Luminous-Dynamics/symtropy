//! Stateful FAS checkpoint-chain and authority-handover model.
//!
//! Cryptographic certificate verification is an upstream boundary represented
//! here by a typed receipt. This crate models state continuity, idempotency,
//! equivocation, indeterminate dependency handling and epoch fencing.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ValidatorId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Digest32(pub [u8; 32]);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct StreamId {
    pub network_id: [u8; 32],
    pub match_id: [u8; 16],
    pub shard_id: u32,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ConflictKey {
    stream: StreamId,
    epoch: u64,
    height: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenesisCheckpoint {
    pub stream: StreamId,
    pub authority_epoch: u64,
    pub height: u64,
    pub tick_end: u64,
    pub certificate_digest: Digest32,
    pub state_root: Digest32,
    pub validator_set_digest: Digest32,
    pub committee_size: usize,
    pub fault_budget: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Checkpoint {
    pub stream: StreamId,
    pub authority_epoch: u64,
    pub height: u64,
    pub tick_start: u64,
    pub tick_end: u64,
    pub parent_certificate_digest: Digest32,
    pub prior_state_root: Digest32,
    pub resulting_state_root: Digest32,
    pub validator_set_digest: Digest32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerificationReceipt {
    pub validator_set_digest: Digest32,
    pub committee_size: usize,
    pub fault_budget: usize,
    /// A vector is intentional: duplicates must be detectable at this
    /// trust boundary rather than erased by an upstream set conversion.
    pub signer_ids: Vec<ValidatorId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VerificationOutcome {
    Verified(VerificationReceipt),
    Invalid(InvalidCertificateReason),
    Indeterminate(MissingDependency),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InvalidCertificateReason {
    InvalidSignature,
    InvalidCanonicalEncoding,
    WrongRuleset,
    InvalidTransition,
    UnauthorizedMembership,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MissingDependency {
    GenesisAnchor,
    ValidatorManifest,
    PriorCertificate,
    PriorStateSnapshot,
    Ruleset,
    ExecutionProfile,
    DisclosureManifest,
    SuccessorSnapshot,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CertificateSubmission {
    pub checkpoint: Checkpoint,
    pub certificate_digest: Digest32,
    pub verification: VerificationOutcome,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RejectReason {
    InvalidCertificate(InvalidCertificateReason),
    InvalidCommitteeConfiguration {
        committee_size: usize,
        fault_budget: usize,
        minimum_size: usize,
    },
    DuplicateSigner(ValidatorId),
    TooManySigners {
        committee_size: usize,
        signer_count: usize,
    },
    InsufficientQuorum {
        required: usize,
        actual: usize,
    },
    WrongValidatorSet,
    StaleEpoch {
        active_epoch: u64,
        received_epoch: u64,
    },
    UnactivatedEpoch {
        active_epoch: u64,
        received_epoch: u64,
    },
    StaleHeight {
        current_height: u64,
        received_height: u64,
    },
    WrongParentCertificate,
    WrongPriorStateRoot,
    InvalidTickRange {
        start: u64,
        end: u64,
    },
    TickDiscontinuity {
        expected_start: u64,
        actual_start: u64,
    },
    InvalidHandover,
    SuccessorSnapshotInvalid,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SubmitDecision {
    Accepted {
        height: u64,
        certificate_digest: Digest32,
    },
    AlreadyAccepted {
        height: u64,
        certificate_digest: Digest32,
    },
    Rejected(RejectReason),
    Indeterminate(MissingDependency),
    SafetyViolation {
        epoch: u64,
        height: u64,
        accepted_digest: Digest32,
        conflicting_digest: Digest32,
    },
    Frozen,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamSnapshot {
    pub authority_epoch: u64,
    pub height: u64,
    pub tick_end: u64,
    pub certificate_digest: Digest32,
    pub state_root: Digest32,
    pub validator_set_digest: Digest32,
    pub committee_size: usize,
    pub fault_budget: usize,
    pub frozen: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SnapshotVerification {
    Verified {
        certificate_digest: Digest32,
        state_root: Digest32,
        successor_manifest_digest: Digest32,
    },
    Invalid,
    Indeterminate(MissingDependency),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HandoverCertificate {
    pub stream: StreamId,
    pub from_epoch: u64,
    pub to_epoch: u64,
    pub activation_height: u64,
    pub parent_certificate_digest: Digest32,
    pub parent_state_root: Digest32,
    pub successor_manifest_digest: Digest32,
    pub successor_committee_size: usize,
    pub successor_fault_budget: usize,
    /// Must be the result of verifying the old committee's handover votes.
    pub old_committee_verification: VerificationOutcome,
    /// Must be the result of replaying the last state snapshot under the
    /// successor execution/membership profile.
    pub successor_snapshot_verification: SnapshotVerification,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HandoverDecision {
    Activated {
        authority_epoch: u64,
        activation_height: u64,
        validator_set_digest: Digest32,
    },
    Rejected(RejectReason),
    Indeterminate(MissingDependency),
    Frozen,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StreamState {
    authority_epoch: u64,
    height: u64,
    tick_end: u64,
    certificate_digest: Digest32,
    state_root: Digest32,
    validator_set_digest: Digest32,
    committee_size: usize,
    fault_budget: usize,
    frozen: bool,
}

impl From<&StreamState> for StreamSnapshot {
    fn from(state: &StreamState) -> Self {
        Self {
            authority_epoch: state.authority_epoch,
            height: state.height,
            tick_end: state.tick_end,
            certificate_digest: state.certificate_digest,
            state_root: state.state_root,
            validator_set_digest: state.validator_set_digest,
            committee_size: state.committee_size,
            fault_budget: state.fault_budget,
            frozen: state.frozen,
        }
    }
}

#[derive(Default)]
pub struct FinalityLedger {
    streams: BTreeMap<StreamId, StreamState>,
    accepted: BTreeMap<ConflictKey, Digest32>,
}

impl FinalityLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a trusted genesis anchor. Trust-anchor authentication is
    /// outside this model and must be performed by the caller.
    pub fn register_genesis(
        &mut self,
        genesis: GenesisCheckpoint,
    ) -> Result<(), RejectReason> {
        validate_committee_shape(genesis.committee_size, genesis.fault_budget)?;
        if self.streams.contains_key(&genesis.stream) {
            return Err(RejectReason::InvalidHandover);
        }
        self.streams.insert(
            genesis.stream,
            StreamState {
                authority_epoch: genesis.authority_epoch,
                height: genesis.height,
                tick_end: genesis.tick_end,
                certificate_digest: genesis.certificate_digest,
                state_root: genesis.state_root,
                validator_set_digest: genesis.validator_set_digest,
                committee_size: genesis.committee_size,
                fault_budget: genesis.fault_budget,
                frozen: false,
            },
        );
        Ok(())
    }

    pub fn snapshot(&self, stream: StreamId) -> Option<StreamSnapshot> {
        self.streams.get(&stream).map(StreamSnapshot::from)
    }

    /// Submit a checkpoint after the upstream verifier has produced its
    /// typed verification outcome. Invalid and missing dependencies never
    /// advance the ledger.
    pub fn submit(&mut self, submission: CertificateSubmission) -> SubmitDecision {
        let stream_id = submission.checkpoint.stream;
        let Some(state) = self.streams.get(&stream_id) else {
            return SubmitDecision::Indeterminate(MissingDependency::GenesisAnchor);
        };
        if state.frozen {
            return SubmitDecision::Frozen;
        }

        let receipt = match submission.verification {
            VerificationOutcome::Invalid(reason) => {
                return SubmitDecision::Rejected(RejectReason::InvalidCertificate(reason));
            }
            VerificationOutcome::Indeterminate(missing) => {
                return SubmitDecision::Indeterminate(missing);
            }
            VerificationOutcome::Verified(receipt) => receipt,
        };

        if let Err(reason) = validate_receipt(&receipt) {
            return SubmitDecision::Rejected(reason);
        }
        if receipt.validator_set_digest != state.validator_set_digest
            || submission.checkpoint.validator_set_digest != state.validator_set_digest
        {
            return SubmitDecision::Rejected(RejectReason::WrongValidatorSet);
        }
        if receipt.committee_size != state.committee_size
            || receipt.fault_budget != state.fault_budget
        {
            return SubmitDecision::Rejected(RejectReason::WrongValidatorSet);
        }

        let checkpoint = &submission.checkpoint;
        let key = ConflictKey {
            stream: stream_id,
            epoch: checkpoint.authority_epoch,
            height: checkpoint.height,
        };
        if let Some(existing) = self.accepted.get(&key).copied() {
            if existing == submission.certificate_digest {
                return SubmitDecision::AlreadyAccepted {
                    height: checkpoint.height,
                    certificate_digest: existing,
                };
            }
            if let Some(current) = self.streams.get_mut(&stream_id) {
                current.frozen = true;
            }
            return SubmitDecision::SafetyViolation {
                epoch: checkpoint.authority_epoch,
                height: checkpoint.height,
                accepted_digest: existing,
                conflicting_digest: submission.certificate_digest,
            };
        }

        let Some(state) = self.streams.get(&stream_id) else {
            return SubmitDecision::Indeterminate(MissingDependency::GenesisAnchor);
        };
        if checkpoint.authority_epoch < state.authority_epoch {
            return SubmitDecision::Rejected(RejectReason::StaleEpoch {
                active_epoch: state.authority_epoch,
                received_epoch: checkpoint.authority_epoch,
            });
        }
        if checkpoint.authority_epoch > state.authority_epoch {
            return SubmitDecision::Rejected(RejectReason::UnactivatedEpoch {
                active_epoch: state.authority_epoch,
                received_epoch: checkpoint.authority_epoch,
            });
        }

        if checkpoint.height <= state.height {
            return SubmitDecision::Rejected(RejectReason::StaleHeight {
                current_height: state.height,
                received_height: checkpoint.height,
            });
        }
        if checkpoint.height > state.height.saturating_add(1) {
            return SubmitDecision::Indeterminate(MissingDependency::PriorCertificate);
        }
        if checkpoint.parent_certificate_digest != state.certificate_digest {
            return SubmitDecision::Rejected(RejectReason::WrongParentCertificate);
        }
        if checkpoint.prior_state_root != state.state_root {
            return SubmitDecision::Rejected(RejectReason::WrongPriorStateRoot);
        }
        if checkpoint.tick_end < checkpoint.tick_start {
            return SubmitDecision::Rejected(RejectReason::InvalidTickRange {
                start: checkpoint.tick_start,
                end: checkpoint.tick_end,
            });
        }
        let expected_tick = state.tick_end.saturating_add(1);
        if checkpoint.tick_start != expected_tick {
            return SubmitDecision::Rejected(RejectReason::TickDiscontinuity {
                expected_start: expected_tick,
                actual_start: checkpoint.tick_start,
            });
        }

        self.accepted.insert(key, submission.certificate_digest);
        if let Some(current) = self.streams.get_mut(&stream_id) {
            current.height = checkpoint.height;
            current.tick_end = checkpoint.tick_end;
            current.certificate_digest = submission.certificate_digest;
            current.state_root = checkpoint.resulting_state_root;
        }

        SubmitDecision::Accepted {
            height: checkpoint.height,
            certificate_digest: submission.certificate_digest,
        }
    }

    /// Activate a new authority epoch only after the old committee certifies
    /// the exact current tip and the successor independently verifies its
    /// snapshot under the new manifest. Handover is not a manifest write.
    pub fn apply_handover(&mut self, handover: HandoverCertificate) -> HandoverDecision {
        let Some(state) = self.streams.get(&handover.stream) else {
            return HandoverDecision::Indeterminate(MissingDependency::GenesisAnchor);
        };
        if state.frozen {
            return HandoverDecision::Frozen;
        }
        if handover.from_epoch != state.authority_epoch
            || handover.to_epoch != state.authority_epoch.saturating_add(1)
            || handover.activation_height != state.height.saturating_add(1)
            || handover.parent_certificate_digest != state.certificate_digest
            || handover.parent_state_root != state.state_root
        {
            return HandoverDecision::Rejected(RejectReason::InvalidHandover);
        }

        let old_receipt = match handover.old_committee_verification {
            VerificationOutcome::Invalid(reason) => {
                return HandoverDecision::Rejected(RejectReason::InvalidCertificate(reason));
            }
            VerificationOutcome::Indeterminate(missing) => {
                return HandoverDecision::Indeterminate(missing);
            }
            VerificationOutcome::Verified(receipt) => receipt,
        };
        if old_receipt.validator_set_digest != state.validator_set_digest
            || old_receipt.committee_size != state.committee_size
            || old_receipt.fault_budget != state.fault_budget
        {
            return HandoverDecision::Rejected(RejectReason::WrongValidatorSet);
        }
        if let Err(reason) = validate_receipt(&old_receipt) {
            return HandoverDecision::Rejected(reason);
        }
        if handover.successor_committee_size < committee_minimum(handover.successor_fault_budget)
        {
            return HandoverDecision::Rejected(RejectReason::InvalidCommitteeConfiguration {
                committee_size: handover.successor_committee_size,
                fault_budget: handover.successor_fault_budget,
                minimum_size: committee_minimum(handover.successor_fault_budget),
            });
        }

        match handover.successor_snapshot_verification {
            SnapshotVerification::Invalid => {
                return HandoverDecision::Rejected(RejectReason::SuccessorSnapshotInvalid);
            }
            SnapshotVerification::Indeterminate(missing) => {
                return HandoverDecision::Indeterminate(missing);
            }
            SnapshotVerification::Verified {
                certificate_digest,
                state_root,
                successor_manifest_digest,
            } => {
                if certificate_digest != state.certificate_digest
                    || state_root != state.state_root
                    || successor_manifest_digest != handover.successor_manifest_digest
                {
                    return HandoverDecision::Rejected(RejectReason::SuccessorSnapshotInvalid);
                }
            }
        }

        if handover.successor_manifest_digest == state.validator_set_digest {
            return HandoverDecision::Rejected(RejectReason::InvalidHandover);
        }

        let Some(current) = self.streams.get_mut(&handover.stream) else {
            return HandoverDecision::Indeterminate(MissingDependency::GenesisAnchor);
        };
        current.authority_epoch = handover.to_epoch;
        current.validator_set_digest = handover.successor_manifest_digest;
        current.committee_size = handover.successor_committee_size;
        current.fault_budget = handover.successor_fault_budget;

        HandoverDecision::Activated {
            authority_epoch: handover.to_epoch,
            activation_height: handover.activation_height,
            validator_set_digest: handover.successor_manifest_digest,
        }
    }
}

fn committee_minimum(fault_budget: usize) -> usize {
    fault_budget.saturating_mul(3).saturating_add(1)
}

fn validate_committee_shape(
    committee_size: usize,
    fault_budget: usize,
) -> Result<(), RejectReason> {
    let minimum = committee_minimum(fault_budget);
    if committee_size < minimum {
        return Err(RejectReason::InvalidCommitteeConfiguration {
            committee_size,
            fault_budget,
            minimum_size: minimum,
        });
    }
    Ok(())
}

fn validate_committee(
    committee_size: usize,
    fault_budget: usize,
    signer_count: usize,
) -> Result<(), RejectReason> {
    let minimum = committee_minimum(fault_budget);
    validate_committee_shape(committee_size, fault_budget)?;
    if signer_count > committee_size {
        return Err(RejectReason::TooManySigners {
            committee_size,
            signer_count,
        });
    }
    let quorum = fault_budget
        .checked_mul(2)
        .and_then(|value| value.checked_add(1))
        .ok_or(RejectReason::InvalidCommitteeConfiguration {
            committee_size,
            fault_budget,
            minimum_size: minimum,
        })?;
    if signer_count < quorum {
        return Err(RejectReason::InsufficientQuorum {
            required: quorum,
            actual: signer_count,
        });
    }
    Ok(())
}

fn validate_receipt(receipt: &VerificationReceipt) -> Result<(), RejectReason> {
    let mut signers = BTreeSet::new();
    for signer in &receipt.signer_ids {
        if !signers.insert(*signer) {
            return Err(RejectReason::DuplicateSigner(*signer));
        }
    }
    validate_committee(
        receipt.committee_size,
        receipt.fault_budget,
        signers.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const STREAM: StreamId = StreamId {
        network_id: [0x11; 32],
        match_id: [0x22; 16],
        shard_id: 7,
    };
    const MANIFEST_V1: Digest32 = Digest32([0x33; 32]);
    const MANIFEST_V2: Digest32 = Digest32([0x44; 32]);
    const GENESIS_CERT: Digest32 = Digest32([0x55; 32]);
    const GENESIS_ROOT: Digest32 = Digest32([0x66; 32]);

    fn genesis() -> GenesisCheckpoint {
        GenesisCheckpoint {
            stream: STREAM,
            authority_epoch: 1,
            height: 0,
            tick_end: 0,
            certificate_digest: GENESIS_CERT,
            state_root: GENESIS_ROOT,
            validator_set_digest: MANIFEST_V1,
            committee_size: 4,
            fault_budget: 1,
        }
    }

    fn receipt(manifest: Digest32, signers: &[u32]) -> VerificationOutcome {
        VerificationOutcome::Verified(VerificationReceipt {
            validator_set_digest: manifest,
            committee_size: 4,
            fault_budget: 1,
            signer_ids: signers.iter().copied().map(ValidatorId).collect(),
        })
    }

    fn checkpoint(
        height: u64,
        tick_start: u64,
        tick_end: u64,
        parent: Digest32,
        prior_root: Digest32,
        resulting_root: Digest32,
        _certificate_digest: Digest32,
        epoch: u64,
        manifest: Digest32,
    ) -> Checkpoint {
        Checkpoint {
            stream: STREAM,
            authority_epoch: epoch,
            height,
            tick_start,
            tick_end,
            parent_certificate_digest: parent,
            prior_state_root: prior_root,
            resulting_state_root: resulting_root,
            validator_set_digest: manifest,
        }
    }

    fn submission(checkpoint: Checkpoint, digest: Digest32) -> CertificateSubmission {
        let manifest = checkpoint.validator_set_digest;
        CertificateSubmission {
            checkpoint,
            certificate_digest: digest,
            verification: receipt(manifest, &[1, 2, 3]),
        }
    }

    fn ledger_with_genesis() -> FinalityLedger {
        let mut ledger = FinalityLedger::new();
        ledger.register_genesis(genesis()).expect("valid genesis");
        ledger
    }

    fn first_checkpoint() -> CertificateSubmission {
        submission(
            checkpoint(
                1,
                1,
                10,
                GENESIS_CERT,
                GENESIS_ROOT,
                Digest32([0x77; 32]),
                Digest32([0x88; 32]),
                1,
                MANIFEST_V1,
            ),
            Digest32([0x88; 32]),
        )
    }

    fn valid_handover(ledger: &FinalityLedger) -> HandoverCertificate {
        let tip = ledger.snapshot(STREAM).expect("known stream");
        HandoverCertificate {
            stream: STREAM,
            from_epoch: tip.authority_epoch,
            to_epoch: tip.authority_epoch + 1,
            activation_height: tip.height + 1,
            parent_certificate_digest: tip.certificate_digest,
            parent_state_root: tip.state_root,
            successor_manifest_digest: MANIFEST_V2,
            successor_committee_size: 4,
            successor_fault_budget: 1,
            old_committee_verification: receipt(MANIFEST_V1, &[1, 2, 3]),
            successor_snapshot_verification: SnapshotVerification::Verified {
                certificate_digest: tip.certificate_digest,
                state_root: tip.state_root,
                successor_manifest_digest: MANIFEST_V2,
            },
        }
    }

    #[test]
    fn genesis_validates_committee_shape_without_requiring_a_vote_certificate() {
        let mut ledger = FinalityLedger::new();
        assert_eq!(ledger.register_genesis(genesis()), Ok(()));
        assert_eq!(ledger.snapshot(STREAM).expect("genesis").height, 0);
    }

    #[test]
    fn genesis_rejects_a_committee_below_three_f_plus_one() {
        let mut ledger = FinalityLedger::new();
        let mut value = genesis();
        value.committee_size = 3;
        assert_eq!(
            ledger.register_genesis(value),
            Err(RejectReason::InvalidCommitteeConfiguration {
                committee_size: 3,
                fault_budget: 1,
                minimum_size: 4
            })
        );
        assert_eq!(ledger.snapshot(STREAM), None);
    }

    #[test]
    fn genesis_and_one_verified_checkpoint_advance_the_stream() {
        let mut ledger = ledger_with_genesis();
        assert_eq!(
            ledger.submit(first_checkpoint()),
            SubmitDecision::Accepted {
                height: 1,
                certificate_digest: Digest32([0x88; 32])
            }
        );
        let snapshot = ledger.snapshot(STREAM).expect("stream remains");
        assert_eq!(snapshot.height, 1);
        assert_eq!(snapshot.tick_end, 10);
        assert_eq!(snapshot.certificate_digest, Digest32([0x88; 32]));
        assert_eq!(snapshot.state_root, Digest32([0x77; 32]));
    }

    #[test]
    fn invalid_certificate_never_advances_the_ledger() {
        let mut ledger = ledger_with_genesis();
        let mut value = first_checkpoint();
        value.verification =
            VerificationOutcome::Invalid(InvalidCertificateReason::InvalidSignature);
        let before = ledger.snapshot(STREAM);
        assert_eq!(
            ledger.submit(value),
            SubmitDecision::Rejected(RejectReason::InvalidCertificate(
                InvalidCertificateReason::InvalidSignature
            ))
        );
        assert_eq!(ledger.snapshot(STREAM), before);
    }

    #[test]
    fn missing_manifest_is_indeterminate_and_non_mutating() {
        let mut ledger = ledger_with_genesis();
        let mut value = first_checkpoint();
        value.verification =
            VerificationOutcome::Indeterminate(MissingDependency::ValidatorManifest);
        let before = ledger.snapshot(STREAM);
        assert_eq!(
            ledger.submit(value),
            SubmitDecision::Indeterminate(MissingDependency::ValidatorManifest)
        );
        assert_eq!(ledger.snapshot(STREAM), before);
    }

    #[test]
    fn missing_genesis_is_indeterminate() {
        let mut ledger = FinalityLedger::new();
        assert_eq!(
            ledger.submit(first_checkpoint()),
            SubmitDecision::Indeterminate(MissingDependency::GenesisAnchor)
        );
    }

    #[test]
    fn duplicate_identical_checkpoint_is_idempotent() {
        let mut ledger = ledger_with_genesis();
        let value = first_checkpoint();
        assert!(matches!(ledger.submit(value.clone()), SubmitDecision::Accepted { .. }));
        assert_eq!(
            ledger.submit(value),
            SubmitDecision::AlreadyAccepted {
                height: 1,
                certificate_digest: Digest32([0x88; 32])
            }
        );
    }

    #[test]
    fn conflicting_valid_certificate_freezes_the_stream() {
        let mut ledger = ledger_with_genesis();
        ledger.submit(first_checkpoint());
        let conflicting = submission(
            checkpoint(
                1,
                1,
                10,
                GENESIS_CERT,
                GENESIS_ROOT,
                Digest32([0x99; 32]),
                Digest32([0xaa; 32]),
                1,
                MANIFEST_V1,
            ),
            Digest32([0xaa; 32]),
        );
        assert_eq!(
            ledger.submit(conflicting),
            SubmitDecision::SafetyViolation {
                epoch: 1,
                height: 1,
                accepted_digest: Digest32([0x88; 32]),
                conflicting_digest: Digest32([0xaa; 32])
            }
        );
        assert!(ledger.snapshot(STREAM).expect("stream").frozen);
        assert_eq!(ledger.submit(first_checkpoint()), SubmitDecision::Frozen);
    }

    #[test]
    fn insufficient_quorum_does_not_mutate_the_ledger() {
        let mut ledger = ledger_with_genesis();
        let mut value = first_checkpoint();
        value.verification = receipt(MANIFEST_V1, &[1, 2]);
        let before = ledger.snapshot(STREAM);
        assert_eq!(
            ledger.submit(value),
            SubmitDecision::Rejected(RejectReason::InsufficientQuorum {
                required: 3,
                actual: 2
            })
        );
        assert_eq!(ledger.snapshot(STREAM), before);
    }

    #[test]
    fn duplicate_signer_in_verification_receipt_is_rejected() {
        let mut ledger = ledger_with_genesis();
        let mut value = first_checkpoint();
        value.verification = receipt(MANIFEST_V1, &[1, 2, 2]);
        assert_eq!(
            ledger.submit(value),
            SubmitDecision::Rejected(RejectReason::DuplicateSigner(ValidatorId(2)))
        );
    }

    #[test]
    fn wrong_parent_certificate_and_prior_root_reject() {
        let mut ledger = ledger_with_genesis();
        let mut wrong_parent = first_checkpoint();
        wrong_parent.checkpoint.parent_certificate_digest = Digest32([0xaa; 32]);
        assert_eq!(
            ledger.submit(wrong_parent),
            SubmitDecision::Rejected(RejectReason::WrongParentCertificate)
        );

        let mut wrong_root = first_checkpoint();
        wrong_root.checkpoint.prior_state_root = Digest32([0xbb; 32]);
        assert_eq!(
            ledger.submit(wrong_root),
            SubmitDecision::Rejected(RejectReason::WrongPriorStateRoot)
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").height, 0);
    }

    #[test]
    fn tick_gap_overlap_and_invalid_range_reject() {
        let mut ledger = ledger_with_genesis();
        let mut gap = first_checkpoint();
        gap.checkpoint.tick_start = 2;
        assert_eq!(
            ledger.submit(gap),
            SubmitDecision::Rejected(RejectReason::TickDiscontinuity {
                expected_start: 1,
                actual_start: 2
            })
        );

        let mut overlap = first_checkpoint();
        overlap.checkpoint.tick_start = 0;
        assert_eq!(
            ledger.submit(overlap),
            SubmitDecision::Rejected(RejectReason::TickDiscontinuity {
                expected_start: 1,
                actual_start: 0
            })
        );

        let mut invalid = first_checkpoint();
        invalid.checkpoint.tick_start = 12;
        invalid.checkpoint.tick_end = 11;
        assert_eq!(
            ledger.submit(invalid),
            SubmitDecision::Rejected(RejectReason::InvalidTickRange {
                start: 12,
                end: 11
            })
        );
    }

    #[test]
    fn missing_height_predecessor_is_indeterminate() {
        let mut ledger = ledger_with_genesis();
        let mut gap = first_checkpoint();
        gap.checkpoint.height = 2;
        assert_eq!(
            ledger.submit(gap),
            SubmitDecision::Indeterminate(MissingDependency::PriorCertificate)
        );
    }

    #[test]
    fn valid_handover_activates_successor_and_fences_old_epoch() {
        let mut ledger = ledger_with_genesis();
        ledger.submit(first_checkpoint());

        let handover = valid_handover(&ledger);
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Activated {
                authority_epoch: 2,
                activation_height: 2,
                validator_set_digest: MANIFEST_V2
            }
        );

        let mut old_epoch = checkpoint(
            2,
            11,
            20,
            Digest32([0x88; 32]),
            Digest32([0x77; 32]),
            Digest32([0xbb; 32]),
            Digest32([0xcc; 32]),
            1,
            MANIFEST_V1,
        );
        old_epoch.height = 2;
        assert_eq!(
            ledger.submit(submission(old_epoch, Digest32([0xcc; 32]))),
            SubmitDecision::Rejected(RejectReason::StaleEpoch {
                active_epoch: 2,
                received_epoch: 1
            })
        );

        let next = submission(
            checkpoint(
                2,
                11,
                20,
                Digest32([0x88; 32]),
                Digest32([0x77; 32]),
                Digest32([0xbb; 32]),
                Digest32([0xcc; 32]),
                2,
                MANIFEST_V2,
            ),
            Digest32([0xcc; 32]),
        );
        assert!(matches!(ledger.submit(next), SubmitDecision::Accepted { height: 2, .. }));
    }

    #[test]
    fn handover_requires_old_committee_quorum() {
        let mut ledger = ledger_with_genesis();
        let mut handover = valid_handover(&ledger);
        handover.old_committee_verification = receipt(MANIFEST_V1, &[1, 2]);
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Rejected(RejectReason::InsufficientQuorum {
                required: 3,
                actual: 2
            })
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").authority_epoch, 1);
    }

    #[test]
    fn handover_requires_successor_snapshot_of_exact_current_tip() {
        let mut ledger = ledger_with_genesis();
        let mut handover = valid_handover(&ledger);
        handover.successor_snapshot_verification = SnapshotVerification::Verified {
            certificate_digest: Digest32([0x99; 32]),
            state_root: GENESIS_ROOT,
            successor_manifest_digest: MANIFEST_V2,
        };
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Rejected(RejectReason::SuccessorSnapshotInvalid)
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").authority_epoch, 1);
    }

    #[test]
    fn missing_successor_snapshot_is_indeterminate_and_non_mutating() {
        let mut ledger = ledger_with_genesis();
        let mut handover = valid_handover(&ledger);
        handover.successor_snapshot_verification =
            SnapshotVerification::Indeterminate(MissingDependency::PriorStateSnapshot);
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Indeterminate(MissingDependency::PriorStateSnapshot)
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").authority_epoch, 1);
    }

    #[test]
    fn skipped_epoch_and_non_tip_handover_reject() {
        let mut ledger = ledger_with_genesis();
        let mut skipped = valid_handover(&ledger);
        skipped.to_epoch = 3;
        assert_eq!(
            ledger.apply_handover(skipped),
            HandoverDecision::Rejected(RejectReason::InvalidHandover)
        );

        let mut wrong_tip = valid_handover(&ledger);
        wrong_tip.parent_state_root = Digest32([0xee; 32]);
        assert_eq!(
            ledger.apply_handover(wrong_tip),
            HandoverDecision::Rejected(RejectReason::InvalidHandover)
        );
    }

    #[test]
    fn replay_of_an_older_accepted_checkpoint_is_idempotent_after_the_tip_advances() {
        let mut ledger = ledger_with_genesis();
        let first = first_checkpoint();
        assert!(matches!(
            ledger.submit(first.clone()),
            SubmitDecision::Accepted { height: 1, .. }
        ));

        let second = submission(
            checkpoint(
                2,
                11,
                20,
                Digest32([0x88; 32]),
                Digest32([0x77; 32]),
                Digest32([0x99; 32]),
                Digest32([0xaa; 32]),
                1,
                MANIFEST_V1,
            ),
            Digest32([0xaa; 32]),
        );
        assert!(matches!(
            ledger.submit(second),
            SubmitDecision::Accepted { height: 2, .. }
        ));
        assert_eq!(
            ledger.submit(first),
            SubmitDecision::AlreadyAccepted {
                height: 1,
                certificate_digest: Digest32([0x88; 32])
            }
        );
        assert_eq!(ledger.snapshot(STREAM).expect("tip").height, 2);
    }

    #[test]
    fn checkpoint_with_wrong_verifier_manifest_binding_rejects() {
        let mut ledger = ledger_with_genesis();
        let mut value = first_checkpoint();
        value.verification = receipt(MANIFEST_V2, &[1, 2, 3]);
        assert_eq!(
            ledger.submit(value),
            SubmitDecision::Rejected(RejectReason::WrongValidatorSet)
        );
        assert_eq!(ledger.snapshot(STREAM).expect("tip").height, 0);
    }

    #[test]
    fn handover_rejects_old_committee_receipt_for_wrong_manifest() {
        let mut ledger = ledger_with_genesis();
        let mut handover = valid_handover(&ledger);
        handover.old_committee_verification = receipt(MANIFEST_V2, &[1, 2, 3]);
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Rejected(RejectReason::WrongValidatorSet)
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").authority_epoch, 1);
    }

    #[test]
    fn handover_rejects_invalid_successor_committee_shape() {
        let mut ledger = ledger_with_genesis();
        let mut handover = valid_handover(&ledger);
        handover.successor_committee_size = 3;
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Rejected(RejectReason::InvalidCommitteeConfiguration {
                committee_size: 3,
                fault_budget: 1,
                minimum_size: 4
            })
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").authority_epoch, 1);
    }

    #[test]
    fn handover_rejects_reusing_the_old_manifest_digest() {
        let mut ledger = ledger_with_genesis();
        let mut handover = valid_handover(&ledger);
        handover.successor_manifest_digest = MANIFEST_V1;
        handover.successor_snapshot_verification = SnapshotVerification::Verified {
            certificate_digest: GENESIS_CERT,
            state_root: GENESIS_ROOT,
            successor_manifest_digest: MANIFEST_V1,
        };
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Rejected(RejectReason::InvalidHandover)
        );
    }

    #[test]
    fn duplicate_genesis_registration_is_rejected_without_replacing_the_anchor() {
        let mut ledger = ledger_with_genesis();
        let before = ledger.snapshot(STREAM);
        let mut replacement = genesis();
        replacement.certificate_digest = Digest32([0xaa; 32]);
        assert_eq!(
            ledger.register_genesis(replacement),
            Err(RejectReason::InvalidHandover)
        );
        assert_eq!(ledger.snapshot(STREAM), before);
    }

    fn digest_from_counter(value: u64) -> Digest32 {
        let mut bytes = [0u8; 32];
        bytes[..8].copy_from_slice(&value.to_be_bytes());
        Digest32(bytes)
    }

    #[test]
    fn invalid_conflicting_certificate_does_not_freeze_stream() {
        let mut ledger = ledger_with_genesis();
        let accepted = first_checkpoint();
        ledger.submit(accepted.clone());

        let mut invalid_conflict = submission(
            checkpoint(
                1,
                1,
                10,
                GENESIS_CERT,
                GENESIS_ROOT,
                Digest32([0x99; 32]),
                Digest32([0xaa; 32]),
                1,
                MANIFEST_V1,
            ),
            Digest32([0xaa; 32]),
        );
        invalid_conflict.verification =
            VerificationOutcome::Invalid(InvalidCertificateReason::InvalidSignature);

        assert_eq!(
            ledger.submit(invalid_conflict),
            SubmitDecision::Rejected(RejectReason::InvalidCertificate(
                InvalidCertificateReason::InvalidSignature
            ))
        );
        assert!(!ledger.snapshot(STREAM).expect("stream").frozen);
        assert!(matches!(
            ledger.submit(accepted),
            SubmitDecision::AlreadyAccepted { height: 1, .. }
        ));
    }

    #[test]
    fn unactivated_future_epoch_certificate_cannot_advance_history() {
        let mut ledger = ledger_with_genesis();
        let future = submission(
            checkpoint(
                1,
                1,
                10,
                GENESIS_CERT,
                GENESIS_ROOT,
                Digest32([0x77; 32]),
                Digest32([0x88; 32]),
                2,
                MANIFEST_V1,
            ),
            Digest32([0x88; 32]),
        );
        assert_eq!(
            ledger.submit(future),
            SubmitDecision::Rejected(RejectReason::UnactivatedEpoch {
                active_epoch: 1,
                received_epoch: 2
            })
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").height, 0);
    }

    #[test]
    fn long_checkpoint_sequence_preserves_tip_and_old_replays_are_idempotent() {
        let mut ledger = ledger_with_genesis();
        let mut previous_certificate = GENESIS_CERT;
        let mut previous_root = GENESIS_ROOT;
        let mut previous_tick = 0u64;
        let mut first = None;

        for height in 1..=128u64 {
            let next_certificate = digest_from_counter(10_000 + height);
            let next_root = digest_from_counter(20_000 + height);
            let value = submission(
                checkpoint(
                    height,
                    previous_tick + 1,
                    previous_tick + 5,
                    previous_certificate,
                    previous_root,
                    next_root,
                    next_certificate,
                    1,
                    MANIFEST_V1,
                ),
                next_certificate,
            );

            if height == 1 {
                first = Some(value.clone());
            }
            assert_eq!(
                ledger.submit(value),
                SubmitDecision::Accepted {
                    height,
                    certificate_digest: next_certificate
                }
            );

            previous_certificate = next_certificate;
            previous_root = next_root;
            previous_tick += 5;
        }

        let snapshot = ledger.snapshot(STREAM).expect("long stream remains");
        assert_eq!(snapshot.height, 128);
        assert_eq!(snapshot.tick_end, 640);
        assert_eq!(snapshot.certificate_digest, previous_certificate);
        assert_eq!(snapshot.state_root, previous_root);
        assert!(matches!(
            ledger.submit(first.expect("first checkpoint retained")),
            SubmitDecision::AlreadyAccepted { height: 1, .. }
        ));
        assert_eq!(ledger.snapshot(STREAM).expect("tip").height, 128);
    }

    #[test]
    fn handover_missing_old_manifest_remains_indeterminate() {
        let mut ledger = ledger_with_genesis();
        let mut handover = valid_handover(&ledger);
        handover.old_committee_verification =
            VerificationOutcome::Indeterminate(MissingDependency::ValidatorManifest);
        assert_eq!(
            ledger.apply_handover(handover),
            HandoverDecision::Indeterminate(MissingDependency::ValidatorManifest)
        );
        assert_eq!(ledger.snapshot(STREAM).expect("stream").authority_epoch, 1);
    }

    #[test]
    fn cross_match_and_shard_histories_are_independent() {
        let mut ledger = ledger_with_genesis();
        let other_stream = StreamId {
            network_id: STREAM.network_id,
            match_id: [0x99; 16],
            shard_id: 8,
        };
        ledger
            .register_genesis(GenesisCheckpoint {
                stream: other_stream,
                authority_epoch: 1,
                height: 0,
                tick_end: 0,
                certificate_digest: Digest32([0x10; 32]),
                state_root: Digest32([0x20; 32]),
                validator_set_digest: MANIFEST_V1,
                committee_size: 4,
                fault_budget: 1,
            })
            .expect("second stream");
        let before = ledger.snapshot(STREAM).expect("first stream");
        let other = ledger.snapshot(other_stream).expect("second stream");
        assert_eq!(before.height, other.height);
        assert_ne!(before.certificate_digest, other.certificate_digest);
        assert_eq!(ledger.snapshot(STREAM), Some(before));
    }
}
