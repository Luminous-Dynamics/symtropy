// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Content-addressed run declarations for Project Vector.
//!
//! A manifest binds the declared inputs and checkpoints for a run. It is not a
//! signature, a trusted timestamp, proof of human authorship, or evidence that
//! a verifier actually reproduced the run.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::{error::Error, fmt};

use crate::TraversalProfile;
use symtropy_game_state::{StableId, input_timeline::InputTimeline};
use symtropy_physics::{BodyType, replay::WorldSnapshot};

/// Serialized run-manifest schema.
pub const RUN_MANIFEST_SCHEMA_VERSION: u32 = 1;

/// Canonical SHA-256 of an existing bitwise Symtropy WorldSnapshot.
///
/// The v1 wire form sorts bodies by handle and collision events by their full
/// bitwise key. It includes only state captured by WorldSnapshot; collider
/// geometry, world settings and external assets must be bound separately by
/// the course/profile/build digests.
pub fn world_snapshot_sha256(snapshot: &WorldSnapshot<3>) -> Result<String, RunManifestError> {
    let mut bodies = snapshot
        .bodies
        .iter()
        .map(|body| {
            Ok(BodySnapshotV1 {
                handle: u64::try_from(body.handle.0)
                    .map_err(|_| RunManifestError::SnapshotHandleOutOfRange)?,
                body_type: match body.body_type {
                    BodyType::Static => 0,
                    BodyType::Kinematic => 1,
                    BodyType::Dynamic => 2,
                },
                translation: body.translation,
                rotation: body.rotation,
                linear_velocity: body.linear_velocity,
                angular_velocity: body.angular_velocity,
                sleeping: body.sleeping,
                sleep_counter: body.sleep_counter,
            })
        })
        .collect::<Result<Vec<_>, RunManifestError>>()?;
    bodies.sort_by_key(|body| body.handle);
    for pair in bodies.windows(2) {
        if pair[0].handle == pair[1].handle {
            return Err(RunManifestError::DuplicateSnapshotBody(pair[0].handle));
        }
    }

    let mut collision_events = snapshot
        .collision_events
        .iter()
        .map(|event| {
            Ok(CollisionEventSnapshotV1 {
                body_a: u64::try_from(event.body_a.0)
                    .map_err(|_| RunManifestError::SnapshotHandleOutOfRange)?,
                body_b: u64::try_from(event.body_b.0)
                    .map_err(|_| RunManifestError::SnapshotHandleOutOfRange)?,
                impulse: event.impulse,
                normal: event.normal,
                depth: event.depth,
            })
        })
        .collect::<Result<Vec<_>, RunManifestError>>()?;
    collision_events.sort_by_key(|event| {
        (
            event.body_a,
            event.body_b,
            event.impulse,
            event.depth,
            event.normal,
        )
    });

    let wire = WorldSnapshotV1 {
        domain: "symtropy.world-snapshot.v1",
        bodies,
        collision_events,
    };
    let bytes = serde_json::to_vec(&wire).map_err(RunManifestError::Serialization)?;
    let digest = Sha256::digest(bytes);
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[derive(Serialize)]
struct WorldSnapshotV1 {
    domain: &'static str,
    bodies: Vec<BodySnapshotV1>,
    collision_events: Vec<CollisionEventSnapshotV1>,
}

#[derive(Serialize)]
struct BodySnapshotV1 {
    handle: u64,
    body_type: u8,
    translation: [u64; 3],
    rotation: [[u64; 3]; 3],
    linear_velocity: [u64; 3],
    angular_velocity: [[u64; 3]; 3],
    sleeping: bool,
    sleep_counter: u32,
}

#[derive(Serialize)]
struct CollisionEventSnapshotV1 {
    body_a: u64,
    body_b: u64,
    impulse: u64,
    normal: [u64; 3],
    depth: u64,
}

/// Competitive/practice category. Categories must never be silently merged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunCategory {
    StandardHuman,
    ToolAssisted,
    Practice,
    Unrestricted,
}

