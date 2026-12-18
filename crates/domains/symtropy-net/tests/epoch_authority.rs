// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

use symtropy_net_core::epoch_authority::{
    EntityAuthorityRenewalReceipt, EntityAuthorityStatus, EntityMutationCommit,
    EpochAuthorityError, EpochSpatialAuthority, HandoffAbortReceipt, HandoffCommitReceipt,
    HandoffProposal, InitialEntityAuthority, SimulationTickWindow, TransitionDisposition,
};
use symtropy_net_core::PeerId;
use symtropy_physics::body::NetId;

const SOURCE: PeerId = PeerId(11);
const DESTINATION: PeerId = PeerId(22);
const ENTITY: NetId = NetId(9001);
const WINDOW: SimulationTickWindow = SimulationTickWindow {
    valid_from_tick: 10,
    valid_through_tick: 100,
};

fn initial_authority() -> EpochSpatialAuthority {
    let mut authority = EpochSpatialAuthority::new();
    authority
        .register_initial(InitialEntityAuthority {
            entity: ENTITY,
            owner: SOURCE,
            epoch: 7,
            lease_generation: 40,
            state_version: 3,
            tick_window: WINDOW,
        })
        .expect("initial grant should be accepted");
    authority
}

fn proposal() -> HandoffProposal {
    HandoffProposal {
        handoff_id: [1; 16],
        entity: ENTITY,
        source_owner: SOURCE,
        source_epoch: 7,
        source_lease_generation: 40,
        expected_state_version: 3,
        destination_owner: DESTINATION,
        next_epoch: 8,
        state_digest: [9; 32],
    }
}

fn commit_receipt(proposal: HandoffProposal) -> HandoffCommitReceipt {
    HandoffCommitReceipt {
        handoff_id: proposal.handoff_id,
        entity: proposal.entity,
        source_owner: proposal.source_owner,
        source_epoch: proposal.source_epoch,
        source_lease_generation: proposal.source_lease_generation,
        destination_owner: proposal.destination_owner,
        destination_epoch: proposal.next_epoch,
        state_version: proposal.expected_state_version,
        state_digest: proposal.state_digest,
        destination_lease_generation: 41,
        destination_tick_window: SimulationTickWindow {
            valid_from_tick: 20,
            valid_through_tick: 120,
        },
    }
}

fn abort_receipt(proposal: HandoffProposal) -> HandoffAbortReceipt {
    HandoffAbortReceipt {
        handoff_id: proposal.handoff_id,
        entity: proposal.entity,
        source_owner: proposal.source_owner,
        source_epoch: proposal.source_epoch,
        source_lease_generation: proposal.source_lease_generation,
        next_epoch: proposal.next_epoch,
        state_version: proposal.expected_state_version,
        state_digest: proposal.state_digest,
        resumed_source_lease_generation: 41,
        source_tick_window: SimulationTickWindow {
            valid_from_tick: 20,
            valid_through_tick: 120,
        },
    }
}

#[test]
fn initial_grant_must_have_positive_epoch_and_generation() {
    let mut authority = EpochSpatialAuthority::new();
    let mut grant = InitialEntityAuthority {
        entity: ENTITY,
        owner: SOURCE,
        epoch: 0,
        lease_generation: 1,
        state_version: 0,
        tick_window: WINDOW,
    };
    assert_eq!(
        authority.register_initial(grant),
        Err(EpochAuthorityError::InvalidEpoch)
    );

    grant.epoch = 1;
    grant.lease_generation = 0;
    assert_eq!(
        authority.register_initial(grant),
        Err(EpochAuthorityError::InvalidLeaseGeneration)
    );
}

#[test]
fn initial_grant_rejects_invalid_tick_window() {
    let mut authority = EpochSpatialAuthority::new();
    let grant = InitialEntityAuthority {
        entity: ENTITY,
        owner: SOURCE,
        epoch: 1,
        lease_generation: 1,
        state_version: 0,
        tick_window: SimulationTickWindow {
            valid_from_tick: 20,
            valid_through_tick: 19,
        },
    };
    assert_eq!(
        authority.register_initial(grant),
        Err(EpochAuthorityError::InvalidTickWindow)
    );
}

#[test]
fn initial_grant_is_one_time_per_net_id() {
    let mut authority = initial_authority();
    let grant = InitialEntityAuthority {
        entity: ENTITY,
        owner: DESTINATION,
        epoch: 8,
        lease_generation: 41,
        state_version: 3,
        tick_window: WINDOW,
    };
    assert_eq!(
        authority.register_initial(grant),
        Err(EpochAuthorityError::EntityAlreadyRegistered)
    );
}

