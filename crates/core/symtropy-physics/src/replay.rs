// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT
// Commercial licensing: see COMMERCIAL_LICENSE.md at repository root
//! Determinism helpers: record/replay command streams and bitwise snapshots.
//!
//! This module is intentionally minimal: it provides
//! - a small `WorldCommand` vocabulary for driving a `PhysicsWorld`
//! - a `ReplayTape` of per-tick frames (dt + commands)
//! - `WorldSnapshot`/`BodySnapshot` that capture a selected state projection as raw
//!   `f64` bits for per-tick comparison.
//!
//! These snapshots are replay-comparison projections, not complete serialized
//! world checkpoints. They include selected body parameters and selected world
//! configuration, but omit collider geometry, constraints, contact manifolds,
//! warm-start caches, broad-phase structures, allocator/ID-pool state, and
//! callback/plugin-owned state. Equal snapshots therefore do not prove that two
//! worlds are fully equivalent or that a captured world can be restored and
//! continued bitwise.

use nalgebra::SVector;
use symtropy_math::Bivector;

use crate::body::{BodyHandle, BodyType, RigidBody};
use crate::integrator;
use crate::world::PhysicsWorld;

/// Commands that mutate a physics world at a tick boundary.
#[derive(Clone, Debug)]
pub enum WorldCommand<const D: usize> {
    ApplyForce {
        body: BodyHandle,
        force: Box<SVector<f64, D>>,
    },
    ApplyImpulse {
        body: BodyHandle,
        impulse: Box<SVector<f64, D>>,
    },
    SetLinearVelocity {
        body: BodyHandle,
        velocity: Box<SVector<f64, D>>,
    },
    SetAngularVelocity {
        body: BodyHandle,
        velocity: Box<Bivector<D>>,
    },
    Wake {
        body: BodyHandle,
    },
}

/// A single replay frame: `dt` + ordered list of commands to apply before stepping.
#[derive(Clone, Debug)]
pub struct ReplayFrame<const D: usize> {
    pub dt: f64,
    pub commands: Vec<WorldCommand<D>>,
}

/// A full replay tape: ordered frames.
#[derive(Clone, Debug, Default)]
pub struct ReplayTape<const D: usize> {
    pub frames: Vec<ReplayFrame<D>>,
}

