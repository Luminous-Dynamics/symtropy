// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Per-entity epoch fencing for networked Symtropy state.
//!
//! This is a consumer-side state machine keyed by stable physics NetIds.
//! It does not issue or cryptographically verify authority receipts. Callers
//! MUST authenticate handoff control-plane receipts before applying them here.
//! The module enforces the resulting owner/epoch/version transition locally.
//!
//! The existing SpatialAuthority remains the proximity-based BodyHandle
//! selector. This module is deliberately additive: it provides a stable
//! identity fence for mutations and transfers without changing that selector
//! or introducing another global ownership ledger.
//!
//! Tick windows are deterministic simulation admission bounds. They are not
//! wall-clock leases and cannot fence a partitioned process by themselves.
//! Distributed stale-writer safety requires an externally issued monotonic
//! epoch and a durable mutation boundary which checks that epoch atomically
//! with the world-state write.

use crate::peer::PeerId;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use symtropy_physics::body::NetId;

/// Opaque, caller-generated transfer identifier.
pub type HandoffId = [u8; 16];

/// Digest of the frozen entity state transferred between regions.
pub type StateDigest = [u8; 32];

/// Idempotency key for one committed entity mutation.
pub type MutationId = [u8; 16];

/// Idempotency key for one entity lease renewal.
pub type RenewalId = [u8; 16];

/// Domain-separated digest of the submitted command and its resulting effect.
pub type MutationDigest = [u8; 32];

/// Inclusive simulation-tick window in which an entity lease may be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SimulationTickWindow {
    pub valid_from_tick: u64,
    pub valid_through_tick: u64,
}

impl SimulationTickWindow {
    pub fn validate(self) -> Result<(), EpochAuthorityError> {
        if self.valid_from_tick > self.valid_through_tick {
            return Err(EpochAuthorityError::InvalidTickWindow);
        }
        Ok(())
    }

    pub const fn contains(self, tick: u64) -> bool {
        tick >= self.valid_from_tick && tick <= self.valid_through_tick
    }
}

/// Initial ownership imported from an already-authenticated world/authority
/// snapshot. Epoch and lease generation must both be positive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitialEntityAuthority {
    pub entity: NetId,
    pub owner: PeerId,
    pub epoch: u64,
    pub lease_generation: u64,
    pub state_version: u64,
    pub tick_window: SimulationTickWindow,
}

/// Source-side proposal. The source must be the current owner and the entity
/// must be at the exact version named by the proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HandoffProposal {
    pub handoff_id: HandoffId,
    pub entity: NetId,
    pub source_owner: PeerId,
    pub source_epoch: u64,
    pub source_lease_generation: u64,
    pub expected_state_version: u64,
    pub destination_owner: PeerId,
    pub next_epoch: u64,
    pub state_digest: StateDigest,
}

/// Control-plane receipt authorizing destination activation.
///
/// IMPORTANT: this data structure is not a signature and does not prove who
/// issued it. A Mycelix/authority adapter must verify the signed source and
/// destination receipts, quorum/finality evidence, and handoff scope before
/// passing this value to EpochSpatialAuthority::apply_commit_receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HandoffCommitReceipt {
    pub handoff_id: HandoffId,
    pub entity: NetId,
    pub source_owner: PeerId,
    pub source_epoch: u64,
    pub source_lease_generation: u64,
    pub destination_owner: PeerId,
    pub destination_epoch: u64,
    pub state_version: u64,
    pub state_digest: StateDigest,
    pub destination_lease_generation: u64,
    pub destination_tick_window: SimulationTickWindow,
}

