//! FAS-005 recipient-scoped visibility projection model.
//!
//! This crate is a deterministic policy/projection test model. It has no
//! cryptographic commitments, signatures, networking, or Byzantine-confidential
//! computation. Omitted fields are excluded from the generated projection;
//! the model cannot stop an actor that already knows the plaintext state from
//! disclosing it through an out-of-band channel.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

pub type MatchId = u64;
pub type ShardId = u32;
pub type Epoch = u64;
pub type Tick = u64;
pub type DisclosureSequence = u64;
pub type PlayerId = u32;
pub type TeamId = u16;
pub type FieldId = u32;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Recipient {
    pub player: PlayerId,
    pub team: TeamId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FieldValue {
    Integer(i64),
    Boolean(bool),
    Text(String),
}

/// A missing rule is always denied. The policy is separate from the state so
/// game data cannot silently declare itself visible.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisibilityRule {
    Public,
    TeamOnly(TeamId),
    RecipientOnly(PlayerId),
    RevealAt(Tick),
    Secret,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VisibilityPolicy {
    pub epoch: Epoch,
    pub digest: [u8; 32],
    pub rules: BTreeMap<FieldId, VisibilityRule>,
}

impl VisibilityPolicy {
    pub fn new(
        epoch: Epoch,
        digest: [u8; 32],
        rules: impl IntoIterator<Item = (FieldId, VisibilityRule)>,
    ) -> Result<Self, DisclosureError> {
        let mut rule_map = BTreeMap::new();
        for (field_id, rule) in rules {
            if rule_map.insert(field_id, rule).is_some() {
                return Err(DisclosureError::DuplicatePolicyField(field_id));
            }
        }
        Ok(Self {
            epoch,
            digest,
            rules: rule_map,
        })
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WorldState {
    pub fields: BTreeMap<FieldId, FieldValue>,
}

impl WorldState {
    pub fn new(
        fields: impl IntoIterator<Item = (FieldId, FieldValue)>,
    ) -> Result<Self, DisclosureError> {
        let mut field_map = BTreeMap::new();
        for (field_id, value) in fields {
            if field_map.insert(field_id, value).is_some() {
                return Err(DisclosureError::DuplicateWorldField(field_id));
            }
        }
        Ok(Self { fields: field_map })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectionHeader {
    pub match_id: MatchId,
    pub shard: ShardId,
    pub authority_epoch: Epoch,
    pub tick: Tick,
    pub disclosure_sequence: DisclosureSequence,
    pub recipient: Recipient,
    pub parent_state_root: [u8; 32],
    pub policy_digest: [u8; 32],
    pub execution_profile_digest: [u8; 32],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Projection {
    pub header: ProjectionHeader,
    pub fields: BTreeMap<FieldId, FieldValue>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DisclosureError {
    DuplicatePolicyField(FieldId),
    DuplicateWorldField(FieldId),
    PolicyEpochMismatch {
        expected: Epoch,
        actual: Epoch,
    },
    PolicyDigestMismatch,
    HeaderMismatch,
    ProjectionMismatch,
}

fn is_disclosable(
    rule: VisibilityRule,
    recipient: Recipient,
    tick: Tick,
) -> bool {
    match rule {
        VisibilityRule::Public => true,
        VisibilityRule::TeamOnly(team) => recipient.team == team,
        VisibilityRule::RecipientOnly(player) => recipient.player == player,
        VisibilityRule::RevealAt(reveal_tick) => tick >= reveal_tick,
        VisibilityRule::Secret => false,
    }
}

/// Build a deterministic recipient-specific projection.
///
/// Policy omissions are default-deny. BTreeMap iteration produces stable field
/// ordering within this model; it is not a substitute for a canonical wire
/// encoding specification.
pub fn project(
    world: &WorldState,
    policy: &VisibilityPolicy,
    header: ProjectionHeader,
) -> Result<Projection, DisclosureError> {
    if header.authority_epoch != policy.epoch {
        return Err(DisclosureError::PolicyEpochMismatch {
            expected: policy.epoch,
            actual: header.authority_epoch,
        });
    }
    if header.policy_digest != policy.digest {
        return Err(DisclosureError::PolicyDigestMismatch);
    }

    let mut disclosed = BTreeMap::new();
    for (field_id, value) in &world.fields {
        let Some(rule) = policy.rules.get(field_id).copied() else {
            // Unknown fields have no visibility authorization.
            continue;
        };

        if is_disclosable(rule, header.recipient, header.tick) {
            disclosed.insert(*field_id, value.clone());
        }
    }

    Ok(Projection {
        header,
        fields: disclosed,
    })
}

/// Recompute the exact recipient projection and reject any altered header,
/// missing field, extra field, or changed value.
///
/// The caller must independently obtain the expected header, world state, and
/// policy. This comparison is a test/model boundary, not cryptographic proof.
pub fn verify_projection(
    world: &WorldState,
    policy: &VisibilityPolicy,
    expected_header: &ProjectionHeader,
    supplied: &Projection,
) -> Result<(), DisclosureError> {
    if &supplied.header != expected_header {
        return Err(DisclosureError::HeaderMismatch);
    }

    let expected = project(world, policy, expected_header.clone())?;
    if supplied.fields != expected.fields {
        return Err(DisclosureError::ProjectionMismatch);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MATCH: MatchId = 500;
    const SHARD: ShardId = 3;
    const EPOCH: Epoch = 8;
    const POLICY_DIGEST: [u8; 32] = [0xA1; 32];
    const EXECUTION_DIGEST: [u8; 32] = [0xB2; 32];
    const STATE_ROOT: [u8; 32] = [0xC3; 32];

    fn state() -> WorldState {
        WorldState::new([
            (1, FieldValue::Integer(12)),          // public score
            (2, FieldValue::Text("north".into())), // team-scoped position
            (3, FieldValue::Integer(75)),          // recipient-scoped health
            (4, FieldValue::Boolean(true)),        // delayed reveal
            (5, FieldValue::Text("secret".into())), // never disclose
            (6, FieldValue::Integer(999)),         // no policy rule: deny
        ])
        .expect("fixture field IDs are unique")
    }

    fn policy() -> VisibilityPolicy {
        VisibilityPolicy::new(
            EPOCH,
            POLICY_DIGEST,
            [
                (1, VisibilityRule::Public),
                (2, VisibilityRule::TeamOnly(4)),
                (3, VisibilityRule::RecipientOnly(7)),
                (4, VisibilityRule::RevealAt(50)),
                (5, VisibilityRule::Secret),
                // Field 6 intentionally has no rule.
            ],
        )
        .expect("fixture policy field IDs are unique")
    }

    fn header(recipient: Recipient, tick: Tick, sequence: u64) -> ProjectionHeader {
        ProjectionHeader {
            match_id: MATCH,
            shard: SHARD,
            authority_epoch: EPOCH,
            tick,
            disclosure_sequence: sequence,
            recipient,
            parent_state_root: STATE_ROOT,
            policy_digest: POLICY_DIGEST,
            execution_profile_digest: EXECUTION_DIGEST,
        }
    }

    #[test]
    fn projection_is_recipient_scoped_and_default_deny() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 7, team: 4 };

        let before_reveal = project(&world, &policy, header(recipient, 49, 1))
            .expect("policy and header match");

        assert_eq!(
            before_reveal.fields.keys().copied().collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        assert!(!before_reveal.fields.contains_key(&4));
        assert!(!before_reveal.fields.contains_key(&5));
        assert!(!before_reveal.fields.contains_key(&6));

        let after_reveal = project(&world, &policy, header(recipient, 50, 2))
            .expect("conditional reveal is now authorized");
        assert_eq!(
            after_reveal.fields.keys().copied().collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
    }

    #[test]
    fn another_player_on_same_team_gets_team_data_but_not_private_health() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 8, team: 4 };
        let projection = project(&world, &policy, header(recipient, 60, 1))
            .expect("policy and header match");

        assert!(projection.fields.contains_key(&1));
        assert!(projection.fields.contains_key(&2));
        assert!(!projection.fields.contains_key(&3));
        assert!(projection.fields.contains_key(&4));
        assert!(!projection.fields.contains_key(&5));
        assert!(!projection.fields.contains_key(&6));
    }

    #[test]
    fn opposing_team_gets_only_public_and_conditionally_revealed_fields() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 10, team: 9 };
        let projection = project(&world, &policy, header(recipient, 60, 1))
            .expect("policy and header match");

        assert_eq!(
            projection.fields.keys().copied().collect::<Vec<_>>(),
            vec![1, 4]
        );
    }

    #[test]
    fn verifier_rejects_extra_hidden_field() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 7, team: 4 };
        let expected_header = header(recipient, 49, 1);
        let mut supplied = project(&world, &policy, expected_header.clone())
            .expect("projection should build");

        supplied.fields.insert(5, FieldValue::Text("secret".into()));

        assert_eq!(
            verify_projection(&world, &policy, &expected_header, &supplied),
            Err(DisclosureError::ProjectionMismatch)
        );
    }

    #[test]
    fn verifier_rejects_missing_or_modified_authorized_field() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 7, team: 4 };
        let expected_header = header(recipient, 49, 1);
        let mut supplied = project(&world, &policy, expected_header.clone())
            .expect("projection should build");

        supplied.fields.remove(&2);

        assert_eq!(
            verify_projection(&world, &policy, &expected_header, &supplied),
            Err(DisclosureError::ProjectionMismatch)
        );
    }

    #[test]
    fn verifier_rejects_recipient_epoch_sequence_root_and_policy_header_changes() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 7, team: 4 };
        let expected_header = header(recipient, 49, 3);
        let supplied = project(&world, &policy, expected_header.clone())
            .expect("projection should build");

        let mut wrong_recipient = expected_header.clone();
        wrong_recipient.recipient = Recipient { player: 8, team: 4 };
        assert_eq!(
            verify_projection(&world, &policy, &wrong_recipient, &supplied),
            Err(DisclosureError::HeaderMismatch)
        );

        let mut stale_epoch = expected_header.clone();
        stale_epoch.authority_epoch = EPOCH - 1;
        assert_eq!(
            verify_projection(&world, &policy, &stale_epoch, &supplied),
            Err(DisclosureError::HeaderMismatch)
        );

        let mut replayed_sequence = expected_header.clone();
        replayed_sequence.disclosure_sequence = 2;
        assert_eq!(
            verify_projection(&world, &policy, &replayed_sequence, &supplied),
            Err(DisclosureError::HeaderMismatch)
        );

        let mut wrong_parent = expected_header.clone();
        wrong_parent.parent_state_root = [0xDD; 32];
        assert_eq!(
            verify_projection(&world, &policy, &wrong_parent, &supplied),
            Err(DisclosureError::HeaderMismatch)
        );

        let mut wrong_policy = expected_header;
        wrong_policy.policy_digest = [0xEE; 32];
        assert_eq!(
            verify_projection(&world, &policy, &wrong_policy, &supplied),
            Err(DisclosureError::HeaderMismatch)
        );
    }

    #[test]
    fn project_rejects_epoch_or_policy_digest_mismatch() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 7, team: 4 };

        let mut wrong_epoch = header(recipient, 10, 1);
        wrong_epoch.authority_epoch = EPOCH + 1;
        assert_eq!(
            project(&world, &policy, wrong_epoch),
            Err(DisclosureError::PolicyEpochMismatch {
                expected: EPOCH,
                actual: EPOCH + 1
            })
        );

        let mut wrong_digest = header(recipient, 10, 1);
        wrong_digest.policy_digest = [0xFF; 32];
        assert_eq!(
            project(&world, &policy, wrong_digest),
            Err(DisclosureError::PolicyDigestMismatch)
        );
    }

    #[test]
    fn field_projection_order_is_deterministic() {
        let world = state();
        let policy = policy();
        let recipient = Recipient { player: 7, team: 4 };
        let first = project(&world, &policy, header(recipient, 60, 4))
            .expect("projection should build");
        let second = project(&world, &policy, header(recipient, 60, 4))
            .expect("projection should rebuild identically");

        assert_eq!(first, second);
        assert_eq!(
            first.fields.keys().copied().collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
    }

    #[test]
    fn duplicate_field_ids_are_rejected_at_ingress() {
        assert_eq!(
            WorldState::new([
                (1, FieldValue::Integer(1)),
                (1, FieldValue::Integer(2)),
            ]),
            Err(DisclosureError::DuplicateWorldField(1))
        );

        assert_eq!(
            VisibilityPolicy::new(
                EPOCH,
                POLICY_DIGEST,
                [
                    (1, VisibilityRule::Public),
                    (1, VisibilityRule::Secret),
                ],
            ),
            Err(DisclosureError::DuplicatePolicyField(1))
        );
    }
}
