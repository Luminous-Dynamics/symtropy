// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Adapter between traversal policy and the existing Symtropy physics world.

use nalgebra::SVector;
use symtropy_math::Capsule;
use symtropy_physics::{BodyHandle, PhysicsWorld, RigidBody};

use crate::{TraversalCommand, TraversalObservation, TraversalProfile, TraversalProfileError};

/// Reads the current player state and the best contact support from a physics step.
///
/// Contact normals are re-oriented so that the returned support normal always
/// points from the supporting body toward the player. The other body's linear
/// velocity is retained so moving-platform momentum can be inherited.
pub fn observe_physics(
    world: &PhysicsWorld<3>,
    player: BodyHandle,
    profile: &TraversalProfile,
) -> Result<TraversalObservation, TraversalPhysicsError> {
    verify_world_and_player(world, player, profile)?;
    let player_body = find_body(world, player).ok_or(TraversalPhysicsError::MissingBody(player))?;

    let mut best: Option<(f64, [f64; 3], [f64; 3])> = None;
    for contact in &world.contacts {
        let (other_handle, mut support_normal) = if contact.body_a == player {
            (contact.body_b, -contact.normal)
        } else if contact.body_b == player {
            (contact.body_a, contact.normal)
        } else {
            continue;
        };

        if contact.points.is_empty() {
            continue;
        }
        if !support_normal.iter().all(|component| component.is_finite()) {
            return Err(TraversalPhysicsError::InvalidContactNormal);
        }
        let norm = support_normal.norm();
        if !norm.is_finite() || norm <= 1e-12 {
            return Err(TraversalPhysicsError::InvalidContactNormal);
        }
        support_normal /= norm;

        let support = find_body(world, other_handle)
            .ok_or(TraversalPhysicsError::MissingBody(other_handle))?;
        let normal = [support_normal[0], support_normal[1], support_normal[2]];
        let score = normal[1];
        if best
            .as_ref()
            .is_none_or(|(best_score, _, _)| score > *best_score)
        {
            if !support
                .linear_velocity
                .iter()
                .all(|component| component.is_finite())
            {
                return Err(TraversalPhysicsError::InvalidSupportVelocity);
            }
            let velocity = [
                support.linear_velocity[0],
                support.linear_velocity[1],
                support.linear_velocity[2],
            ];
            best = Some((score, normal, velocity));
        }
    }

    if !player_body
        .linear_velocity
        .iter()
        .all(|component| component.is_finite())
    {
        return Err(TraversalPhysicsError::InvalidPlayerVelocity);
    }

    Ok(TraversalObservation {
        linear_velocity_mps: [
            player_body.linear_velocity[0],
            player_body.linear_velocity[1],
            player_body.linear_velocity[2],
        ],
        support_normal: best.map(|(_, normal, _)| normal),
        support_velocity_mps: best.map_or([0.0; 3], |(_, _, velocity)| velocity),
    })
}

/// Applies a traversal command as force and (when requested) a centre-of-mass impulse.
///
/// The controller produces acceleration, not force, so this adapter multiplies
/// by the body's mass. A jump request is converted to the impulse required to
/// reach the requested vertical velocity before the next semi-implicit step.
pub fn apply_physics_command(
    world: &mut PhysicsWorld<3>,
    player: BodyHandle,
    profile: &TraversalProfile,
    command: TraversalCommand,
) -> Result<(), TraversalPhysicsError> {
    verify_world_and_player(world, player, profile)?;
    let expected_profile_digest = profile
        .digest()
        .map_err(TraversalPhysicsError::InvalidProfile)?;
    if command.profile_digest != expected_profile_digest {
        return Err(TraversalPhysicsError::ProfileDigestMismatch);
    }
    if !command
        .horizontal_acceleration_mps2
        .iter()
        .all(|component| component.is_finite())
        || command.horizontal_acceleration_mps2[1].abs() > 1e-12
        || command
            .jump_vertical_velocity_mps
            .is_some_and(|velocity| !velocity.is_finite())
    {
        return Err(TraversalPhysicsError::InvalidCommand);
    }

    let body = world
        .body_mut(player)
        .ok_or(TraversalPhysicsError::MissingBody(player))?;
    if !body.is_dynamic() {
        return Err(TraversalPhysicsError::NonDynamicPlayer);
    }
    if !body.mass.is_finite() || body.mass <= 0.0 {
        return Err(TraversalPhysicsError::InvalidPlayerMass);
    }

    if !body
        .linear_velocity
        .iter()
        .all(|component| component.is_finite())
    {
        return Err(TraversalPhysicsError::InvalidPlayerVelocity);
    }
    let acceleration = SVector::<f64, 3>::from(command.horizontal_acceleration_mps2);
    let force = acceleration * body.mass;
    if !force.iter().all(|component| component.is_finite()) {
        return Err(TraversalPhysicsError::InvalidCommand);
    }

    let jump_impulse = command.jump_vertical_velocity_mps.map(|target_velocity| {
        SVector::<f64, 3>::new(
            0.0,
            body.mass * (target_velocity - body.linear_velocity[1]),
            0.0,
        )
    });
    if jump_impulse
        .as_ref()
        .is_some_and(|impulse| !impulse.iter().all(|component| component.is_finite()))
    {
        return Err(TraversalPhysicsError::InvalidCommand);
    }

    body.apply_force(force);
    if let Some(impulse) = jump_impulse {
        body.wake();
        symtropy_physics::integrator::apply_impulse(body, &impulse);
    }
    Ok(())
}