impl<const D: usize> ReplayTape<D> {
    pub fn push_frame(&mut self, dt: f64, commands: Vec<WorldCommand<D>>) {
        self.frames.push(ReplayFrame { dt, commands });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyCommandError {
    MissingBody(BodyHandle),
}

/// Apply a list of commands to a world.
pub fn apply_commands<const D: usize>(
    world: &mut PhysicsWorld<D>,
    commands: &[WorldCommand<D>],
) -> Result<(), ApplyCommandError> {
    for cmd in commands {
        match cmd {
            WorldCommand::ApplyForce { body, force } => {
                let Some(b) = world.body_mut(*body) else {
                    return Err(ApplyCommandError::MissingBody(*body));
                };
                b.apply_force(**force);
            }
            WorldCommand::ApplyImpulse { body, impulse } => {
                let Some(b) = world.body_mut(*body) else {
                    return Err(ApplyCommandError::MissingBody(*body));
                };
                integrator::apply_impulse(b, &**impulse);
            }
            WorldCommand::SetLinearVelocity { body, velocity } => {
                let Some(b) = world.body_mut(*body) else {
                    return Err(ApplyCommandError::MissingBody(*body));
                };
                b.linear_velocity = **velocity;
            }
            WorldCommand::SetAngularVelocity { body, velocity } => {
                let Some(b) = world.body_mut(*body) else {
                    return Err(ApplyCommandError::MissingBody(*body));
                };
                b.angular_velocity = **velocity;
            }
            WorldCommand::Wake { body } => {
                let Some(b) = world.body_mut(*body) else {
                    return Err(ApplyCommandError::MissingBody(*body));
                };
                b.wake();
            }
        }
    }
    Ok(())
}

/// Bitwise projection of selected rigid-body state for replay comparison.
///
/// This remains a body-state projection, not a complete body checkpoint:
/// collider geometry, shape-specific parameters, and external plugin state
/// are not represented.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BodySnapshot<const D: usize> {
    pub handle: BodyHandle,
    pub net_id: Option<u64>,
    pub body_type: BodyType,
    pub translation: [u64; D],
    pub rotation: [[u64; D]; D],
    pub linear_velocity: [u64; D],
    pub angular_velocity: [[u64; D]; D],
    pub mass_bits: u64,
    pub inv_mass_bits: u64,
    pub inertia_bits: [u64; D],
    pub inv_inertia_bits: [u64; D],
    pub friction_bits: u64,
    pub restitution_bits: u64,
    pub linear_damping_bits: u64,
    pub angular_damping_bits: u64,
    pub force_accumulator: [u64; D],
    pub torque_accumulator: [[u64; D]; D],
    pub sleeping: bool,
    pub sleep_timer_bits: u32,
    pub sleep_counter: u32,
    pub is_sensor: bool,
    pub collision_group: u32,
    pub collision_mask: u32,
}

impl<const D: usize> BodySnapshot<D> {
    pub fn from_body(body: &RigidBody<D>) -> Self {
        let translation = std::array::from_fn(|i| body.transform.translation.0[i].to_bits());

        let rot = body.transform.rotation.to_matrix();
        let rotation = std::array::from_fn(|r| std::array::from_fn(|c| rot[(r, c)].to_bits()));

        let linear_velocity = std::array::from_fn(|i| body.linear_velocity[i].to_bits());

        let ang = body.angular_velocity.to_matrix();
        let angular_velocity =
            std::array::from_fn(|r| std::array::from_fn(|c| ang[(r, c)].to_bits()));
        let force_accumulator = std::array::from_fn(|i| body.force_accumulator[i].to_bits());
        let torque_matrix = body.torque_accumulator.to_matrix();
        let torque_accumulator =
            std::array::from_fn(|r| std::array::from_fn(|c| torque_matrix[(r, c)].to_bits()));

        Self {
            handle: body.handle,
            net_id: body.net_id.map(|id| id.0),
            body_type: body.body_type,
            translation,
            rotation,
            linear_velocity,
            angular_velocity,
            mass_bits: body.mass.to_bits(),
            inv_mass_bits: body.inv_mass.to_bits(),
            inertia_bits: std::array::from_fn(|i| body.inertia[i].to_bits()),
            inv_inertia_bits: std::array::from_fn(|i| body.inv_inertia[i].to_bits()),
            friction_bits: body.friction.to_bits(),
            restitution_bits: body.restitution.to_bits(),
            linear_damping_bits: body.linear_damping.to_bits(),
            angular_damping_bits: body.angular_damping.to_bits(),
            force_accumulator,
            torque_accumulator,
            sleeping: body.sleeping,
            sleep_timer_bits: body.sleep_timer.to_bits(),
            sleep_counter: body.sleep_counter,
            is_sensor: body.is_sensor,
            collision_group: body.collision_group,
            collision_mask: body.collision_mask,
        }
    }
}

/// Bitwise snapshot of a collision event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollisionEventSnapshot<const D: usize> {
    pub body_a: BodyHandle,
    pub body_b: BodyHandle,
    pub impulse: u64,
    pub normal: [u64; D],
    pub depth: u64,
}

impl<const D: usize> CollisionEventSnapshot<D> {
    pub fn from_event(event: &crate::contact::CollisionEvent<D>) -> Self {
        Self {
            body_a: event.body_a,
            body_b: event.body_b,
            impulse: event.impulse.to_bits(),
            normal: std::array::from_fn(|i| event.normal[i].to_bits()),
            depth: event.depth.to_bits(),
        }
    }
}

/// Snapshot of a sensor overlap event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SensorEventSnapshot {
    pub sensor: BodyHandle,
    pub other: BodyHandle,
}

impl SensorEventSnapshot {
    pub fn from_event(event: &crate::contact::SensorEvent) -> Self {
        Self {
            sensor: event.sensor,
            other: event.other,
        }
    }
}

/// Bitwise projection of world-level parameters that affect future steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldConfigSnapshot<const D: usize> {
    pub gravity_bits: [u64; D],
    pub solver_iterations: usize,
    pub sleep_threshold_bits: u64,
    pub sleep_ticks: u32,
    pub slop_bits: u64,
    pub baumgarte_bits: u64,
    pub compliance_bits: u64,
}

impl<const D: usize> WorldConfigSnapshot<D> {
    pub fn from_world(world: &PhysicsWorld<D>) -> Self {
        Self {
            gravity_bits: std::array::from_fn(|i| world.gravity[i].to_bits()),
            solver_iterations: world.solver_iterations,
            sleep_threshold_bits: world.sleep_threshold.to_bits(),
            sleep_ticks: world.sleep_ticks,
            slop_bits: world.slop.to_bits(),
            baumgarte_bits: world.baumgarte.to_bits(),
            compliance_bits: world.compliance.to_bits(),
        }
    }
}