#[test]
fn active_owner_can_write_only_at_exact_epoch_version_and_tick() {
    let authority = initial_authority();
    assert!(authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 10).is_ok());
    assert!(authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 100).is_ok());
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 9),
        Err(EpochAuthorityError::OutsideTickWindow)
    );
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 101),
        Err(EpochAuthorityError::OutsideTickWindow)
    );
}

#[test]
fn wrong_owner_stale_epoch_and_stale_version_are_rejected() {
    let authority = initial_authority();
    assert_eq!(
        authority.authorize_write(ENTITY, DESTINATION, 7, 40, 3, 20),
        Err(EpochAuthorityError::WrongOwner)
    );
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 6, 40, 3, 20),
        Err(EpochAuthorityError::StaleEpoch)
    );
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 4, 20),
        Err(EpochAuthorityError::StaleStateVersion)
    );
}

#[test]
fn stale_lease_generation_is_rejected_even_when_owner_and_epoch_match() {
    let authority = initial_authority();
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 39, 3, 20),
        Err(EpochAuthorityError::StaleLeaseGeneration)
    );
}

#[test]
fn missing_entity_cannot_be_written_or_transferred() {
    let authority = EpochSpatialAuthority::new();
    assert_eq!(
        authority.authorize_write(NetId(999), SOURCE, 1, 1, 0, 10),
        Err(EpochAuthorityError::EntityNotFound)
    );

    let mut authority = EpochSpatialAuthority::new();
    let mut proposal = proposal();
    proposal.entity = NetId(999);
    assert_eq!(
        authority.begin_handoff(proposal),
        Err(EpochAuthorityError::EntityNotFound)
    );
}

#[test]
fn handoff_cannot_be_started_with_a_stale_source_generation() {
    let mut authority = initial_authority();
    let mut stale = proposal();
    stale.source_lease_generation = 39;
    assert_eq!(
        authority.begin_handoff(stale),
        Err(EpochAuthorityError::StaleLeaseGeneration)
    );
}

#[test]
fn begin_handoff_freezes_source_and_denies_destination_until_commit() {
    let mut authority = initial_authority();
    let proposal = proposal();
    assert_eq!(
        authority.begin_handoff(proposal),
        Ok(TransitionDisposition::Applied)
    );
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 30),
        Err(EpochAuthorityError::EntityFrozen)
    );
    assert_eq!(
        authority.authorize_write(ENTITY, DESTINATION, 8, 41, 3, 30),
        Err(EpochAuthorityError::EntityFrozen)
    );
    assert_eq!(
        authority.get(ENTITY).expect("record").status,
        EntityAuthorityStatus::Frozen {
            handoff_id: proposal.handoff_id,
            destination_owner: DESTINATION,
            next_epoch: 8,
        }
    );
}

#[test]
fn exact_begin_handoff_retry_is_idempotent() {
    let mut authority = initial_authority();
    let proposal = proposal();
    assert_eq!(
        authority.begin_handoff(proposal),
        Ok(TransitionDisposition::Applied)
    );
    assert_eq!(
        authority.begin_handoff(proposal),
        Ok(TransitionDisposition::AlreadyApplied)
    );
}

#[test]
fn conflicting_proposal_for_frozen_entity_is_rejected() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");
    let mut changed = proposal;
    changed.destination_owner = PeerId(33);
    assert_eq!(
        authority.begin_handoff(changed),
        Err(EpochAuthorityError::HandoffConflict)
    );
}

#[test]
fn proposal_rejects_zero_id_digest_same_owner_and_epoch_skip() {
    let mut authority = initial_authority();
    let mut changed = proposal();
    changed.handoff_id = [0; 16];
    assert_eq!(
        authority.begin_handoff(changed),
        Err(EpochAuthorityError::InvalidHandoffId)
    );

    changed = proposal();
    changed.state_digest = [0; 32];
    assert_eq!(
        authority.begin_handoff(changed),
        Err(EpochAuthorityError::InvalidStateDigest)
    );

    changed = proposal();
    changed.destination_owner = SOURCE;
    assert_eq!(
        authority.begin_handoff(changed),
        Err(EpochAuthorityError::SameSourceAndDestination)
    );

    changed = proposal();
    changed.next_epoch = 9;
    assert_eq!(
        authority.begin_handoff(changed),
        Err(EpochAuthorityError::NonSequentialEpoch)
    );
}