/// Validates the profile/world binding and the actual player collider.
///
/// Version 1 deliberately accepts only a Y-aligned capsule whose dimensions
/// match the profile. This prevents a run from claiming one body envelope while
/// executing another.
fn verify_world_and_player(
    world: &PhysicsWorld<3>,
    player: BodyHandle,
    profile: &TraversalProfile,
) -> Result<(), TraversalPhysicsError> {
    profile
        .verify()
        .map_err(TraversalPhysicsError::InvalidProfile)?;
    let expected_gravity = SVector::<f64, 3>::from(profile.gravity_mps2);
    if world.gravity != expected_gravity {
        return Err(TraversalPhysicsError::GravityMismatch);
    }
    if profile.controller_id != "vector.acceleration-controller" || profile.controller_version != 1
    {
        return Err(TraversalPhysicsError::UnsupportedController);
    }
    if profile.collision_margin_m != 0.0 {
        return Err(TraversalPhysicsError::UnsupportedCollisionMargin);
    }

    let body = find_body(world, player).ok_or(TraversalPhysicsError::MissingBody(player))?;
    if !body.is_dynamic() {
        return Err(TraversalPhysicsError::NonDynamicPlayer);
    }
    if !body.mass.is_finite() || body.mass <= 0.0 {
        return Err(TraversalPhysicsError::InvalidPlayerMass);
    }
    if profile.collider_shape_id != "capsule.y_up" {
        return Err(TraversalPhysicsError::UnsupportedColliderShape);
    }
    let capsule = body
        .collider
        .as_any()
        .downcast_ref::<Capsule<3>>()
        .ok_or(TraversalPhysicsError::PlayerColliderMismatch)?;
    let expected_half_height = profile.body_half_height_m - profile.body_radius_m;
    if capsule.axis != 1
        || !near(capsule.radius, profile.body_radius_m)
        || !near(capsule.half_height, expected_half_height)
    {
        return Err(TraversalPhysicsError::PlayerColliderMismatch);
    }

    // The capsule's local Y axis must remain world-up for the v1 slope rule.
    let body_up = body
        .transform
        .rotation
        .rotate_vector(&SVector::<f64, 3>::new(0.0, 1.0, 0.0));
    if !body_up.iter().all(|component| component.is_finite())
        || body_up[0].abs() > 1e-8
        || (body_up[1] - 1.0).abs() > 1e-8
        || body_up[2].abs() > 1e-8
    {
        return Err(TraversalPhysicsError::PlayerColliderMismatch);
    }
    Ok(())
}

fn find_body(world: &PhysicsWorld<3>, handle: BodyHandle) -> Option<&RigidBody<3>> {
    world.bodies.iter().find(|body| body.handle == handle)
}

fn near(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-9 * left.abs().max(right.abs()).max(1.0)
}

/// Errors from binding a traversal command to the physics world.
#[derive(Debug)]
pub enum TraversalPhysicsError {
    InvalidProfile(TraversalProfileError),
    ProfileDigestMismatch,
    MissingBody(BodyHandle),
    GravityMismatch,
    UnsupportedController,
    UnsupportedCollisionMargin,
    NonDynamicPlayer,
    InvalidPlayerMass,
    UnsupportedColliderShape,
    PlayerColliderMismatch,
    InvalidContactNormal,
    InvalidPlayerVelocity,
    InvalidSupportVelocity,
    InvalidCommand,
}