/// Control-plane receipt authorizing cancellation after the source has been
/// frozen. The source remains owner, but receives a new epoch and lease
/// generation so its old authority token cannot be reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HandoffAbortReceipt {
    pub handoff_id: HandoffId,
    pub entity: NetId,
    pub source_owner: PeerId,
    pub source_epoch: u64,
    /// Generation of the source lease being revoked by this abort.
    pub source_lease_generation: u64,
    pub next_epoch: u64,
    pub state_version: u64,
    pub state_digest: StateDigest,
    /// New generation issued when the source is reactivated.
    pub resumed_source_lease_generation: u64,
    pub source_tick_window: SimulationTickWindow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionDisposition {
    Applied,
    AlreadyApplied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityAuthorityStatus {
    Active,
    Frozen {
        handoff_id: HandoffId,
        destination_owner: PeerId,
        next_epoch: u64,
    },
}

/// Externally authenticated renewal of the current entity lease.
///
/// A renewal preserves owner, ownership epoch and entity state version while
/// advancing the lease generation and simulation-tick window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EntityAuthorityRenewalReceipt {
    pub renewal_id: RenewalId,
    pub entity: NetId,
    pub owner: PeerId,
    pub epoch: u64,
    pub previous_lease_generation: u64,
    pub new_lease_generation: u64,
    pub state_version: u64,
    pub tick_window: SimulationTickWindow,
}

/// Commit receipt for one entity state-version transition.
///
/// The caller must create/apply this receipt in the same durable transaction as
/// the world-state mutation, or in the same exclusive deterministic Bevy
/// system. This type does not itself mutate physics or persist state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EntityMutationCommit {
    pub mutation_id: MutationId,
    pub entity: NetId,
    pub actor: PeerId,
    pub epoch: u64,
    pub lease_generation: u64,
    pub previous_state_version: u64,
    pub new_state_version: u64,
    pub simulation_tick: u64,
    pub command_digest: MutationDigest,
    pub effect_digest: MutationDigest,
}