/// Declared lifecycle state of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    InProgress,
    Finished,
    Abandoned,
    Invalidated,
}

/// Identity for the exact application build claimed to have executed the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildIdentity {
    pub build_id: String,
    /// Source-control revision: 40-character or 64-character lowercase hex.
    pub source_revision: String,
    /// SHA-256 digest of the executable build artifact.
    pub binary_sha256: String,
}

/// Identity for the verifier declared by the manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifierIdentity {
    pub verifier_id: String,
    pub verifier_version: u32,
    /// SHA-256 digest of the verifier executable.
    pub binary_sha256: String,
}

/// Ordered checkpoint receipt carrying the physics snapshot digest at a tick.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointReceipt {
    pub checkpoint_id: String,
    /// Zero-based order in which this run crossed its recorded checkpoints.
    pub ordinal: u32,
    pub tick: u64,
    /// SHA-256 of the canonical bitwise WorldSnapshot for this checkpoint.
    pub world_snapshot_sha256: String,
}

/// Content-addressed declaration of one Vector run.
///
/// This record links existing inputs and snapshots; it does not introduce a
/// second replay tape or claim that replay reproduction has been performed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunManifest {
    pub schema_version: u32,
    pub run_id: String,
    pub build: BuildIdentity,
    pub course_id: String,
    pub course_epoch: u64,
    pub course_sha256: String,
    pub ruleset_id: String,
    pub ruleset_sha256: String,
    /// Must match the TraversalProfile digest used by the controller.
    pub traversal_profile_sha256: String,
    /// SHA-256 of the canonical initial WorldSnapshot.
    pub initial_world_snapshot_sha256: String,
    /// Must match the verified InputTimeline digest.
    pub input_timeline_sha256: String,
    pub checkpoints: Vec<CheckpointReceipt>,
    pub status: RunStatus,
    pub finish_tick: Option<u64>,
    pub category: RunCategory,
    pub verifier: VerifierIdentity,
}

impl RunManifest {
    /// Validates all identities, digest encodings, checkpoint order and status.
    pub fn verify(&self) -> Result<(), RunManifestError> {
        if self.schema_version != RUN_MANIFEST_SCHEMA_VERSION {
            return Err(RunManifestError::UnsupportedSchema(self.schema_version));
        }

        verify_id("run_id", &self.run_id)?;
        verify_id("build_id", &self.build.build_id)?;
        verify_revision(&self.build.source_revision)?;
        verify_digest("build.binary_sha256", &self.build.binary_sha256)?;
        verify_id("course_id", &self.course_id)?;
        verify_digest("course_sha256", &self.course_sha256)?;
        verify_id("ruleset_id", &self.ruleset_id)?;
        verify_digest("ruleset_sha256", &self.ruleset_sha256)?;
        verify_digest("traversal_profile_sha256", &self.traversal_profile_sha256)?;
        verify_digest(
            "initial_world_snapshot_sha256",
            &self.initial_world_snapshot_sha256,
        )?;
        verify_digest("input_timeline_sha256", &self.input_timeline_sha256)?;
        verify_id("verifier_id", &self.verifier.verifier_id)?;
        if self.verifier.verifier_version == 0 {
            return Err(RunManifestError::InvalidVerifierVersion);
        }
        verify_digest("verifier.binary_sha256", &self.verifier.binary_sha256)?;

        let mut checkpoint_ids = BTreeSet::new();
        let mut previous_tick = None;
        for (index, checkpoint) in self.checkpoints.iter().enumerate() {
            verify_id("checkpoint_id", &checkpoint.checkpoint_id)?;
            verify_digest(
                "checkpoint.world_snapshot_sha256",
                &checkpoint.world_snapshot_sha256,
            )?;
            if !checkpoint_ids.insert(checkpoint.checkpoint_id.as_str()) {
                return Err(RunManifestError::DuplicateCheckpoint(
                    checkpoint.checkpoint_id.clone(),
                ));
            }

            let expected_ordinal =
                u32::try_from(index).map_err(|_| RunManifestError::TooManyCheckpoints)?;
            if checkpoint.ordinal != expected_ordinal {
                return Err(RunManifestError::InvalidCheckpointOrdinal {
                    expected: expected_ordinal,
                    actual: checkpoint.ordinal,
                });
            }
            if let Some(previous) = previous_tick {
                if checkpoint.tick < previous {
                    return Err(RunManifestError::NonMonotonicCheckpointTick {
                        previous,
                        actual: checkpoint.tick,
                    });
                }
            }
            previous_tick = Some(checkpoint.tick);
        }

        if self.status == RunStatus::Finished && self.finish_tick.is_none() {
            return Err(RunManifestError::FinishedWithoutTick);
        }
        if self.status != RunStatus::Finished && self.finish_tick.is_some() {
            return Err(RunManifestError::UnexpectedFinishTick);
        }
        if let (Some(finish_tick), Some(checkpoint_tick)) = (self.finish_tick, previous_tick) {
            if checkpoint_tick > finish_tick {
                return Err(RunManifestError::CheckpointAfterFinish {
                    checkpoint_tick,
                    finish_tick,
                });
            }
        }

        Ok(())
    }