impl std::fmt::Display for TraversalPhysicsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidProfile(error) => write!(formatter, "invalid traversal profile: {error}"),
            Self::ProfileDigestMismatch => {
                formatter.write_str("traversal command profile digest does not match physics profile")
            }
            Self::MissingBody(handle) => {
                write!(formatter, "physics body {:?} does not exist", handle)
            }
            Self::GravityMismatch => {
                formatter.write_str("physics world gravity does not match traversal profile")
            }
            Self::UnsupportedController => formatter
                .write_str("physics adapter v1 does not support this controller ID/version"),
            Self::UnsupportedCollisionMargin => {
                formatter.write_str("physics adapter v1 does not implement a collision margin")
            }
            Self::NonDynamicPlayer => formatter.write_str("traversal player body must be dynamic"),
            Self::InvalidPlayerMass => {
                formatter.write_str("traversal player mass must be finite and positive")
            }
            Self::UnsupportedColliderShape => {
                formatter.write_str("physics adapter v1 supports only capsule.y_up")
            }
            Self::PlayerColliderMismatch => formatter
                .write_str("player collider or orientation does not match traversal profile"),
            Self::InvalidContactNormal => {
                formatter.write_str("physics contact has an invalid support normal")
            }
            Self::InvalidPlayerVelocity => {
                formatter.write_str("physics player velocity must be finite")
            }
            Self::InvalidSupportVelocity => {
                formatter.write_str("physics support velocity must be finite")
            }
            Self::InvalidCommand => formatter
                .write_str("traversal command contains invalid acceleration or jump velocity"),
        }
    }
}