#[test]
fn commit_requires_exact_frozen_source_version_digest_and_next_epoch() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");

    let mut bad = commit_receipt(proposal);
    bad.state_digest = [8; 32];
    assert_eq!(
        authority.apply_commit_receipt(bad),
        Err(EpochAuthorityError::ReceiptDoesNotMatchHandoff)
    );

    bad = commit_receipt(proposal);
    bad.destination_epoch = 9;
    assert_eq!(
        authority.apply_commit_receipt(bad),
        Err(EpochAuthorityError::ReceiptDoesNotMatchHandoff)
    );

    bad = commit_receipt(proposal);
    bad.state_version = 4;
    assert_eq!(
        authority.apply_commit_receipt(bad),
        Err(EpochAuthorityError::ReceiptDoesNotMatchHandoff)
    );

    assert_eq!(
        authority.get(ENTITY).expect("still present").status,
        EntityAuthorityStatus::Frozen {
            handoff_id: proposal.handoff_id,
            destination_owner: DESTINATION,
            next_epoch: 8,
        }
    );
}

#[test]
fn commit_requires_strictly_newer_destination_generation() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");
    let mut receipt = commit_receipt(proposal);
    receipt.destination_lease_generation = 40;
    assert_eq!(
        authority.apply_commit_receipt(receipt),
        Err(EpochAuthorityError::LeaseGenerationNotAdvanced)
    );
}

#[test]
fn commit_activates_destination_and_fences_stale_source() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");
    let receipt = commit_receipt(proposal);
    assert_eq!(
        authority.apply_commit_receipt(receipt),
        Ok(TransitionDisposition::Applied)
    );

    assert!(authority.authorize_write(ENTITY, DESTINATION, 8, 41, 3, 20).is_ok());
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 20),
        Err(EpochAuthorityError::WrongOwner)
    );
    assert_eq!(
        authority.authorize_write(ENTITY, DESTINATION, 7, 41, 3, 20),
        Err(EpochAuthorityError::StaleEpoch)
    );
    let view = authority.get(ENTITY).expect("record");
    assert_eq!(view.owner, DESTINATION);
    assert_eq!(view.epoch, 8);
    assert_eq!(view.lease_generation, 41);
    assert_eq!(view.state_version, 3);
    assert_eq!(view.status, EntityAuthorityStatus::Active);
}

#[test]
fn exact_commit_retry_is_idempotent() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");
    let receipt = commit_receipt(proposal);
    assert_eq!(
        authority.apply_commit_receipt(receipt),
        Ok(TransitionDisposition::Applied)
    );
    assert_eq!(
        authority.apply_commit_receipt(receipt),
        Ok(TransitionDisposition::AlreadyApplied)
    );
}

#[test]
fn handoff_id_cannot_be_reused_with_different_receipt_or_proposal() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");
    let receipt = commit_receipt(proposal);
    authority.apply_commit_receipt(receipt).expect("commit");

    let mut changed = receipt;
    changed.state_digest = [7; 32];
    assert_eq!(
        authority.apply_commit_receipt(changed),
        Err(EpochAuthorityError::HandoffIdCollision)
    );

    let mut changed_proposal = proposal;
    changed_proposal.destination_owner = PeerId(33);
    assert_eq!(
        authority.begin_handoff(changed_proposal),
        Err(EpochAuthorityError::HandoffIdCollision)
    );
}

#[test]
fn abort_reactivates_source_only_under_new_epoch_and_generation() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");
    let receipt = abort_receipt(proposal);
    assert_eq!(
        authority.apply_abort_receipt(receipt),
        Ok(TransitionDisposition::Applied)
    );

    assert!(authority.authorize_write(ENTITY, SOURCE, 8, 41, 3, 20).is_ok());
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 20),
        Err(EpochAuthorityError::StaleEpoch)
    );
    assert_eq!(
        authority.authorize_write(ENTITY, DESTINATION, 8, 41, 3, 20),
        Err(EpochAuthorityError::WrongOwner)
    );
}

#[test]
fn exact_abort_retry_is_idempotent() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");
    let receipt = abort_receipt(proposal);
    assert_eq!(
        authority.apply_abort_receipt(receipt),
        Ok(TransitionDisposition::Applied)
    );
    assert_eq!(
        authority.apply_abort_receipt(receipt),
        Ok(TransitionDisposition::AlreadyApplied)
    );
}