    /// Verifies that the declared profile, input timeline and initial snapshot
    /// hashes match the exact source objects supplied by the caller.
    pub fn verify_input_bindings(
        &self,
        profile: &TraversalProfile,
        timeline: &InputTimeline,
        initial_snapshot: &WorldSnapshot<3>,
    ) -> Result<(), RunManifestError> {
        self.verify()?;

        let profile_digest =
            profile
                .digest()
                .map_err(|error| RunManifestError::BindingSourceInvalid {
                    field: "traversal_profile",
                    reason: error.to_string(),
                })?;
        if profile_digest != self.traversal_profile_sha256 {
            return Err(RunManifestError::BindingDigestMismatch(
                "traversal_profile_sha256",
            ));
        }

        let timeline_digest =
            timeline
                .digest()
                .map_err(|error| RunManifestError::BindingSourceInvalid {
                    field: "input_timeline",
                    reason: error.to_string(),
                })?;
        if timeline_digest != self.input_timeline_sha256 {
            return Err(RunManifestError::BindingDigestMismatch(
                "input_timeline_sha256",
            ));
        }

        let snapshot_digest = world_snapshot_sha256(initial_snapshot)?;
        if snapshot_digest != self.initial_world_snapshot_sha256 {
            return Err(RunManifestError::BindingDigestMismatch(
                "initial_world_snapshot_sha256",
            ));
        }

        Ok(())
    }

    /// Verifies every checkpoint receipt against its corresponding captured
    /// physics snapshot. The supplied ID set must match the manifest exactly.
    pub fn verify_checkpoint_snapshots(
        &self,
        snapshots: &[(&str, &WorldSnapshot<3>)],
    ) -> Result<(), RunManifestError> {
        self.verify()?;
        if snapshots.len() != self.checkpoints.len() {
            return Err(RunManifestError::CheckpointSnapshotCountMismatch);
        }

        let mut by_id = std::collections::BTreeMap::new();
        for (checkpoint_id, snapshot) in snapshots {
            if by_id.insert(*checkpoint_id, *snapshot).is_some() {
                return Err(RunManifestError::DuplicateCheckpointSnapshot(
                    (*checkpoint_id).to_owned(),
                ));
            }
        }

        for checkpoint in &self.checkpoints {
            let snapshot = by_id
                .get(checkpoint.checkpoint_id.as_str())
                .copied()
                .ok_or_else(|| {
                    RunManifestError::MissingCheckpointSnapshot(checkpoint.checkpoint_id.clone())
                })?;
            let digest = world_snapshot_sha256(snapshot)?;
            if digest != checkpoint.world_snapshot_sha256 {
                return Err(RunManifestError::CheckpointSnapshotDigestMismatch(
                    checkpoint.checkpoint_id.clone(),
                ));
            }
        }

        Ok(())
    }

