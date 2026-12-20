//! FAS-CONF-01 integer-only hidden-state transition oracle.
//!
//! This is a deterministic reference relation, not a cryptographic protocol.
//! It defines the exact transition and recipient outputs that future MPC/ZK
//! implementations must reproduce.

#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateRoot(pub [u8; 32]);

/// Hiding/binding commitment to a player intent.
///
/// This is deliberately distinct from a state root. A production commitment
/// must hide low-entropy intent fields (such as coordinates and radius) from
/// public dictionary guessing and bind the exact canonical intent bytes.
/// A plain unsalted hash is not a hiding commitment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntentCommitment(pub [u8; 32]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlayerId(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PointMm {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HiddenEntity {
    pub entity_id: u32,
    pub owner: PlayerId,
    pub position: PointMm,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameState {
    pub match_id: u64,
    pub shard_id: u32,
    pub authority_epoch: u64,
    /// Visibility-budget epoch persists across FAS authority handovers.
    pub visibility_budget_epoch: u64,
    pub slot: u64,
    pub state_root: StateRoot,
    pub last_scanner_sequence: u64,
    /// Remaining visibility-query actions in this visibility-budget epoch.
    pub scans_remaining: u8,
    pub entity: HiddenEntity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuleProfile {
    pub scanner: PlayerId,
    pub entity_owner: PlayerId,
    pub ruleset_digest: [u8; 32],
    pub execution_profile_digest: [u8; 32],
    pub policy_digest: [u8; 32],
    /// Independent of authority_epoch; only policy-authorized budget reset changes it.
    pub visibility_budget_epoch: u64,
    pub max_world_abs_mm: i32,
    pub max_scan_radius_mm: i32,
    pub max_scans_per_visibility_budget_epoch: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScanIntent {
    pub player: PlayerId,
    pub sequence: u64,
    pub origin: PointMm,
    pub radius_mm: i32,
}

impl ScanIntent {
    /// Stable little-endian encoding for a scheme-specific intent commitment.
    pub fn canonical_bytes(self) -> Vec<u8> {
        const DOMAIN: &[u8] = b"FAS-SCAN-INTENT-V1";
        let mut bytes = Vec::with_capacity(DOMAIN.len() + 24);
        bytes.extend_from_slice(DOMAIN);
        bytes.extend_from_slice(&self.player.0.to_le_bytes());
        bytes.extend_from_slice(&self.sequence.to_le_bytes());
        bytes.extend_from_slice(&self.origin.x.to_le_bytes());
        bytes.extend_from_slice(&self.origin.y.to_le_bytes());
        bytes.extend_from_slice(&self.radius_mm.to_le_bytes());
        bytes
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransitionEnvelope {
    pub match_id: u64,
    pub shard_id: u32,
    pub authority_epoch: u64,
    pub slot: u64,
    pub prior_state_root: StateRoot,
    /// Opaque fixture commitment. A production value must hide low-entropy
    /// intent fields; a public unsalted hash is not sufficient.
    pub intent_commitment: IntentCommitment,
    pub ruleset_digest: [u8; 32],
    pub execution_profile_digest: [u8; 32],
    pub policy_digest: [u8; 32],
    pub intent: ScanIntent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransitionError {
    InvalidRuleProfile,
    MatchMismatch,
    ShardMismatch,
    WrongEpoch,
    WrongVisibilityBudgetEpoch { expected: u64, actual: u64 },
    WrongSlot { expected: u64, actual: u64 },
    SlotExhausted,
    PriorStateRootMismatch,
    RulesetMismatch,
    ExecutionProfileMismatch,
    PolicyDigestMismatch,
    WrongEntityOwner,
    UnauthorizedScanner,
    IntentSequenceMismatch { expected: u64, actual: u64 },
    IntentSequenceExhausted,
    QueryBudgetExhausted,
    ScanBudgetExceedsProfile,
    NegativeRadius,
    RadiusExceedsProfile,
    CoordinateOutOfBounds,
    ArithmeticOverflow,
}

impl RuleProfile {
    pub fn validate(self) -> Result<(), TransitionError> {
        if self.scanner == self.entity_owner
            || self.max_world_abs_mm <= 0
            || self.max_world_abs_mm > 1_000_000_000
            || self.max_scan_radius_mm <= 0
            || self.max_scan_radius_mm > 1_000_000_000
            || self.max_scans_per_visibility_budget_epoch == 0
        {
            return Err(TransitionError::InvalidRuleProfile);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublicEvent {
    ScanResolved { scanner: PlayerId, slot: u64 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScanResult {
    NoContact,
    ContactFound { entity_id: u32, position: PointMm },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PublicStatement {
    pub match_id: u64,
    pub shard_id: u32,
    pub authority_epoch: u64,
    pub slot: u64,
    pub prior_state_root: StateRoot,
    pub intent_commitment: IntentCommitment,
    pub visibility_budget_epoch: u64,
    pub ruleset_digest: [u8; 32],
    pub execution_profile_digest: [u8; 32],
    pub policy_digest: [u8; 32],
    pub scanner: PlayerId,
    pub intent_sequence: u64,
    pub event: PublicEvent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NextState {
    pub match_id: u64,
    pub shard_id: u32,
    pub authority_epoch: u64,
    pub visibility_budget_epoch: u64,
    pub slot: u64,
    pub last_scanner_sequence: u64,
    pub scans_remaining: u8,
    pub entity: HiddenEntity,
}

impl NextState {
    /// Stable little-endian fixture encoding; not a cryptographic commitment.
    pub fn canonical_bytes(self) -> Vec<u8> {
        const DOMAIN: &[u8] = b"FAS-NEXT-STATE-V2";
        let mut bytes = Vec::with_capacity(DOMAIN.len() + 61);
        bytes.extend_from_slice(DOMAIN);
        bytes.extend_from_slice(&self.match_id.to_le_bytes());
        bytes.extend_from_slice(&self.shard_id.to_le_bytes());
        bytes.extend_from_slice(&self.authority_epoch.to_le_bytes());
        bytes.extend_from_slice(&self.visibility_budget_epoch.to_le_bytes());
        bytes.extend_from_slice(&self.slot.to_le_bytes());
        bytes.extend_from_slice(&self.last_scanner_sequence.to_le_bytes());
        bytes.push(self.scans_remaining);
        bytes.extend_from_slice(&self.entity.entity_id.to_le_bytes());
        bytes.extend_from_slice(&self.entity.owner.0.to_le_bytes());
        bytes.extend_from_slice(&self.entity.position.x.to_le_bytes());
        bytes.extend_from_slice(&self.entity.position.y.to_le_bytes());
        bytes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransitionOutcome {
    pub statement: PublicStatement,
    pub next_state: NextState,
    scanner_result: ScanResult,
    entity_owner: PlayerId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecipientRole {
    Scanner(PlayerId),
    EntityOwner(PlayerId),
    Spectator,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecipientProjection {
    Scanner(ScanResult),
    EntityOwner { entity_id: u32, position: PointMm },
    Spectator(PublicEvent),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionError {
    UnauthorizedRecipient,
}

impl TransitionOutcome {
    /// Project only the output authorized for this recipient role.
    pub fn project_for(&self, role: RecipientRole) -> Result<RecipientProjection, ProjectionError> {
        match role {
            RecipientRole::Scanner(player) if player == self.statement.scanner => {
                Ok(RecipientProjection::Scanner(self.scanner_result))
            }
            RecipientRole::EntityOwner(player) if player == self.entity_owner => {
                Ok(RecipientProjection::EntityOwner {
                    entity_id: self.next_state.entity.entity_id,
                    position: self.next_state.entity.position,
                })
            }
            RecipientRole::Spectator => Ok(RecipientProjection::Spectator(self.statement.event)),
            _ => Err(ProjectionError::UnauthorizedRecipient),
        }
    }
}

/// Execute the frozen scan/reveal relation.
///
/// The caller supplies an opaque prior root. This function checks equality
/// binding but does not compute or authenticate the root. A proof/MPC candidate
/// must implement the same integer relation and independently bind its
/// cryptographic commitments to the canonical input/output encodings.
pub fn execute_transition(
    state: &GameState,
    profile: RuleProfile,
    envelope: TransitionEnvelope,
) -> Result<TransitionOutcome, TransitionError> {
    profile.validate()?;

    if envelope.match_id != state.match_id {
        return Err(TransitionError::MatchMismatch);
    }
    if envelope.shard_id != state.shard_id {
        return Err(TransitionError::ShardMismatch);
    }
    if envelope.authority_epoch != state.authority_epoch {
        return Err(TransitionError::WrongEpoch);
    }
    if state.visibility_budget_epoch != profile.visibility_budget_epoch {
        return Err(TransitionError::WrongVisibilityBudgetEpoch {
            expected: profile.visibility_budget_epoch,
            actual: state.visibility_budget_epoch,
        });
    }
    let expected_slot = state
        .slot
        .checked_add(1)
        .ok_or(TransitionError::SlotExhausted)?;
    if envelope.slot != expected_slot {
        return Err(TransitionError::WrongSlot {
            expected: expected_slot,
            actual: envelope.slot,
        });
    }
    if envelope.prior_state_root != state.state_root {
        return Err(TransitionError::PriorStateRootMismatch);
    }
    if envelope.ruleset_digest != profile.ruleset_digest {
        return Err(TransitionError::RulesetMismatch);
    }
    if envelope.execution_profile_digest != profile.execution_profile_digest {
        return Err(TransitionError::ExecutionProfileMismatch);
    }
    if envelope.policy_digest != profile.policy_digest {
        return Err(TransitionError::PolicyDigestMismatch);
    }
    if state.entity.owner != profile.entity_owner {
        return Err(TransitionError::WrongEntityOwner);
    }
    if state.scans_remaining == 0 {
        return Err(TransitionError::QueryBudgetExhausted);
    }
    if state.scans_remaining > profile.max_scans_per_visibility_budget_epoch {
        return Err(TransitionError::ScanBudgetExceedsProfile);
    }
    if envelope.intent.player != profile.scanner {
        return Err(TransitionError::UnauthorizedScanner);
    }

    let expected_sequence = state
        .last_scanner_sequence
        .checked_add(1)
        .ok_or(TransitionError::IntentSequenceExhausted)?;
    if envelope.intent.sequence != expected_sequence {
        return Err(TransitionError::IntentSequenceMismatch {
            expected: expected_sequence,
            actual: envelope.intent.sequence,
        });
    }

    if envelope.intent.radius_mm < 0 {
        return Err(TransitionError::NegativeRadius);
    }
    if envelope.intent.radius_mm > profile.max_scan_radius_mm {
        return Err(TransitionError::RadiusExceedsProfile);
    }
    validate_point(envelope.intent.origin, profile.max_world_abs_mm)?;
    validate_point(state.entity.position, profile.max_world_abs_mm)?;

    let dx = i64::from(state.entity.position.x) - i64::from(envelope.intent.origin.x);
    let dy = i64::from(state.entity.position.y) - i64::from(envelope.intent.origin.y);
    let dx_squared = dx
        .checked_mul(dx)
        .ok_or(TransitionError::ArithmeticOverflow)?;
    let dy_squared = dy
        .checked_mul(dy)
        .ok_or(TransitionError::ArithmeticOverflow)?;
    let distance_squared = dx_squared
        .checked_add(dy_squared)
        .ok_or(TransitionError::ArithmeticOverflow)?;
    let radius = i64::from(envelope.intent.radius_mm);
    let radius_squared = radius
        .checked_mul(radius)
        .ok_or(TransitionError::ArithmeticOverflow)?;

    let scanner_result = if distance_squared <= radius_squared {
        ScanResult::ContactFound {
            entity_id: state.entity.entity_id,
            position: state.entity.position,
        }
    } else {
        ScanResult::NoContact
    };

    let event = PublicEvent::ScanResolved {
        scanner: profile.scanner,
        slot: envelope.slot,
    };
    let statement = PublicStatement {
        match_id: envelope.match_id,
        shard_id: envelope.shard_id,
        authority_epoch: envelope.authority_epoch,
        slot: envelope.slot,
        prior_state_root: envelope.prior_state_root,
        intent_commitment: envelope.intent_commitment,
        visibility_budget_epoch: state.visibility_budget_epoch,
        ruleset_digest: envelope.ruleset_digest,
        execution_profile_digest: envelope.execution_profile_digest,
        policy_digest: envelope.policy_digest,
        scanner: envelope.intent.player,
        intent_sequence: envelope.intent.sequence,
        event,
    };
    let next_state = NextState {
        match_id: state.match_id,
        shard_id: state.shard_id,
        authority_epoch: state.authority_epoch,
        visibility_budget_epoch: state.visibility_budget_epoch,
        slot: envelope.slot,
        last_scanner_sequence: envelope.intent.sequence,
        scans_remaining: state.scans_remaining - 1,
        entity: state.entity,
    };

    Ok(TransitionOutcome {
        statement,
        next_state,
        scanner_result,
        entity_owner: profile.entity_owner,
    })
}

fn validate_point(point: PointMm, bound: i32) -> Result<(), TransitionError> {
    let x = i64::from(point.x).abs();
    let y = i64::from(point.y).abs();
    if x > i64::from(bound) || y > i64::from(bound) {
        return Err(TransitionError::CoordinateOutOfBounds);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MATCH_ID: u64 = 41;
    const SHARD_ID: u32 = 2;
    const EPOCH: u64 = 9;
    const SCANNER: PlayerId = PlayerId(1);
    const OWNER: PlayerId = PlayerId(2);
    const ROOT: StateRoot = StateRoot([0xA5; 32]);
    const INTENT_COMMITMENT: IntentCommitment = IntentCommitment([0x44; 32]);
    const VISIBILITY_BUDGET_EPOCH: u64 = 3;
    const RULESET: [u8; 32] = [0x11; 32];
    const EXECUTION: [u8; 32] = [0x22; 32];
    const POLICY: [u8; 32] = [0x33; 32];

    fn profile() -> RuleProfile {
        RuleProfile {
            scanner: SCANNER,
            entity_owner: OWNER,
            ruleset_digest: RULESET,
            execution_profile_digest: EXECUTION,
            policy_digest: POLICY,
            visibility_budget_epoch: VISIBILITY_BUDGET_EPOCH,
            max_world_abs_mm: 1_000_000,
            max_scan_radius_mm: 100_000,
            max_scans_per_visibility_budget_epoch: 1,
        }
    }

    fn state(position: PointMm) -> GameState {
        state_with_root(position, ROOT)
    }

    fn state_with_root(position: PointMm, state_root: StateRoot) -> GameState {
        GameState {
            match_id: MATCH_ID,
            shard_id: SHARD_ID,
            authority_epoch: EPOCH,
            visibility_budget_epoch: VISIBILITY_BUDGET_EPOCH,
            slot: 4,
            state_root,
            last_scanner_sequence: 7,
            scans_remaining: 1,
            entity: HiddenEntity {
                entity_id: 77,
                owner: OWNER,
                position,
            },
        }
    }

    fn envelope(radius_mm: i32) -> TransitionEnvelope {
        TransitionEnvelope {
            match_id: MATCH_ID,
            shard_id: SHARD_ID,
            authority_epoch: EPOCH,
            slot: 5,
            prior_state_root: ROOT,
            intent_commitment: INTENT_COMMITMENT,
            ruleset_digest: RULESET,
            execution_profile_digest: EXECUTION,
            policy_digest: POLICY,
            intent: ScanIntent {
                player: SCANNER,
                sequence: 8,
                origin: PointMm { x: 0, y: 0 },
                radius_mm,
            },
        }
    }

    fn execute(position: PointMm, radius_mm: i32) -> Result<TransitionOutcome, TransitionError> {
        execute_transition(&state(position), profile(), envelope(radius_mm))
    }

    #[test]
    fn scanner_receives_coordinates_after_a_successful_reveal() {
        let outcome = execute(PointMm { x: 3, y: 4 }, 5).expect("valid scan");
        assert_eq!(
            outcome.project_for(RecipientRole::Scanner(SCANNER)),
            Ok(RecipientProjection::Scanner(ScanResult::ContactFound {
                entity_id: 77,
                position: PointMm { x: 3, y: 4 }
            }))
        );
    }

    #[test]
    fn reveal_radius_boundary_is_inclusive() {
        let outcome = execute(PointMm { x: 3, y: 4 }, 5).expect("valid boundary scan");
        assert!(matches!(
            outcome.project_for(RecipientRole::Scanner(SCANNER)),
            Ok(RecipientProjection::Scanner(
                ScanResult::ContactFound { .. }
            ))
        ));
    }

    #[test]
    fn scanner_gets_no_contact_outside_the_radius() {
        let outcome = execute(PointMm { x: 30, y: 40 }, 5).expect("valid miss");
        assert_eq!(
            outcome.project_for(RecipientRole::Scanner(SCANNER)),
            Ok(RecipientProjection::Scanner(ScanResult::NoContact))
        );
    }

    #[test]
    fn public_statement_and_spectator_view_do_not_reveal_hit_or_miss() {
        let hit = execute(PointMm { x: 3, y: 4 }, 5).expect("valid hit");
        let miss_world = state_with_root(PointMm { x: 30, y: 40 }, StateRoot([0xB6; 32]));
        let miss_envelope = TransitionEnvelope {
            prior_state_root: miss_world.state_root,
            ..envelope(5)
        };
        let miss = execute_transition(&miss_world, profile(), miss_envelope).expect("valid miss");

        assert_eq!(hit.statement.event, miss.statement.event);
        assert_eq!(
            hit.project_for(RecipientRole::Spectator),
            miss.project_for(RecipientRole::Spectator)
        );
    }

    #[test]
    fn spectator_receives_no_entity_coordinates() {
        let outcome = execute(PointMm { x: 3, y: 4 }, 5).expect("valid hit");
        assert_eq!(
            outcome.project_for(RecipientRole::Spectator),
            Ok(RecipientProjection::Spectator(PublicEvent::ScanResolved {
                scanner: SCANNER,
                slot: 5
            }))
        );
    }

    #[test]
    fn entity_owner_retains_its_own_coordinate_view() {
        let outcome = execute(PointMm { x: 31, y: -12 }, 5).expect("valid miss");
        assert_eq!(
            outcome.project_for(RecipientRole::EntityOwner(OWNER)),
            Ok(RecipientProjection::EntityOwner {
                entity_id: 77,
                position: PointMm { x: 31, y: -12 }
            })
        );
    }

    #[test]
    fn other_players_cannot_request_scanner_or_owner_views() {
        let outcome = execute(PointMm { x: 3, y: 4 }, 5).expect("valid hit");
        assert_eq!(
            outcome.project_for(RecipientRole::Scanner(PlayerId(9))),
            Err(ProjectionError::UnauthorizedRecipient)
        );
        assert_eq!(
            outcome.project_for(RecipientRole::EntityOwner(PlayerId(9))),
            Err(ProjectionError::UnauthorizedRecipient)
        );
    }

    #[test]
    fn public_statement_binds_the_opaque_intent_commitment() {
        let outcome = execute(PointMm { x: 3, y: 4 }, 5).expect("valid hit");
        assert_eq!(outcome.statement.intent_commitment, INTENT_COMMITMENT);
    }

    #[test]
    fn intent_canonical_encoding_is_fixed_width_and_repeatable() {
        let intent = ScanIntent {
            player: SCANNER,
            sequence: 8,
            origin: PointMm { x: -3, y: 4 },
            radius_mm: 5,
        };
        let mut expected = Vec::with_capacity(b"FAS-SCAN-INTENT-V1".len() + 24);
        expected.extend_from_slice(b"FAS-SCAN-INTENT-V1");
        expected.extend_from_slice(&1_u32.to_le_bytes());
        expected.extend_from_slice(&8_u64.to_le_bytes());
        expected.extend_from_slice(&(-3_i32).to_le_bytes());
        expected.extend_from_slice(&4_i32.to_le_bytes());
        expected.extend_from_slice(&5_i32.to_le_bytes());

        assert_eq!(intent.canonical_bytes(), expected);
        assert_eq!(
            intent.canonical_bytes().len(),
            b"FAS-SCAN-INTENT-V1".len() + 24
        );
    }

    #[test]
    fn match_and_shard_bindings_are_checked() {
        let world = state(PointMm { x: 3, y: 4 });
        let mut request = envelope(5);
        request.match_id += 1;
        assert_eq!(
            execute_transition(&world, profile(), request),
            Err(TransitionError::MatchMismatch)
        );

        let mut request = envelope(5);
        request.shard_id += 1;
        assert_eq!(
            execute_transition(&world, profile(), request),
            Err(TransitionError::ShardMismatch)
        );
    }

    #[test]
    fn entity_owner_must_match_the_declared_rule_profile() {
        let mut world = state(PointMm { x: 3, y: 4 });
        world.entity.owner = PlayerId(99);
        assert_eq!(
            execute_transition(&world, profile(), envelope(5)),
            Err(TransitionError::WrongEntityOwner)
        );
    }

    #[test]
    fn stale_authority_epoch_is_rejected() {
        let mut request = envelope(5);
        request.authority_epoch -= 1;
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), profile(), request),
            Err(TransitionError::WrongEpoch)
        );
    }

    #[test]
    fn wrong_prior_state_root_is_rejected() {
        let mut request = envelope(5);
        request.prior_state_root = StateRoot([0xFF; 32]);
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), profile(), request),
            Err(TransitionError::PriorStateRootMismatch)
        );
    }

    #[test]
    fn mismatched_ruleset_execution_profile_and_policy_are_rejected() {
        let world = state(PointMm { x: 3, y: 4 });
        let mut request = envelope(5);

        request.ruleset_digest[0] ^= 1;
        assert_eq!(
            execute_transition(&world, profile(), request),
            Err(TransitionError::RulesetMismatch)
        );

        let mut request = envelope(5);
        request.execution_profile_digest[0] ^= 1;
        assert_eq!(
            execute_transition(&world, profile(), request),
            Err(TransitionError::ExecutionProfileMismatch)
        );

        let mut request = envelope(5);
        request.policy_digest[0] ^= 1;
        assert_eq!(
            execute_transition(&world, profile(), request),
            Err(TransitionError::PolicyDigestMismatch)
        );
    }

    #[test]
    fn unauthorized_scanner_is_rejected() {
        let mut request = envelope(5);
        request.intent.player = PlayerId(99);
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), profile(), request),
            Err(TransitionError::UnauthorizedScanner)
        );
    }

    #[test]
    fn replayed_or_skipped_intent_sequence_is_rejected() {
        let mut request = envelope(5);
        request.intent.sequence = 7;
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), profile(), request),
            Err(TransitionError::IntentSequenceMismatch {
                expected: 8,
                actual: 7
            })
        );
    }

    #[test]
    fn slot_must_advance_by_exactly_one() {
        let mut request = envelope(5);
        request.slot = 6;
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), profile(), request),
            Err(TransitionError::WrongSlot {
                expected: 5,
                actual: 6
            })
        );
    }

    #[test]
    fn negative_and_over_profile_scan_radii_are_rejected() {
        assert_eq!(
            execute(PointMm { x: 3, y: 4 }, -1),
            Err(TransitionError::NegativeRadius)
        );
        assert_eq!(
            execute(PointMm { x: 3, y: 4 }, 100_001),
            Err(TransitionError::RadiusExceedsProfile)
        );
    }

    #[test]
    fn coordinates_outside_declared_world_bounds_are_rejected() {
        let outcome = execute_transition(
            &state(PointMm { x: 1_000_001, y: 0 }),
            profile(),
            envelope(5),
        );
        assert_eq!(outcome, Err(TransitionError::CoordinateOutOfBounds));
    }

    #[test]
    fn invalid_rule_profiles_fail_closed() {
        let mut rules = profile();
        rules.scanner = rules.entity_owner;
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), rules, envelope(5)),
            Err(TransitionError::InvalidRuleProfile)
        );

        let mut rules = profile();
        rules.max_world_abs_mm = i32::MAX;
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), rules, envelope(5)),
            Err(TransitionError::InvalidRuleProfile)
        );
    }

    #[test]
    fn next_state_encoding_is_stable_and_contains_no_policy_dependent_projection() {
        let hit = execute(PointMm { x: 3, y: 4 }, 5).expect("valid hit");
        let miss = execute(PointMm { x: 30, y: 40 }, 5).expect("valid miss");

        let hit_bytes = hit.next_state.canonical_bytes();
        let miss_bytes = miss.next_state.canonical_bytes();
        assert_ne!(hit_bytes, miss_bytes);

        let rebuilt = execute(PointMm { x: 3, y: 4 }, 5).expect("repeat fixture");
        assert_eq!(hit_bytes, rebuilt.next_state.canonical_bytes());
        assert_eq!(hit_bytes.len(), b"FAS-NEXT-STATE-V2".len() + 61);
    }

    #[test]
    fn each_scan_consumes_the_query_budget_on_hit_and_miss() {
        let hit = execute(PointMm { x: 3, y: 4 }, 5).expect("valid hit");
        let miss_world = state_with_root(PointMm { x: 30, y: 40 }, StateRoot([0xB6; 32]));
        let miss = execute_transition(
            &miss_world,
            profile(),
            TransitionEnvelope {
                prior_state_root: miss_world.state_root,
                ..envelope(5)
            },
        )
        .expect("valid miss");

        assert_eq!(hit.next_state.scans_remaining, 0);
        assert_eq!(miss.next_state.scans_remaining, 0);
    }

    #[test]
    fn second_probe_in_same_epoch_is_rejected_after_budget_is_spent() {
        let first = execute(PointMm { x: 3, y: 4 }, 5).expect("first authorized scan");
        let next_root = StateRoot([0xB6; 32]);
        let next_state = GameState {
            match_id: first.next_state.match_id,
            shard_id: first.next_state.shard_id,
            authority_epoch: first.next_state.authority_epoch,
            visibility_budget_epoch: first.next_state.visibility_budget_epoch,
            slot: first.next_state.slot,
            state_root: next_root,
            last_scanner_sequence: first.next_state.last_scanner_sequence,
            scans_remaining: first.next_state.scans_remaining,
            entity: first.next_state.entity,
        };
        let next_intent = ScanIntent {
            player: SCANNER,
            sequence: 9,
            origin: PointMm { x: 1, y: 1 },
            radius_mm: 5,
        };
        let request = TransitionEnvelope {
            match_id: next_state.match_id,
            shard_id: next_state.shard_id,
            authority_epoch: next_state.authority_epoch,
            slot: next_state.slot + 1,
            prior_state_root: next_root,
            intent_commitment: IntentCommitment([0x55; 32]),
            ruleset_digest: RULESET,
            execution_profile_digest: EXECUTION,
            policy_digest: POLICY,
            intent: next_intent,
        };

        assert_eq!(
            execute_transition(&next_state, profile(), request),
            Err(TransitionError::QueryBudgetExhausted)
        );
    }

    #[test]
    fn visibility_budget_epoch_is_separate_from_authority_epoch() {
        assert_ne!(EPOCH, VISIBILITY_BUDGET_EPOCH);
        let outcome = execute(PointMm { x: 3, y: 4 }, 5).expect("valid scan");
        assert_eq!(outcome.statement.authority_epoch, EPOCH);
        assert_eq!(
            outcome.statement.visibility_budget_epoch,
            VISIBILITY_BUDGET_EPOCH
        );
        assert_eq!(
            outcome.next_state.visibility_budget_epoch,
            VISIBILITY_BUDGET_EPOCH
        );
    }

    #[test]
    fn profile_cannot_silently_change_the_visibility_budget_epoch() {
        let mut rules = profile();
        rules.visibility_budget_epoch += 1;
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), rules, envelope(5)),
            Err(TransitionError::WrongVisibilityBudgetEpoch {
                expected: VISIBILITY_BUDGET_EPOCH + 1,
                actual: VISIBILITY_BUDGET_EPOCH,
            })
        );
    }

    #[test]
    fn authority_handover_does_not_replenish_visibility_budget() {
        let first = execute(PointMm { x: 3, y: 4 }, 5).expect("first authorized scan");
        let next_root = StateRoot([0xB7; 32]);
        let handed_over_state = GameState {
            match_id: first.next_state.match_id,
            shard_id: first.next_state.shard_id,
            authority_epoch: first.next_state.authority_epoch + 1,
            visibility_budget_epoch: first.next_state.visibility_budget_epoch,
            slot: first.next_state.slot,
            state_root: next_root,
            last_scanner_sequence: first.next_state.last_scanner_sequence,
            scans_remaining: first.next_state.scans_remaining,
            entity: first.next_state.entity,
        };
        let request = TransitionEnvelope {
            match_id: handed_over_state.match_id,
            shard_id: handed_over_state.shard_id,
            authority_epoch: handed_over_state.authority_epoch,
            slot: handed_over_state.slot + 1,
            prior_state_root: next_root,
            intent_commitment: IntentCommitment([0x56; 32]),
            intent: ScanIntent {
                player: SCANNER,
                sequence: 9,
                origin: PointMm { x: 1, y: 1 },
                radius_mm: 5,
            },
            ..envelope(5)
        };

        assert_eq!(
            execute_transition(&handed_over_state, profile(), request),
            Err(TransitionError::QueryBudgetExhausted)
        );
    }

    #[test]
    fn state_with_budget_above_profile_limit_is_rejected() {
        let mut world = state(PointMm { x: 3, y: 4 });
        world.scans_remaining = 2;
        assert_eq!(
            execute_transition(&world, profile(), envelope(5)),
            Err(TransitionError::ScanBudgetExceedsProfile)
        );
    }

    #[test]
    fn zero_query_budget_profile_is_invalid() {
        let mut rules = profile();
        rules.max_scans_per_visibility_budget_epoch = 0;
        assert_eq!(
            execute_transition(&state(PointMm { x: 3, y: 4 }), rules, envelope(5)),
            Err(TransitionError::InvalidRuleProfile)
        );
    }

    #[test]
    fn slot_and_sequence_overflow_fail_closed() {
        let mut world = state(PointMm { x: 3, y: 4 });
        world.slot = u64::MAX;
        assert_eq!(
            execute_transition(&world, profile(), envelope(5)),
            Err(TransitionError::SlotExhausted)
        );

        let mut world = state(PointMm { x: 3, y: 4 });
        world.last_scanner_sequence = u64::MAX;
        assert_eq!(
            execute_transition(&world, profile(), envelope(5)),
            Err(TransitionError::IntentSequenceExhausted)
        );
    }
}