#[test]
fn abort_rejects_generation_regression_and_wrong_digest() {
    let mut authority = initial_authority();
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze");

    let mut receipt = abort_receipt(proposal);
    receipt.resumed_source_lease_generation = 40;
    assert_eq!(
        authority.apply_abort_receipt(receipt),
        Err(EpochAuthorityError::LeaseGenerationNotAdvanced)
    );

    receipt = abort_receipt(proposal);
    receipt.state_digest = [6; 32];
    assert_eq!(
        authority.apply_abort_receipt(receipt),
        Err(EpochAuthorityError::ReceiptDoesNotMatchHandoff)
    );
}

fn renewal_receipt(id: u8, previous: u64, next: u64) -> EntityAuthorityRenewalReceipt {
    EntityAuthorityRenewalReceipt {
        renewal_id: [id; 16],
        entity: ENTITY,
        owner: SOURCE,
        epoch: 7,
        previous_lease_generation: previous,
        new_lease_generation: next,
        state_version: 3,
        tick_window: SimulationTickWindow {
            valid_from_tick: 101,
            valid_through_tick: 200,
        },
    }
}

fn mutation_receipt(id: u8, previous: u64, next: u64) -> EntityMutationCommit {
    EntityMutationCommit {
        mutation_id: [id; 16],
        entity: ENTITY,
        actor: SOURCE,
        epoch: 7,
        lease_generation: 40,
        previous_state_version: previous,
        new_state_version: next,
        simulation_tick: 30,
        command_digest: [2; 32],
        effect_digest: [3; 32],
    }
}

#[test]
fn committed_mutation_advances_state_version_once() {
    let mut authority = initial_authority();
    let receipt = mutation_receipt(1, 3, 4);
    assert_eq!(
        authority.commit_mutation_receipt(receipt),
        Ok(TransitionDisposition::Applied)
    );
    assert_eq!(
        authority.commit_mutation_receipt(receipt),
        Ok(TransitionDisposition::AlreadyApplied)
    );
    assert_eq!(authority.get(ENTITY).expect("entity").state_version, 4);
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 30),
        Err(EpochAuthorityError::StaleStateVersion)
    );
    assert!(authority.authorize_write(ENTITY, SOURCE, 7, 40, 4, 30).is_ok());
}

#[test]
fn mutation_id_reuse_with_changed_effect_is_rejected() {
    let mut authority = initial_authority();
    let receipt = mutation_receipt(2, 3, 4);
    authority.commit_mutation_receipt(receipt).expect("commit");
    let mut conflicting = receipt;
    conflicting.effect_digest = [4; 32];
    assert_eq!(
        authority.commit_mutation_receipt(conflicting),
        Err(EpochAuthorityError::MutationIdCollision)
    );
    assert_eq!(authority.get(ENTITY).expect("entity").state_version, 4);
}

#[test]
fn mutation_receipt_rejects_invalid_ids_digests_and_version_jumps() {
    let mut authority = initial_authority();
    let mut receipt = mutation_receipt(0, 3, 4);
    assert_eq!(
        authority.commit_mutation_receipt(receipt),
        Err(EpochAuthorityError::InvalidMutationId)
    );

    receipt = mutation_receipt(3, 3, 4);
    receipt.command_digest = [0; 32];
    assert_eq!(
        authority.commit_mutation_receipt(receipt),
        Err(EpochAuthorityError::InvalidMutationDigest)
    );

    receipt = mutation_receipt(4, 3, 5);
    assert_eq!(
        authority.commit_mutation_receipt(receipt),
        Err(EpochAuthorityError::NonSequentialStateVersion)
    );

    receipt = mutation_receipt(5, u64::MAX, u64::MAX);
    assert_eq!(
        authority.commit_mutation_receipt(receipt),
        Err(EpochAuthorityError::StateVersionOverflow)
    );
}

#[test]
fn mutation_receipt_cannot_commit_while_entity_is_frozen() {
    let mut authority = initial_authority();
    authority.begin_handoff(proposal()).expect("freeze");
    assert_eq!(
        authority.commit_mutation_receipt(mutation_receipt(6, 3, 4)),
        Err(EpochAuthorityError::EntityFrozen)
    );
}