    /// SHA-256 digest of the validated canonical serde representation.
    ///
    /// Changing field semantics or serialization requires a schema-version bump.
    pub fn digest(&self) -> Result<String, RunManifestError> {
        self.verify()?;
        let bytes = serde_json::to_vec(self).map_err(RunManifestError::Serialization)?;
        let digest = Sha256::digest(bytes);
        Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
    }
}

fn verify_id(field: &'static str, value: &str) -> Result<(), RunManifestError> {
    StableId::parse(value.to_owned())
        .map(|_| ())
        .map_err(|_| RunManifestError::InvalidIdentity(field))
}

fn verify_digest(field: &'static str, value: &str) -> Result<(), RunManifestError> {
    if value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        Ok(())
    } else {
        Err(RunManifestError::InvalidDigest(field))
    }
}

fn verify_revision(value: &str) -> Result<(), RunManifestError> {
    let valid_length = value.len() == 40 || value.len() == 64;
    let valid_hex = value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if valid_length && valid_hex {
        Ok(())
    } else {
        Err(RunManifestError::InvalidSourceRevision)
    }
}

/// Fail-closed errors for run declarations.
#[derive(Debug)]
pub enum RunManifestError {
    UnsupportedSchema(u32),
    InvalidIdentity(&'static str),
    InvalidDigest(&'static str),
    InvalidSourceRevision,
    InvalidVerifierVersion,
    DuplicateCheckpoint(String),
    TooManyCheckpoints,
    SnapshotHandleOutOfRange,
    DuplicateSnapshotBody(u64),
    BindingSourceInvalid {
        field: &'static str,
        reason: String,
    },
    BindingDigestMismatch(&'static str),
    CheckpointSnapshotCountMismatch,
    DuplicateCheckpointSnapshot(String),
    MissingCheckpointSnapshot(String),
    CheckpointSnapshotDigestMismatch(String),
    InvalidCheckpointOrdinal {
        expected: u32,
        actual: u32,
    },
    NonMonotonicCheckpointTick {
        previous: u64,
        actual: u64,
    },
    FinishedWithoutTick,
    UnexpectedFinishTick,
    CheckpointAfterFinish {
        checkpoint_tick: u64,
        finish_tick: u64,
    },
    Serialization(serde_json::Error),
}

impl fmt::Display for RunManifestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchema(version) => {
                write!(formatter, "unsupported run manifest schema {version}")
            }
            Self::InvalidIdentity(field) => write!(formatter, "invalid run identity field {field}"),
            Self::InvalidDigest(field) => write!(formatter, "invalid SHA-256 field {field}"),
            Self::InvalidSourceRevision => {
                formatter.write_str("source revision must be 40 or 64 lowercase hex characters")
            }
            Self::InvalidVerifierVersion => {
                formatter.write_str("verifier version must be positive")
            }
            Self::DuplicateCheckpoint(id) => {
                write!(formatter, "duplicate checkpoint ID {id}")
            }
            Self::TooManyCheckpoints => formatter.write_str("too many checkpoint receipts"),
            Self::SnapshotHandleOutOfRange => {
                formatter.write_str("physics body handle cannot be represented as u64")
            }
            Self::DuplicateSnapshotBody(handle) => {
                write!(
                    formatter,
                    "duplicate physics body handle {handle} in snapshot"
                )
            }
            Self::BindingSourceInvalid { field, reason } => {
                write!(formatter, "invalid {field} binding source: {reason}")
            }
            Self::BindingDigestMismatch(field) => {
                write!(formatter, "run manifest {field} does not match its source")
            }
            Self::CheckpointSnapshotCountMismatch => {
                formatter.write_str("checkpoint snapshot count does not match run manifest")
            }
            Self::DuplicateCheckpointSnapshot(id) => {
                write!(formatter, "duplicate supplied checkpoint snapshot {id}")
            }
            Self::MissingCheckpointSnapshot(id) => {
                write!(formatter, "missing supplied checkpoint snapshot {id}")
            }
            Self::CheckpointSnapshotDigestMismatch(id) => {
                write!(
                    formatter,
                    "checkpoint snapshot {id} does not match its receipt"
                )
            }
            Self::InvalidCheckpointOrdinal { expected, actual } => write!(
                formatter,
                "checkpoint ordinal {actual} does not match expected ordinal {expected}"
            ),
            Self::NonMonotonicCheckpointTick { previous, actual } => write!(
                formatter,
                "checkpoint tick {actual} precedes prior checkpoint tick {previous}"
            ),
            Self::FinishedWithoutTick => {
                formatter.write_str("finished run must include a finish tick")
            }
            Self::UnexpectedFinishTick => {
                formatter.write_str("non-finished run cannot include a finish tick")
            }
            Self::CheckpointAfterFinish {
                checkpoint_tick,
                finish_tick,
            } => write!(
                formatter,
                "checkpoint at tick {checkpoint_tick} occurs after finish tick {finish_tick}"
            ),
            Self::Serialization(error) => {
                write!(formatter, "could not serialize run manifest: {error}")
            }
        }
    }
}