/// Projection of selected world state and ordered event output.
///
/// Body entries are sorted by stable body handle. Collision and sensor event
/// sequences retain the order emitted by the world; reordering observable
/// events therefore changes this projection. This remains a comparison
/// projection, not a complete restartable world checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldSnapshot<const D: usize> {
    pub world_config: WorldConfigSnapshot<D>,
    pub bodies: Vec<BodySnapshot<D>>,
    pub collision_events: Vec<CollisionEventSnapshot<D>>,
    pub sensor_events: Vec<SensorEventSnapshot>,
}

impl<const D: usize> WorldSnapshot<D> {
    pub fn capture(world: &PhysicsWorld<D>) -> Self {
        let world_config = WorldConfigSnapshot::from_world(world);
        let mut bodies: Vec<_> = world.bodies.iter().map(BodySnapshot::from_body).collect();
        bodies.sort_by_key(|b| b.handle);

        let collision_events: Vec<_> = world
            .collision_events
            .iter()
            .map(CollisionEventSnapshot::from_event)
            .collect();
        let sensor_events: Vec<_> = world
            .sensor_events
            .iter()
            .map(SensorEventSnapshot::from_event)
            .collect();

        Self {
            world_config,
            bodies,
            collision_events,
            sensor_events,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contact::{CollisionEvent, SensorEvent};

    fn collision_event(body_a: usize, body_b: usize, impulse: f64) -> CollisionEvent<3> {
        CollisionEvent {
            body_a: BodyHandle(body_a),
            body_b: BodyHandle(body_b),
            impulse,
            normal: SVector::from([0.0, 1.0, 0.0]),
            depth: 0.1,
        }
    }

    #[test]
    fn world_snapshot_captures_solver_configuration() {
        let mut world = PhysicsWorld::<3>::default();
        let initial = WorldSnapshot::capture(&world);

        world.gravity[1] = -9.81;
        world.solver_iterations += 1;
        world.sleep_threshold = 0.25;
        world.sleep_ticks = 30;
        world.slop = 0.02;
        world.baumgarte = 0.3;
        world.compliance = 1e-6;

        let changed = WorldSnapshot::capture(&world);
        assert_ne!(initial, changed);
        assert_eq!(
            changed.world_config.solver_iterations,
            world.solver_iterations
        );
        assert_eq!(changed.world_config.sleep_ticks, 30);
    }

    #[test]
    fn body_snapshot_captures_physical_parameters_and_filters() {
        let mut world = PhysicsWorld::<3>::default();
        let handle = world.add_sphere(symtropy_math::Point::origin(), 0.5, 1.0);
        let initial = WorldSnapshot::capture(&world);

        let body = world.body_mut(handle).unwrap();
        body.friction = 0.9;
        body.restitution = 0.8;
        body.linear_damping = 0.1;
        body.collision_group = 0x0004;
        body.collision_mask = 0x00f0;
        body.is_sensor = true;
        body.net_id = Some(crate::body::NetId(42));

        let changed = WorldSnapshot::capture(&world);
        assert_ne!(initial, changed);
        assert_eq!(changed.bodies[0].net_id, Some(42));
        assert!(changed.bodies[0].is_sensor);
        assert_eq!(changed.bodies[0].collision_group, 0x0004);
        assert_eq!(changed.bodies[0].collision_mask, 0x00f0);
    }

    #[test]
    fn snapshot_preserves_collision_event_order() {
        let mut world = PhysicsWorld::<3>::default();
        world.collision_events = vec![collision_event(1, 2, 3.0), collision_event(3, 4, 5.0)];
        let forward = WorldSnapshot::capture(&world);

        world.collision_events.reverse();
        let reversed = WorldSnapshot::capture(&world);

        assert_ne!(forward.collision_events, reversed.collision_events);
        assert_ne!(forward, reversed);
    }

    #[test]
    fn snapshot_includes_sensor_events_in_emitted_order() {
        let mut world = PhysicsWorld::<3>::default();
        world.sensor_events = vec![
            SensorEvent {
                sensor: BodyHandle(7),
                other: BodyHandle(2),
            },
            SensorEvent {
                sensor: BodyHandle(8),
                other: BodyHandle(3),
            },
        ];

        let snapshot = WorldSnapshot::capture(&world);
        assert_eq!(
            snapshot.sensor_events,
            vec![
                SensorEventSnapshot {
                    sensor: BodyHandle(7),
                    other: BodyHandle(2),
                },
                SensorEventSnapshot {
                    sensor: BodyHandle(8),
                    other: BodyHandle(3),
                },
            ]
        );
    }
}