impl std::error::Error for TraversalPhysicsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidProfile(error) => Some(error),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        StepPolicy, SubtickInputPolicy, TRAVERSAL_PROFILE_SCHEMA_VERSION, TraversalCommand,
    };
    use nalgebra::SVector;
    use symtropy_game_state::input_timeline::RationalTickRate;
    use symtropy_math::{HalfSpace, Point, Sphere, Transform};
    use symtropy_physics::{BodyType, ContactManifold};

    fn profile() -> TraversalProfile {
        TraversalProfile {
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
        }
    }

    fn player_body() -> RigidBody<3> {
        RigidBody::new(
            BodyHandle(0),
            BodyType::Dynamic,
            Transform::from_translation(Point::new([0.0, 0.9, 0.0])),
            Box::new(Capsule::<3>::y_aligned(0.55, 0.35)),
            80.0,
            SVector::from_element(1.0),
        )
    }

    fn kinematic_support() -> RigidBody<3> {
        RigidBody::new(
            BodyHandle(0),
            BodyType::Kinematic,
            Transform::from_translation(Point::origin()),
            Box::new(Sphere::<3>::new(Point::origin(), 1.0)),
            0.0,
            SVector::zeros(),
        )
    }

    fn world() -> (PhysicsWorld<3>, BodyHandle, BodyHandle) {
        let mut world = PhysicsWorld::<3>::new(SVector::from([0.0, -9.81, 0.0]));
        let player = world.add_body(player_body());
        let support = world.add_body(kinematic_support());
        (world, player, support)
    }

    #[test]
    fn observation_orients_contact_normal_toward_player_and_inherits_support_velocity() {
        let (mut world, player, support) = world();
        world.body_mut(support).unwrap().linear_velocity = SVector::from([1.5, 0.5, -2.0]);
        world.contacts.push(ContactManifold::single(
            player,
            support,
            SVector::from([0.0, -1.0, 0.0]),
            SVector::zeros(),
            0.0,
        ));

        let observation = observe_physics(&world, player, &profile()).unwrap();
        assert_eq!(observation.support_normal, Some([0.0, 1.0, 0.0]));
        assert_eq!(observation.support_velocity_mps, [1.5, 0.5, -2.0]);
    }

    #[test]
    fn command_applies_mass_scaled_force_and_exact_jump_velocity() {
        let (mut world, player, _) = world();
        world.body_mut(player).unwrap().linear_velocity[1] = 2.0;
        let command = TraversalCommand {
            tick: 0,
            profile_digest: profile().digest().unwrap(),
            horizontal_acceleration_mps2: [3.0, 0.0, -4.0],
            jump_vertical_velocity_mps: Some(7.5),
            grounded: true,
        };

        apply_physics_command(&mut world, player, &profile(), command).unwrap();
        let body = world
            .bodies
            .iter()
            .find(|body| body.handle == player)
            .unwrap();

        assert_eq!(body.force_accumulator, SVector::from([240.0, 0.0, -320.0]));
        assert!((body.linear_velocity[1] - 7.5).abs() < 1e-12);
    }

    #[test]
    fn command_cannot_be_applied_under_a_different_profile() {
        let (mut world, player, _) = world();
        let source_profile = profile();
        let command = TraversalCommand {
            tick: 0,
            profile_digest: source_profile.digest().unwrap(),
            horizontal_acceleration_mps2: [3.0, 0.0, 0.0],
            jump_vertical_velocity_mps: None,
            grounded: true,
        };
        let mut mismatched_profile = source_profile;
        mismatched_profile.max_ground_speed_mps += 0.5;

        assert!(matches!(
            apply_physics_command(&mut world, player, &mismatched_profile, command),
            Err(TraversalPhysicsError::ProfileDigestMismatch)
        ));
        assert_eq!(
            world.body_mut(player).unwrap().force_accumulator,
            SVector::zeros()
        );
    }

    #[test]
    fn refuses_unknown_controller_and_unsupported_collision_margin() {
        let (world, player, _) = world();
        let mut unknown_controller = profile();
        unknown_controller.controller_id = "vector.future-controller".to_owned();
        assert!(matches!(
            observe_physics(&world, player, &unknown_controller),
            Err(TraversalPhysicsError::UnsupportedController)
        ));

        let mut margin_profile = profile();
        margin_profile.collision_margin_m = 0.01;
        assert!(matches!(
            observe_physics(&world, player, &margin_profile),
            Err(TraversalPhysicsError::UnsupportedCollisionMargin)
        ));
    }

    #[test]
    fn contact_normal_is_oriented_when_player_is_body_b() {
        let (mut world, player, support) = world();
        world.contacts.push(ContactManifold::single(
            support,
            player,
            SVector::from([0.0, 1.0, 0.0]),
            SVector::zeros(),
            0.0,
        ));

        let observation = observe_physics(&world, player, &profile()).unwrap();
        assert_eq!(observation.support_normal, Some([0.0, 1.0, 0.0]));
    }

    #[test]
    fn actual_physics_step_produces_a_ground_support_observation() {
        let mut world = PhysicsWorld::<3>::new(SVector::from([0.0, -9.81, 0.0]));
        world.add_body(RigidBody::static_body(
            BodyHandle(0),
            Point::origin(),
            Box::new(HalfSpace::<3>::ground(1, 0.0)),
        ));
        let player = world.add_body(player_body());

        for _ in 0..6 {
            world.step(1.0 / 120.0);
        }

        let observation = observe_physics(&world, player, &profile()).unwrap();
        let normal = observation
            .support_normal
            .expect("capsule resting on floor should have a support contact");
        assert!(normal[1] > 0.99, "support normal = {normal:?}");
    }

    #[test]
    fn refuses_wrong_gravity_and_collider_identity() {
        let (world, player, _) = world();
        let mut wrong_gravity = profile();
        wrong_gravity.gravity_mps2[1] = -10.0;
        assert!(matches!(
            observe_physics(&world, player, &wrong_gravity),
            Err(TraversalPhysicsError::GravityMismatch)
        ));

        let mut wrong_shape = profile();
        wrong_shape.collider_shape_id = "sphere".to_owned();
        assert!(matches!(
            observe_physics(&world, player, &wrong_shape),
            Err(TraversalPhysicsError::UnsupportedColliderShape)
        ));
    }

    #[test]
    fn refuses_capsule_dimensions_that_do_not_match_profile() {
        let mut world = PhysicsWorld::<3>::new(SVector::from([0.0, -9.81, 0.0]));
        let wrong = RigidBody::new(
            BodyHandle(0),
            BodyType::Dynamic,
            Transform::from_translation(Point::new([0.0, 0.9, 0.0])),
            Box::new(Capsule::<3>::y_aligned(0.6, 0.35)),
            80.0,
            SVector::from_element(1.0),
        );
        let player = world.add_body(wrong);
        assert!(matches!(
            observe_physics(&world, player, &profile()),
            Err(TraversalPhysicsError::PlayerColliderMismatch)
        ));
    }

    #[test]
    fn refuses_non_finite_contact_normals() {
        let (mut world, player, support) = world();
        world.contacts.push(ContactManifold::single(
            player,
            support,
            SVector::new(0.0, f64::NAN, 0.0),
            SVector::zeros(),
            0.0,
        ));
        assert!(matches!(
            observe_physics(&world, player, &profile()),
            Err(TraversalPhysicsError::InvalidContactNormal)
        ));
    }
}