impl Error for RunManifestError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Serialization(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        StepPolicy, SubtickInputPolicy, TRAVERSAL_PROFILE_SCHEMA_VERSION, TraversalProfile,
    };
    use symtropy_game_state::input_timeline::{InitialInputState, InputChange, RationalTickRate};
    use symtropy_physics::{
        BodyHandle,
        replay::{BodySnapshot, CollisionEventSnapshot, WorldSnapshot},
    };

    fn digest(byte: char) -> String {
        std::iter::repeat_n(byte, 64).collect()
    }

    fn sample_snapshot() -> WorldSnapshot<3> {
        let first = BodySnapshot {
            handle: BodyHandle(1),
            body_type: BodyType::Static,
            translation: [0, 0, 0],
            rotation: [[0; 3]; 3],
            linear_velocity: [0; 3],
            angular_velocity: [[0; 3]; 3],
            sleeping: true,
            sleep_counter: 4,
        };
        let second = BodySnapshot {
            handle: BodyHandle(2),
            body_type: BodyType::Dynamic,
            translation: [1, 2, 3],
            rotation: [[4; 3]; 3],
            linear_velocity: [5, 6, 7],
            angular_velocity: [[8; 3]; 3],
            sleeping: false,
            sleep_counter: 0,
        };
        let first_event = CollisionEventSnapshot {
            body_a: BodyHandle(1),
            body_b: BodyHandle(2),
            impulse: 11,
            normal: [12, 13, 14],
            depth: 15,
        };
        let second_event = CollisionEventSnapshot {
            body_a: BodyHandle(2),
            body_b: BodyHandle(3),
            impulse: 21,
            normal: [22, 23, 24],
            depth: 25,
        };
        WorldSnapshot {
            bodies: vec![second, first],
            collision_events: vec![second_event, first_event],
        }
    }

    struct BindingFixture {
        manifest: RunManifest,
        profile: TraversalProfile,
        timeline: InputTimeline,
        initial_snapshot: WorldSnapshot<3>,
        checkpoint_start: WorldSnapshot<3>,
        checkpoint_mid: WorldSnapshot<3>,
    }

    fn binding_fixture() -> BindingFixture {
        let profile = TraversalProfile {
            schema_version: TRAVERSAL_PROFILE_SCHEMA_VERSION,
            profile_id: "vector.humanoid.standard.v1".to_owned(),
            controller_id: "vector.acceleration-controller".to_owned(),
            controller_version: 1,
            collider_shape_id: "capsule.y_up".to_owned(),
            tick_rate: RationalTickRate::new(120, 1).unwrap(),
            gravity_mps2: [0.0, -9.81, 0.0],
            subtick_input_policy: SubtickInputPolicy::ApplyAllEventsAtTickBoundary,
            forward_axis_code: 1,
            strafe_axis_code: 2,
            jump_button_code: 3,
            max_ground_speed_mps: 8.0,
            ground_acceleration_mps2: 28.0,
            ground_braking_mps2: 36.0,
            air_acceleration_mps2: 8.0,
            jump_takeoff_speed_mps: 6.5,
            body_radius_m: 0.35,
            body_half_height_m: 0.9,
            collision_margin_m: 0.0,
            max_slope_cosine: std::f64::consts::FRAC_1_SQRT_2,
            step_policy: StepPolicy::Disabled,
            max_step_height_m: 0.0,
            max_step_width_m: 0.0,
            coyote_time_ticks: 6,
            jump_buffer_ticks: 8,
        };
        let mut timeline = InputTimeline::new(
            RationalTickRate::new(120, 1).unwrap(),
            InitialInputState::default(),
        );
        timeline.canonicalize().unwrap();

        let initial_snapshot = sample_snapshot();
        let checkpoint_start = initial_snapshot.clone();
        let mut checkpoint_mid = initial_snapshot.clone();
        checkpoint_mid.bodies[0].translation[0] ^= 1;

        let mut value = manifest();
        value.traversal_profile_sha256 = profile.digest().unwrap();
        value.input_timeline_sha256 = timeline.digest().unwrap();
        value.initial_world_snapshot_sha256 = world_snapshot_sha256(&initial_snapshot).unwrap();
        value.checkpoints[0].world_snapshot_sha256 =
            world_snapshot_sha256(&checkpoint_start).unwrap();
        value.checkpoints[1].world_snapshot_sha256 =
            world_snapshot_sha256(&checkpoint_mid).unwrap();

        BindingFixture {
            manifest: value,
            profile,
            timeline,
            initial_snapshot,
            checkpoint_start,
            checkpoint_mid,
        }
    }

    fn manifest() -> RunManifest {
        RunManifest {
            schema_version: RUN_MANIFEST_SCHEMA_VERSION,
            run_id: "vector.run.0001".to_owned(),
            build: BuildIdentity {
                build_id: "symtropy.release.2026.12.16".to_owned(),
                source_revision: "0123456789abcdef0123456789abcdef01234567".to_owned(),
                binary_sha256: digest('a'),
            },
            course_id: "vector.test-course".to_owned(),
            course_epoch: 1,
            course_sha256: digest('b'),
            ruleset_id: "vector.standard.v1".to_owned(),
            ruleset_sha256: digest('c'),
            traversal_profile_sha256: digest('d'),
            initial_world_snapshot_sha256: digest('e'),
            input_timeline_sha256: digest('f'),
            checkpoints: vec![
                CheckpointReceipt {
                    checkpoint_id: "vector.checkpoint.start".to_owned(),
                    ordinal: 0,
                    tick: 0,
                    world_snapshot_sha256: digest('1'),
                },
                CheckpointReceipt {
                    checkpoint_id: "vector.checkpoint.mid".to_owned(),
                    ordinal: 1,
                    tick: 120,
                    world_snapshot_sha256: digest('2'),
                },
            ],
            status: RunStatus::Finished,
            finish_tick: Some(240),
            category: RunCategory::StandardHuman,
            verifier: VerifierIdentity {
                verifier_id: "vector.verifier.physics-replay".to_owned(),
                verifier_version: 1,
                binary_sha256: digest('3'),
            },
        }
    }

    #[test]
    fn world_snapshot_digest_is_order_independent_and_state_sensitive() {
        let original = sample_snapshot();
        let original_digest = world_snapshot_sha256(&original).unwrap();

        let mut reordered = original.clone();
        reordered.bodies.reverse();
        reordered.collision_events.reverse();
        assert_eq!(original_digest, world_snapshot_sha256(&reordered).unwrap());

        let mut changed = original;
        changed.bodies[0].linear_velocity[0] ^= 1;
        assert_ne!(original_digest, world_snapshot_sha256(&changed).unwrap());
    }

    #[test]
    fn snapshot_hash_rejects_duplicate_body_handles() {
        let mut snapshot = sample_snapshot();
        let duplicate_handle = snapshot.bodies[0].handle;
        snapshot.bodies[1].handle = duplicate_handle;
        assert!(matches!(
            world_snapshot_sha256(&snapshot),
            Err(RunManifestError::DuplicateSnapshotBody(2))
        ));
    }

    #[test]
    fn manifest_verifies_exact_profile_timeline_and_initial_snapshot_bindings() {
        let fixture = binding_fixture();
        assert!(
            fixture
                .manifest
                .verify_input_bindings(
                    &fixture.profile,
                    &fixture.timeline,
                    &fixture.initial_snapshot,
                )
                .is_ok()
        );
    }

    #[test]
    fn manifest_rejects_profile_timeline_and_initial_snapshot_mismatches() {
        let fixture = binding_fixture();

        let mut changed_profile = fixture.profile.clone();
        changed_profile.max_ground_speed_mps += 0.5;
        assert!(matches!(
            fixture.manifest.verify_input_bindings(
                &changed_profile,
                &fixture.timeline,
                &fixture.initial_snapshot,
            ),
            Err(RunManifestError::BindingDigestMismatch(
                "traversal_profile_sha256"
            ))
        ));

        let mut changed_timeline = fixture.timeline.clone();
        changed_timeline
            .record_elapsed_ns(
                1,
                1,
                InputChange::Button {
                    code: 3,
                    down: true,
                },
            )
            .unwrap();
        changed_timeline.canonicalize().unwrap();
        assert!(matches!(
            fixture.manifest.verify_input_bindings(
                &fixture.profile,
                &changed_timeline,
                &fixture.initial_snapshot,
            ),
            Err(RunManifestError::BindingDigestMismatch(
                "input_timeline_sha256"
            ))
        ));

        let mut changed_snapshot = fixture.initial_snapshot.clone();
        changed_snapshot.bodies[0].linear_velocity[0] ^= 1;
        assert!(matches!(
            fixture.manifest.verify_input_bindings(
                &fixture.profile,
                &fixture.timeline,
                &changed_snapshot,
            ),
            Err(RunManifestError::BindingDigestMismatch(
                "initial_world_snapshot_sha256"
            ))
        ));
    }

    #[test]
    fn manifest_verifies_exact_checkpoint_snapshot_set() {
        let fixture = binding_fixture();
        assert!(
            fixture
                .manifest
                .verify_checkpoint_snapshots(&[
                    ("vector.checkpoint.start", &fixture.checkpoint_start,),
                    ("vector.checkpoint.mid", &fixture.checkpoint_mid),
                ])
                .is_ok()
        );
    }

    #[test]
    fn manifest_rejects_checkpoint_snapshot_mismatch_and_duplicate_ids() {
        let fixture = binding_fixture();
        let mut wrong_snapshot = fixture.checkpoint_mid.clone();
        wrong_snapshot.bodies[0].translation[0] ^= 1;
        assert!(matches!(
            fixture.manifest.verify_checkpoint_snapshots(&[
                (
                    "vector.checkpoint.start",
                    &fixture.checkpoint_start,
                ),
                ("vector.checkpoint.mid", &wrong_snapshot),
            ]),
            Err(RunManifestError::CheckpointSnapshotDigestMismatch(id))
                if id == "vector.checkpoint.mid"
        ));

        assert!(matches!(
            fixture.manifest.verify_checkpoint_snapshots(&[
                (
                    "vector.checkpoint.start",
                    &fixture.checkpoint_start,
                ),
                (
                    "vector.checkpoint.start",
                    &fixture.checkpoint_mid,
                ),
            ]),
            Err(RunManifestError::DuplicateCheckpointSnapshot(id))
                if id == "vector.checkpoint.start"
        ));
    }

    #[test]
    fn valid_manifest_has_a_stable_digest() {
        let value = manifest();
        assert!(value.verify().is_ok());
        assert_eq!(value.digest().unwrap(), value.digest().unwrap());
        assert_eq!(value.digest().unwrap().len(), 64);
    }

    #[test]
    fn manifest_round_trip_preserves_digest() {
        let original = manifest();
        let encoded = serde_json::to_vec(&original).unwrap();
        let decoded: RunManifest = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(original.digest().unwrap(), decoded.digest().unwrap());
    }

    #[test]
    fn category_and_checkpoint_state_are_bound_by_digest() {
        let original = manifest();
        let original_digest = original.digest().unwrap();

        let mut category_changed = original.clone();
        category_changed.category = RunCategory::ToolAssisted;
        assert_ne!(original_digest, category_changed.digest().unwrap());

        let mut checkpoint_changed = original;
        checkpoint_changed.checkpoints[1].world_snapshot_sha256 = digest('4');
        assert_ne!(original_digest, checkpoint_changed.digest().unwrap());
    }

    #[test]
    fn rejects_invalid_digest_and_source_revision() {
        let mut invalid = manifest();
        invalid.input_timeline_sha256 = "not-a-digest".to_owned();
        assert!(matches!(
            invalid.verify(),
            Err(RunManifestError::InvalidDigest("input_timeline_sha256"))
        ));

        let mut invalid = manifest();
        invalid.build.source_revision = "xyz".to_owned();
        assert!(matches!(
            invalid.verify(),
            Err(RunManifestError::InvalidSourceRevision)
        ));
    }

    #[test]
    fn rejects_duplicate_or_out_of_order_checkpoints() {
        let mut duplicate = manifest();
        duplicate.checkpoints[1].checkpoint_id = duplicate.checkpoints[0].checkpoint_id.clone();
        assert!(matches!(
            duplicate.verify(),
            Err(RunManifestError::DuplicateCheckpoint(_))
        ));

        let mut out_of_order = manifest();
        out_of_order.checkpoints[1].ordinal = 2;
        assert!(matches!(
            out_of_order.verify(),
            Err(RunManifestError::InvalidCheckpointOrdinal {
                expected: 1,
                actual: 2
            })
        ));

        let mut time_reversed = manifest();
        time_reversed.checkpoints[0].tick = 120;
        time_reversed.checkpoints[1].tick = 119;
        assert!(matches!(
            time_reversed.verify(),
            Err(RunManifestError::NonMonotonicCheckpointTick {
                previous: 120,
                actual: 119
            })
        ));
    }

    #[test]
    fn finished_state_requires_finish_tick_and_checkpoint_precedes_finish() {
        let mut no_finish = manifest();
        no_finish.finish_tick = None;
        assert!(matches!(
            no_finish.verify(),
            Err(RunManifestError::FinishedWithoutTick)
        ));

        let mut early_finish = manifest();
        early_finish.finish_tick = Some(100);
        assert!(matches!(
            early_finish.verify(),
            Err(RunManifestError::CheckpointAfterFinish {
                checkpoint_tick: 120,
                finish_tick: 100
            })
        ));

        let mut unfinished = manifest();
        unfinished.status = RunStatus::InProgress;
        assert!(matches!(
            unfinished.verify(),
            Err(RunManifestError::UnexpectedFinishTick)
        ));
    }

    #[test]
    fn verifier_identity_is_mandatory() {
        let mut invalid = manifest();
        invalid.verifier.verifier_version = 0;
        assert!(matches!(
            invalid.verify(),
            Err(RunManifestError::InvalidVerifierVersion)
        ));
    }
}