/// Read-only projection of the current authority record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityAuthorityView {
    pub entity: NetId,
    pub owner: PeerId,
    pub epoch: u64,
    pub lease_generation: u64,
    pub state_version: u64,
    pub tick_window: SimulationTickWindow,
    pub status: EntityAuthorityStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TerminalHandoff {
    Committed(HandoffCommitReceipt),
    Aborted(HandoffAbortReceipt),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PendingHandoff {
    proposal: HandoffProposal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EntityAuthorityRecord {
    owner: PeerId,
    epoch: u64,
    lease_generation: u64,
    state_version: u64,
    tick_window: SimulationTickWindow,
    pending: Option<PendingHandoff>,
}

impl EntityAuthorityRecord {
    fn view(self, entity: NetId) -> EntityAuthorityView {
        let status = match self.pending {
            Some(pending) => EntityAuthorityStatus::Frozen {
                handoff_id: pending.proposal.handoff_id,
                destination_owner: pending.proposal.destination_owner,
                next_epoch: pending.proposal.next_epoch,
            },
            None => EntityAuthorityStatus::Active,
        };
        EntityAuthorityView {
            entity,
            owner: self.owner,
            epoch: self.epoch,
            lease_generation: self.lease_generation,
            state_version: self.state_version,
            tick_window: self.tick_window,
            status,
        }
    }
}

/// Deterministic, local consumer of externally authenticated entity authority.
///
/// It is keyed by NetId, not process-local BodyHandle. A region can use it to
/// reject stale owner/epoch/version writes and freeze an entity while a
/// verified handoff is in progress.
///
/// This table is in-memory. A production region store must persist the same
/// fencing check and entity mutation in one transaction, or otherwise prove
/// equivalent single-writer serialization. This type alone is not distributed
/// consensus, cryptographic verification, or durable ownership.
#[derive(Debug, Default)]
pub struct EpochSpatialAuthority {
    entities: BTreeMap<NetId, EntityAuthorityRecord>,
    terminal_handoffs: BTreeMap<HandoffId, TerminalHandoff>,
    mutation_receipts: BTreeMap<(NetId, MutationId), EntityMutationCommit>,
    renewal_receipts: BTreeMap<(NetId, RenewalId), EntityAuthorityRenewalReceipt>,
}

impl EpochSpatialAuthority {
    pub fn new() -> Self {
        Self::default()
    }

    /// Import an initial record from an authenticated snapshot.
    pub fn register_initial(
        &mut self,
        grant: InitialEntityAuthority,
    ) -> Result<TransitionDisposition, EpochAuthorityError> {
        validate_positive_epoch_generation(grant.epoch, grant.lease_generation)?;
        grant.tick_window.validate()?;
        let record = EntityAuthorityRecord {
            owner: grant.owner,
            epoch: grant.epoch,
            lease_generation: grant.lease_generation,
            state_version: grant.state_version,
            tick_window: grant.tick_window,
            pending: None,
        };
        match self.entities.entry(grant.entity) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(record);
            }
            std::collections::btree_map::Entry::Occupied(_) => {
                return Err(EpochAuthorityError::EntityAlreadyRegistered);
            }
        }
        Ok(TransitionDisposition::Applied)
    }

    /// Freeze the source entity before destination activation.
    ///
    /// Retries of the exact same proposal are idempotent. Reusing a handoff ID
    /// with different contents is rejected. The caller is responsible for
    /// authenticating the source principal before invoking this method.
    pub fn begin_handoff(
        &mut self,
        proposal: HandoffProposal,
    ) -> Result<TransitionDisposition, EpochAuthorityError> {
        validate_handoff_proposal(proposal)?;

        if let Some(terminal) = self.terminal_handoffs.get(&proposal.handoff_id) {
            return if terminal_matches_proposal(*terminal, proposal) {
                Ok(TransitionDisposition::AlreadyApplied)
            } else {
                Err(EpochAuthorityError::HandoffIdCollision)
            };
        }

        let record = self
            .entities
            .get_mut(&proposal.entity)
            .ok_or(EpochAuthorityError::EntityNotFound)?;

        if let Some(pending) = record.pending {
            return if pending.proposal == proposal {
                Ok(TransitionDisposition::AlreadyApplied)
            } else {
                Err(EpochAuthorityError::HandoffConflict)
            };
        }

        if record.owner != proposal.source_owner {
            return Err(EpochAuthorityError::WrongOwner);
        }
        if record.epoch != proposal.source_epoch {
            return Err(EpochAuthorityError::StaleEpoch);
        }
        if record.lease_generation != proposal.source_lease_generation {
            return Err(EpochAuthorityError::StaleLeaseGeneration);
        }
        if record.state_version != proposal.expected_state_version {
            return Err(EpochAuthorityError::StaleStateVersion);
        }
        let required_epoch = record
            .epoch
            .checked_add(1)
            .ok_or(EpochAuthorityError::EpochOverflow)?;
        if proposal.next_epoch != required_epoch {
            return Err(EpochAuthorityError::NonSequentialEpoch);
        }

        record.pending = Some(PendingHandoff { proposal });
        Ok(TransitionDisposition::Applied)
    }

    /// Activate the destination using an externally verified commit receipt.
    ///
    /// The entity remains unavailable while frozen. Destination activation
    /// requires an exact match to the frozen source, state version, digest and
    /// next epoch, plus a strictly newer lease generation.
    pub fn apply_commit_receipt(
        &mut self,
        receipt: HandoffCommitReceipt,
    ) -> Result<TransitionDisposition, EpochAuthorityError> {
        if let Some(terminal) = self.terminal_handoffs.get(&receipt.handoff_id) {
            return match terminal {
                TerminalHandoff::Committed(existing) if *existing == receipt => {
                    Ok(TransitionDisposition::AlreadyApplied)
                }
                _ => Err(EpochAuthorityError::HandoffIdCollision),
            };
        }

        receipt.destination_tick_window.validate()?;
        let record = self
            .entities
            .get_mut(&receipt.entity)
            .ok_or(EpochAuthorityError::EntityNotFound)?;
        let pending = record.pending.ok_or(EpochAuthorityError::NoPendingHandoff)?;
        validate_commit_matches(pending.proposal, receipt, *record)?;

        if receipt.destination_lease_generation <= record.lease_generation {
            return Err(EpochAuthorityError::LeaseGenerationNotAdvanced);
        }

        record.owner = receipt.destination_owner;
        record.epoch = receipt.destination_epoch;
        record.lease_generation = receipt.destination_lease_generation;
        record.state_version = receipt.state_version;
        record.tick_window = receipt.destination_tick_window;
        record.pending = None;
        self.terminal_handoffs.insert(
            receipt.handoff_id,
            TerminalHandoff::Committed(receipt),
        );
        Ok(TransitionDisposition::Applied)
    }

    /// Cancel a frozen transfer. The source remains owner, but receives a new
    /// epoch and lease generation so its old authority token cannot be reused.
    pub fn apply_abort_receipt(
        &mut self,
        receipt: HandoffAbortReceipt,
    ) -> Result<TransitionDisposition, EpochAuthorityError> {
        if let Some(terminal) = self.terminal_handoffs.get(&receipt.handoff_id) {
            return match terminal {
                TerminalHandoff::Aborted(existing) if *existing == receipt => {
                    Ok(TransitionDisposition::AlreadyApplied)
                }
                _ => Err(EpochAuthorityError::HandoffIdCollision),
            };
        }

        receipt.source_tick_window.validate()?;
        let record = self
            .entities
            .get_mut(&receipt.entity)
            .ok_or(EpochAuthorityError::EntityNotFound)?;
        let pending = record.pending.ok_or(EpochAuthorityError::NoPendingHandoff)?;
        validate_abort_matches(pending.proposal, receipt, *record)?;

        if receipt.resumed_source_lease_generation <= record.lease_generation {
            return Err(EpochAuthorityError::LeaseGenerationNotAdvanced);
        }

        record.epoch = receipt.next_epoch;
        record.lease_generation = receipt.resumed_source_lease_generation;
        record.state_version = receipt.state_version;
        record.tick_window = receipt.source_tick_window;
        record.pending = None;
        self.terminal_handoffs
            .insert(receipt.handoff_id, TerminalHandoff::Aborted(receipt));
        Ok(TransitionDisposition::Applied)
    }

    /// Check whether a proposed mutation is consistent with the current
    /// entity owner, fencing epoch, version and deterministic tick window.
    ///
    /// This is an admission check, not a durable transaction. The caller must
    /// bind the returned decision to the actual entity write in its
    /// single-writer Bevy schedule or transactional persistence adapter.
    pub fn authorize_write(
        &self,
        entity: NetId,
        actor: PeerId,
        epoch: u64,
        lease_generation: u64,
        expected_state_version: u64,
        simulation_tick: u64,
    ) -> Result<(), EpochAuthorityError> {
        let record = self
            .entities
            .get(&entity)
            .ok_or(EpochAuthorityError::EntityNotFound)?;

        if record.pending.is_some() {
            return Err(EpochAuthorityError::EntityFrozen);
        }
        if record.owner != actor {
            return Err(EpochAuthorityError::WrongOwner);
        }
        if record.epoch != epoch {
            return Err(EpochAuthorityError::StaleEpoch);
        }
        if record.lease_generation != lease_generation {
            return Err(EpochAuthorityError::StaleLeaseGeneration);
        }
        if record.state_version != expected_state_version {
            return Err(EpochAuthorityError::StaleStateVersion);
        }
        if !record.tick_window.contains(simulation_tick) {
            return Err(EpochAuthorityError::OutsideTickWindow);
        }
        Ok(())
    }

    /// Apply an externally authenticated lease renewal without changing
    /// ownership epoch or entity state version. Exact retries are idempotent.
    pub fn apply_lease_renewal(
        &mut self,
        receipt: EntityAuthorityRenewalReceipt,
    ) -> Result<TransitionDisposition, EpochAuthorityError> {
        if receipt.renewal_id == [0; 16] {
            return Err(EpochAuthorityError::InvalidRenewalId);
        }
        receipt.tick_window.validate()?;
        if receipt.new_lease_generation <= receipt.previous_lease_generation {
            return Err(EpochAuthorityError::LeaseGenerationNotAdvanced);
        }

        let key = (receipt.entity, receipt.renewal_id);
        if let Some(existing) = self.renewal_receipts.get(&key) {
            return if *existing == receipt {
                Ok(TransitionDisposition::AlreadyApplied)
            } else {
                Err(EpochAuthorityError::RenewalIdCollision)
            };
        }

        let record = self
            .entities
            .get_mut(&receipt.entity)
            .ok_or(EpochAuthorityError::EntityNotFound)?;
        if record.pending.is_some() {
            return Err(EpochAuthorityError::EntityFrozen);
        }
        if record.owner != receipt.owner {
            return Err(EpochAuthorityError::WrongOwner);
        }
        if record.epoch != receipt.epoch {
            return Err(EpochAuthorityError::StaleEpoch);
        }
        if record.lease_generation != receipt.previous_lease_generation {
            return Err(EpochAuthorityError::StaleLeaseGeneration);
        }
        if record.state_version != receipt.state_version {
            return Err(EpochAuthorityError::StaleStateVersion);
        }

        record.lease_generation = receipt.new_lease_generation;
        record.tick_window = receipt.tick_window;
        self.renewal_receipts.insert(key, receipt);
        Ok(TransitionDisposition::Applied)
    }

    /// Record a successful one-version mutation after the caller has applied
    /// the matching world-state change in the same transaction/single-writer
    /// critical section. Exact retries are idempotent; reused IDs with changed
    /// content are rejected.
    pub fn commit_mutation_receipt(
        &mut self,
        receipt: EntityMutationCommit,
    ) -> Result<TransitionDisposition, EpochAuthorityError> {
        if receipt.mutation_id == [0; 16] {
            return Err(EpochAuthorityError::InvalidMutationId);
        }
        if receipt.command_digest == [0; 32] || receipt.effect_digest == [0; 32] {
            return Err(EpochAuthorityError::InvalidMutationDigest);
        }
        let next_version = receipt
            .previous_state_version
            .checked_add(1)
            .ok_or(EpochAuthorityError::StateVersionOverflow)?;
        if receipt.new_state_version != next_version {
            return Err(EpochAuthorityError::NonSequentialStateVersion);
        }

        let key = (receipt.entity, receipt.mutation_id);
        if let Some(existing) = self.mutation_receipts.get(&key) {
            return if *existing == receipt {
                Ok(TransitionDisposition::AlreadyApplied)
            } else {
                Err(EpochAuthorityError::MutationIdCollision)
            };
        }

        self.authorize_write(
            receipt.entity,
            receipt.actor,
            receipt.epoch,
            receipt.lease_generation,
            receipt.previous_state_version,
            receipt.simulation_tick,
        )?;

        let record = self
            .entities
            .get_mut(&receipt.entity)
            .ok_or(EpochAuthorityError::EntityNotFound)?;
        record.state_version = receipt.new_state_version;
        self.mutation_receipts.insert(key, receipt);
        Ok(TransitionDisposition::Applied)
    }

    pub fn get(&self, entity: NetId) -> Option<EntityAuthorityView> {
        self.entities
            .get(&entity)
            .copied()
            .map(|record| record.view(entity))
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }
}