#[test]
fn sequential_mutation_receipts_advance_exact_versions() {
    let mut authority = initial_authority();
    authority
        .commit_mutation_receipt(mutation_receipt(7, 3, 4))
        .expect("first mutation");
    let mut second = mutation_receipt(8, 4, 5);
    second.command_digest = [5; 32];
    second.effect_digest = [6; 32];
    authority
        .commit_mutation_receipt(second)
        .expect("second mutation");
    assert_eq!(authority.get(ENTITY).expect("entity").state_version, 5);
}

#[test]
fn lease_renewal_advances_generation_without_changing_owner_epoch_or_version() {
    let mut authority = initial_authority();
    let receipt = renewal_receipt(1, 40, 41);
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Ok(TransitionDisposition::Applied)
    );
    let view = authority.get(ENTITY).expect("entity");
    assert_eq!(view.owner, SOURCE);
    assert_eq!(view.epoch, 7);
    assert_eq!(view.lease_generation, 41);
    assert_eq!(view.state_version, 3);
    assert!(authority.authorize_write(ENTITY, SOURCE, 7, 41, 3, 101).is_ok());
    assert_eq!(
        authority.authorize_write(ENTITY, SOURCE, 7, 40, 3, 101),
        Err(EpochAuthorityError::StaleLeaseGeneration)
    );
}

#[test]
fn exact_lease_renewal_retry_is_idempotent() {
    let mut authority = initial_authority();
    let receipt = renewal_receipt(2, 40, 41);
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Ok(TransitionDisposition::Applied)
    );
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Ok(TransitionDisposition::AlreadyApplied)
    );
}

#[test]
fn renewal_id_reuse_with_changed_content_is_rejected() {
    let mut authority = initial_authority();
    let receipt = renewal_receipt(3, 40, 41);
    authority.apply_lease_renewal(receipt).expect("renewal");
    let mut conflicting = receipt;
    conflicting.new_lease_generation = 42;
    assert_eq!(
        authority.apply_lease_renewal(conflicting),
        Err(EpochAuthorityError::RenewalIdCollision)
    );
}

#[test]
fn renewal_rejects_stale_owner_epoch_generation_and_version() {
    let mut authority = initial_authority();
    let mut receipt = renewal_receipt(4, 40, 41);
    receipt.owner = DESTINATION;
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Err(EpochAuthorityError::WrongOwner)
    );

    receipt = renewal_receipt(4, 40, 41);
    receipt.epoch = 6;
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Err(EpochAuthorityError::StaleEpoch)
    );

    receipt = renewal_receipt(4, 39, 41);
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Err(EpochAuthorityError::StaleLeaseGeneration)
    );

    receipt = renewal_receipt(4, 40, 41);
    receipt.state_version = 4;
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Err(EpochAuthorityError::StaleStateVersion)
    );
}

#[test]
fn renewal_rejects_invalid_id_window_and_non_advanced_generation() {
    let mut authority = initial_authority();
    let mut receipt = renewal_receipt(0, 40, 41);
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Err(EpochAuthorityError::InvalidRenewalId)
    );

    receipt = renewal_receipt(5, 40, 40);
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Err(EpochAuthorityError::LeaseGenerationNotAdvanced)
    );

    receipt = renewal_receipt(6, 40, 41);
    receipt.tick_window = SimulationTickWindow {
        valid_from_tick: 10,
        valid_through_tick: 9,
    };
    assert_eq!(
        authority.apply_lease_renewal(receipt),
        Err(EpochAuthorityError::InvalidTickWindow)
    );
}

#[test]
fn renewal_is_blocked_during_handoff() {
    let mut authority = initial_authority();
    authority.begin_handoff(proposal()).expect("freeze");
    assert_eq!(
        authority.apply_lease_renewal(renewal_receipt(7, 40, 41)),
        Err(EpochAuthorityError::EntityFrozen)
    );
}

#[test]
fn separate_entities_have_independent_authority_state() {
    let mut authority = initial_authority();
    let other = NetId(9002);
    authority
        .register_initial(InitialEntityAuthority {
            entity: other,
            owner: DESTINATION,
            epoch: 2,
            lease_generation: 3,
            state_version: 9,
            tick_window: WINDOW,
        })
        .expect("second entity");
    let proposal = proposal();
    authority.begin_handoff(proposal).expect("freeze first");

    assert!(authority.authorize_write(other, DESTINATION, 2, 3, 9, 30).is_ok());
    assert_eq!(authority.entity_count(), 2);
}