fn validate_positive_epoch_generation(
    epoch: u64,
    generation: u64,
) -> Result<(), EpochAuthorityError> {
    if epoch == 0 {
        return Err(EpochAuthorityError::InvalidEpoch);
    }
    if generation == 0 {
        return Err(EpochAuthorityError::InvalidLeaseGeneration);
    }
    Ok(())
}

fn validate_handoff_proposal(
    proposal: HandoffProposal,
) -> Result<(), EpochAuthorityError> {
    if proposal.handoff_id == [0; 16] {
        return Err(EpochAuthorityError::InvalidHandoffId);
    }
    if proposal.state_digest == [0; 32] {
        return Err(EpochAuthorityError::InvalidStateDigest);
    }
    if proposal.destination_owner == proposal.source_owner {
        return Err(EpochAuthorityError::SameSourceAndDestination);
    }
    validate_positive_epoch_generation(proposal.source_epoch, proposal.source_lease_generation)?;
    let expected = proposal
        .source_epoch
        .checked_add(1)
        .ok_or(EpochAuthorityError::EpochOverflow)?;
    if proposal.next_epoch != expected {
        return Err(EpochAuthorityError::NonSequentialEpoch);
    }
    Ok(())
}

fn terminal_matches_proposal(
    terminal: TerminalHandoff,
    proposal: HandoffProposal,
) -> bool {
    match terminal {
        TerminalHandoff::Committed(receipt) => {
            receipt.handoff_id == proposal.handoff_id
                && receipt.entity == proposal.entity
                && receipt.source_owner == proposal.source_owner
                && receipt.source_epoch == proposal.source_epoch
                && receipt.source_lease_generation == proposal.source_lease_generation
                && receipt.destination_owner == proposal.destination_owner
                && receipt.destination_epoch == proposal.next_epoch
                && receipt.state_version == proposal.expected_state_version
                && receipt.state_digest == proposal.state_digest
        }
        TerminalHandoff::Aborted(receipt) => {
            receipt.handoff_id == proposal.handoff_id
                && receipt.entity == proposal.entity
                && receipt.source_owner == proposal.source_owner
                && receipt.source_epoch == proposal.source_epoch
                && receipt.source_lease_generation == proposal.source_lease_generation
                && receipt.next_epoch == proposal.next_epoch
                && receipt.state_version == proposal.expected_state_version
                && receipt.state_digest == proposal.state_digest
        }
    }
}

fn validate_commit_matches(
    proposal: HandoffProposal,
    receipt: HandoffCommitReceipt,
    record: EntityAuthorityRecord,
) -> Result<(), EpochAuthorityError> {
    let exact = receipt.handoff_id == proposal.handoff_id
        && receipt.entity == proposal.entity
        && receipt.source_owner == proposal.source_owner
        && receipt.source_epoch == proposal.source_epoch
        && receipt.source_lease_generation == proposal.source_lease_generation
        && receipt.destination_owner == proposal.destination_owner
        && receipt.destination_epoch == proposal.next_epoch
        && receipt.state_version == proposal.expected_state_version
        && receipt.state_digest == proposal.state_digest
        && record.owner == proposal.source_owner
        && record.epoch == proposal.source_epoch
        && record.lease_generation == proposal.source_lease_generation
        && record.state_version == proposal.expected_state_version;
    if exact {
        Ok(())
    } else {
        Err(EpochAuthorityError::ReceiptDoesNotMatchHandoff)
    }
}

fn validate_abort_matches(
    proposal: HandoffProposal,
    receipt: HandoffAbortReceipt,
    record: EntityAuthorityRecord,
) -> Result<(), EpochAuthorityError> {
    let exact = receipt.handoff_id == proposal.handoff_id
        && receipt.entity == proposal.entity
        && receipt.source_owner == proposal.source_owner
        && receipt.source_epoch == proposal.source_epoch
        && receipt.source_lease_generation == proposal.source_lease_generation
        && receipt.next_epoch == proposal.next_epoch
        && receipt.state_version == proposal.expected_state_version
        && receipt.state_digest == proposal.state_digest
        && record.owner == proposal.source_owner
        && record.epoch == proposal.source_epoch
        && record.lease_generation == proposal.source_lease_generation
        && record.state_version == proposal.expected_state_version;
    if exact {
        Ok(())
    } else {
        Err(EpochAuthorityError::ReceiptDoesNotMatchHandoff)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EpochAuthorityError {
    EntityAlreadyRegistered,
    EntityNotFound,
    InvalidEpoch,
    InvalidLeaseGeneration,
    InvalidTickWindow,
    InvalidHandoffId,
    InvalidStateDigest,
    SameSourceAndDestination,
    WrongOwner,
    StaleEpoch,
    StaleLeaseGeneration,
    StaleStateVersion,
    OutsideTickWindow,
    EntityFrozen,
    HandoffConflict,
    HandoffIdCollision,
    NoPendingHandoff,
    ReceiptDoesNotMatchHandoff,
    NonSequentialEpoch,
    LeaseGenerationNotAdvanced,
    InvalidMutationId,
    InvalidMutationDigest,
    InvalidRenewalId,
    RenewalIdCollision,
    NonSequentialStateVersion,
    MutationIdCollision,
    StateVersionOverflow,
    EpochOverflow,
}

impl fmt::Display for EpochAuthorityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl Error for EpochAuthorityError {}
