// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Fixed-step intent resolution for the first Y-up humanoid embodiment.

use crate::{StepPolicy, TraversalInputFrame, TraversalProfile, TraversalProfileError};

/// Physics observation supplied before one controller update.
#[derive(Debug, Clone, PartialEq)]
pub struct TraversalObservation {
    /// Player velocity in world metres per second.
    pub linear_velocity_mps: [f64; 3],
    /// Best candidate contact normal directed from support toward the player.
    pub support_normal: Option<[f64; 3]>,
    /// Velocity of the body providing that support, or zero without support.
    pub support_velocity_mps: [f64; 3],
}

impl TraversalObservation {
    /// Constructs a free-flight observation.
    pub const fn airborne(linear_velocity_mps: [f64; 3]) -> Self {
        Self {
            linear_velocity_mps,
            support_normal: None,
            support_velocity_mps: [0.0; 3],
        }
    }
}

/// Acceleration and jump request to apply before the corresponding physics step.
#[derive(Debug, PartialEq)]
pub struct TraversalCommand {
    pub(crate) tick: u64,
    pub(crate) profile_digest: String,
    /// Horizontal world acceleration; Y is always zero.
    pub(crate) horizontal_acceleration_mps2: [f64; 3],
    /// Requested world-space Y velocity after jump impulse, if a buffered jump fired.
    pub(crate) jump_vertical_velocity_mps: Option<f64>,
    pub(crate) grounded: bool,
}

impl TraversalCommand {
    /// Authoritative tick for which this command was generated.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Digest of the exact traversal profile used to create this command.
    pub fn profile_digest(&self) -> &str {
        &self.profile_digest
    }

    /// Horizontal acceleration in world metres per second squared.
    pub fn horizontal_acceleration_mps2(&self) -> [f64; 3] {
        self.horizontal_acceleration_mps2
    }

    /// Requested world-space vertical takeoff velocity, if a jump fired.
    pub fn jump_vertical_velocity_mps(&self) -> Option<f64> {
        self.jump_vertical_velocity_mps
    }

    /// Whether the previous-step support qualified as ground.
    pub fn grounded(&self) -> bool {
        self.grounded
    }
}

/// Stateful, deterministic traversal policy for one player embodiment.
pub struct TraversalController {
    profile: TraversalProfile,
    profile_digest: String,
    next_tick: Option<u64>,
    last_grounded_tick: Option<u64>,
    jump_buffer_expires: Option<u64>,
}

impl TraversalController {
    /// Validates and freezes the traversal profile for this controller instance.
    ///
    /// Version 1 currently supports a Y-up, -Z-forward, +X-strafe frame and
    /// disabled automatic step-up. Bounded auto-step is rejected until a
    /// grounded-only shape-cast implementation exists.
    pub fn new(profile: TraversalProfile) -> Result<Self, TraversalControllerError> {
        profile
            .verify()
            .map_err(TraversalControllerError::InvalidProfile)?;
        if profile.controller_id != "vector.acceleration-controller"
            || profile.controller_version != 1
        {
            return Err(TraversalControllerError::UnsupportedController);
        }
        if profile.collision_margin_m != 0.0 {
            return Err(TraversalControllerError::UnsupportedCollisionMargin);
        }
        if profile.gravity_mps2[1] >= 0.0
            || profile.gravity_mps2[0].abs() > 1e-9
            || profile.gravity_mps2[2].abs() > 1e-9
        {
            return Err(TraversalControllerError::UnsupportedGravityFrame);
        }
        if profile.step_policy != StepPolicy::Disabled {
            return Err(TraversalControllerError::UnsupportedStepPolicy);
        }
        let profile_digest = profile
            .digest()
            .map_err(TraversalControllerError::InvalidProfile)?;
        Ok(Self {
            profile,
            profile_digest,
            next_tick: Some(0),
            last_grounded_tick: None,
            jump_buffer_expires: None,
        })
    }

    /// Returns the immutable profile whose digest identifies this controller.
    pub fn profile(&self) -> &TraversalProfile {
        &self.profile
    }

    /// Digest binding the controller instance to its immutable profile.
    pub fn profile_digest(&self) -> &str {
        &self.profile_digest
    }

    /// Resolves input intent and previous-step physics observations into one command.
    ///
    /// Movement is acceleration-limited. With neutral input while grounded,
    /// braking is applied; in air, neutral input preserves momentum. The input
    /// basis is Y-up, -Z-forward and +X-strafe.
    pub fn advance(
        &mut self,
        input: &TraversalInputFrame,
        observation: &TraversalObservation,
    ) -> Result<TraversalCommand, TraversalControllerError> {
        let expected_tick = self
            .next_tick
            .ok_or(TraversalControllerError::TickOverflow)?;
        if input.tick != expected_tick {
            return Err(TraversalControllerError::UnexpectedTick {
                expected: expected_tick,
                actual: input.tick,
            });
        }

        validate_vector(observation.linear_velocity_mps, "linear_velocity_mps")?;
        validate_vector(observation.support_velocity_mps, "support_velocity_mps")?;

        let support_normal = match observation.support_normal {
            Some(normal) => {
                validate_vector(normal, "support_normal")?;
                let norm = magnitude(normal);
                if !norm.is_finite() || norm <= 1e-12 {
                    return Err(TraversalControllerError::InvalidSupportNormal);
                }
                Some(scale(normal, 1.0 / norm))
            }
            None => None,
        };

        let grounded =
            support_normal.is_some_and(|normal| normal[1] >= self.profile.max_slope_cosine);
        let tick = input.tick;

        // Work out the buffered jump transition without mutating controller state.
        let mut next_jump_buffer_expires = self.jump_buffer_expires;
        if input.was_pressed(self.profile.jump_button_code) {
            next_jump_buffer_expires = Some(
                tick.checked_add(u64::from(self.profile.jump_buffer_ticks))
                    .ok_or(TraversalControllerError::TickOverflow)?,
            );
        }
        if next_jump_buffer_expires.is_some_and(|expires| tick > expires) {
            next_jump_buffer_expires = None;
        }

        let next_last_grounded_tick = if grounded {
            Some(tick)
        } else {
            self.last_grounded_tick
        };
        let can_jump = next_last_grounded_tick.is_some_and(|last_grounded| {
            tick >= last_grounded
                && tick - last_grounded <= u64::from(self.profile.coyote_time_ticks)
        });
        let jump_requested = next_jump_buffer_expires.is_some() && can_jump;

        let mut final_last_grounded_tick = next_last_grounded_tick;
        if jump_requested {
            next_jump_buffer_expires = None;
            // Consume the current ground/coyote entitlement: one edge cannot double-jump.
            final_last_grounded_tick = None;
        }

        let forward = axis_unit(input.axis(self.profile.forward_axis_code));
        let strafe = axis_unit(input.axis(self.profile.strafe_axis_code));
        let mut desired_direction = [strafe, 0.0, -forward];
        let input_magnitude = magnitude(desired_direction);
        if input_magnitude > 1.0 {
            desired_direction = scale(desired_direction, 1.0 / input_magnitude);
        }

        let current_horizontal = [
            observation.linear_velocity_mps[0],
            0.0,
            observation.linear_velocity_mps[2],
        ];
        let support_horizontal = if grounded {
            [
                observation.support_velocity_mps[0],
                0.0,
                observation.support_velocity_mps[2],
            ]
        } else {
            [0.0; 3]
        };
        let relative_velocity = subtract(current_horizontal, support_horizontal);
        validate_vector(relative_velocity, "relative_velocity_mps")?;
        let has_direction = magnitude(desired_direction) > 1e-12;

        let mut target_relative_velocity = [0.0; 3];
        if has_direction {
            target_relative_velocity = scale(desired_direction, self.profile.max_ground_speed_mps);
        }

        let horizontal_acceleration = if !grounded && !has_direction {
            // Preserve airborne momentum when the player releases the controls.
            [0.0; 3]
        } else {
            let velocity_error = subtract(target_relative_velocity, relative_velocity);
            validate_vector(velocity_error, "velocity_error_mps")?;
            let error_magnitude = magnitude(velocity_error);
            if !error_magnitude.is_finite() {
                return Err(TraversalControllerError::InvalidVector(
                    "velocity_error_mps",
                ));
            }
            if error_magnitude <= 1e-12 {
                [0.0; 3]
            } else {
                let braking = !has_direction || dot(relative_velocity, velocity_error) < 0.0;
                let acceleration_limit = if grounded {
                    if braking {
                        self.profile.ground_braking_mps2
                    } else {
                        self.profile.ground_acceleration_mps2
                    }
                } else {
                    self.profile.air_acceleration_mps2
                };
                let dt = f64::from(self.profile.tick_rate.denominator())
                    / f64::from(self.profile.tick_rate.numerator_hz());
                let desired_acceleration = scale(velocity_error, 1.0 / dt);
                validate_vector(desired_acceleration, "desired_acceleration_mps2")?;
                let desired_magnitude = magnitude(desired_acceleration);
                if !desired_magnitude.is_finite() {
                    return Err(TraversalControllerError::InvalidVector(
                        "desired_acceleration_mps2",
                    ));
                }
                if desired_magnitude > acceleration_limit {
                    scale(desired_acceleration, acceleration_limit / desired_magnitude)
                } else {
                    desired_acceleration
                }
            }
        };

        let command = TraversalCommand {
            tick,
            profile_digest: self.profile_digest.clone(),
            horizontal_acceleration_mps2: horizontal_acceleration,
            jump_vertical_velocity_mps: jump_requested.then_some(
                observation.support_velocity_mps[1] + self.profile.jump_takeoff_speed_mps,
            ),
            grounded,
        };

        self.next_tick = tick.checked_add(1);
        self.last_grounded_tick = final_last_grounded_tick;
        self.jump_buffer_expires = next_jump_buffer_expires;
        Ok(command)
    }
}

/// Errors from the first traversal-controller policy.
#[derive(Debug)]
pub enum TraversalControllerError {
    InvalidProfile(TraversalProfileError),
    UnsupportedController,
    UnsupportedCollisionMargin,
    UnsupportedGravityFrame,
    UnsupportedStepPolicy,
    UnexpectedTick { expected: u64, actual: u64 },
    InvalidVector(&'static str),
    InvalidSupportNormal,
    TickOverflow,
}

impl std::fmt::Display for TraversalControllerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidProfile(error) => write!(formatter, "invalid traversal profile: {error}"),
            Self::UnsupportedController => {
                formatter.write_str("traversal controller ID or version is not supported")
            }
            Self::UnsupportedCollisionMargin => {
                formatter.write_str("controller v1 does not implement a collision margin")
            }
            Self::UnsupportedGravityFrame => {
                formatter.write_str("controller v1 requires Y-up gravity with negative Y")
            }
            Self::UnsupportedStepPolicy => {
                formatter.write_str("controller v1 does not implement automatic step-up")
            }
            Self::UnexpectedTick { expected, actual } => write!(
                formatter,
                "expected controller tick {expected}, received {actual}"
            ),
            Self::InvalidVector(name) => {
                write!(
                    formatter,
                    "physics observation vector {name} must be finite"
                )
            }
            Self::InvalidSupportNormal => {
                formatter.write_str("support normal must have a finite non-zero magnitude")
            }
            Self::TickOverflow => formatter.write_str("traversal controller tick overflow"),
        }
    }
}

impl std::error::Error for TraversalControllerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidProfile(error) => Some(error),
            _ => None,
        }
    }
}

fn validate_vector(vector: [f64; 3], name: &'static str) -> Result<(), TraversalControllerError> {
    if vector.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(TraversalControllerError::InvalidVector(name))
    }
}

fn magnitude(vector: [f64; 3]) -> f64 {
    vector[0].hypot(vector[1]).hypot(vector[2])
}

fn scale(vector: [f64; 3], scalar: f64) -> [f64; 3] {
    [vector[0] * scalar, vector[1] * scalar, vector[2] * scalar]
}

fn subtract(left: [f64; 3], right: [f64; 3]) -> [f64; 3] {
    [left[0] - right[0], left[1] - right[1], left[2] - right[2]]
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn axis_unit(value: i16) -> f64 {
    (f64::from(value) / f64::from(i16::MAX)).clamp(-1.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AxisValue, SubtickInputPolicy, TRAVERSAL_PROFILE_SCHEMA_VERSION, TraversalInputFrame,
    };
    use symtropy_game_state::input_timeline::RationalTickRate;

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

    fn frame(tick: u64, axes: Vec<AxisValue>, pressed: Vec<u16>) -> TraversalInputFrame {
        TraversalInputFrame {
            tick,
            held_buttons: Vec::new(),
            pressed_buttons: pressed,
            released_buttons: Vec::new(),
            transitions: Vec::new(),
            axes,
        }
    }

    fn ground() -> TraversalObservation {
        TraversalObservation {
            linear_velocity_mps: [0.0; 3],
            support_normal: Some([0.0, 1.0, 0.0]),
            support_velocity_mps: [0.0; 3],
        }
    }

    #[test]
    fn ground_input_is_acceleration_limited_and_uses_y_up_forward_basis() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let command = controller
            .advance(
                &frame(
                    0,
                    vec![AxisValue {
                        code: 1,
                        value: i16::MAX,
                    }],
                    Vec::new(),
                ),
                &ground(),
            )
            .unwrap();

        assert!(command.grounded);
        assert!((command.horizontal_acceleration_mps2[2] + 28.0).abs() < 1e-9);
        assert_eq!(command.horizontal_acceleration_mps2[1], 0.0);
    }

    #[test]
    fn grounded_neutral_input_applies_bounded_braking() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let mut observation = ground();
        observation.linear_velocity_mps = [4.0, 0.0, 0.0];
        let command = controller
            .advance(&frame(0, Vec::new(), Vec::new()), &observation)
            .unwrap();

        assert!((command.horizontal_acceleration_mps2[0] + 36.0).abs() < 1e-9);
    }

    #[test]
    fn airborne_neutral_input_preserves_momentum() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let mut observation = TraversalObservation::airborne([5.0, 0.0, 0.0]);
        observation.support_normal = None;
        let command = controller
            .advance(&frame(0, Vec::new(), Vec::new()), &observation)
            .unwrap();

        assert_eq!(command.horizontal_acceleration_mps2, [0.0; 3]);
    }

    #[test]
    fn airborne_directional_input_uses_air_acceleration_limit() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let command = controller
            .advance(
                &frame(
                    0,
                    vec![AxisValue {
                        code: 1,
                        value: i16::MAX,
                    }],
                    Vec::new(),
                ),
                &TraversalObservation::airborne([0.0; 3]),
            )
            .unwrap();

        assert!((command.horizontal_acceleration_mps2[2] + 8.0).abs() < 1e-9);
    }

    #[test]
    fn buffered_jump_fires_when_support_is_regained() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let airborne = TraversalObservation::airborne([0.0; 3]);
        let first = controller
            .advance(&frame(0, Vec::new(), vec![3]), &airborne)
            .unwrap();
        assert_eq!(first.jump_vertical_velocity_mps, None);

        let landed = controller
            .advance(&frame(1, Vec::new(), Vec::new()), &ground())
            .unwrap();
        assert_eq!(landed.jump_vertical_velocity_mps, Some(6.5));
    }

    #[test]
    fn coyote_jump_is_available_only_inside_declared_tick_window() {
        let mut controller = TraversalController::new(profile()).unwrap();
        controller
            .advance(&frame(0, Vec::new(), Vec::new()), &ground())
            .unwrap();

        let jump = controller
            .advance(
                &frame(1, Vec::new(), vec![3]),
                &TraversalObservation::airborne([0.0; 3]),
            )
            .unwrap();
        assert_eq!(jump.jump_vertical_velocity_mps, Some(6.5));

        let mut expired = TraversalController::new(profile()).unwrap();
        expired
            .advance(&frame(0, Vec::new(), Vec::new()), &ground())
            .unwrap();
        for tick in 1..=7 {
            expired
                .advance(
                    &frame(tick, Vec::new(), Vec::new()),
                    &TraversalObservation::airborne([0.0; 3]),
                )
                .unwrap();
        }
        let no_jump = expired
            .advance(
                &frame(8, Vec::new(), vec![3]),
                &TraversalObservation::airborne([0.0; 3]),
            )
            .unwrap();
        assert_eq!(no_jump.jump_vertical_velocity_mps, None);
    }

    #[test]
    fn vertical_support_velocity_is_included_in_jump_takeoff() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let mut observation = ground();
        observation.support_velocity_mps = [2.0, 1.5, 0.0];
        let command = controller
            .advance(&frame(0, Vec::new(), vec![3]), &observation)
            .unwrap();

        assert_eq!(command.jump_vertical_velocity_mps, Some(8.0));
    }

    #[test]
    fn steep_contact_is_not_grounded() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let observation = TraversalObservation {
            linear_velocity_mps: [0.0; 3],
            support_normal: Some([0.8, 0.6, 0.0]),
            support_velocity_mps: [0.0; 3],
        };
        let command = controller
            .advance(&frame(0, Vec::new(), Vec::new()), &observation)
            .unwrap();
        assert!(!command.grounded);
    }

    #[test]
    fn rejects_unsupported_controller_identity_and_collision_margin() {
        let mut unknown_controller = profile();
        unknown_controller.controller_id = "vector.future-controller".to_owned();
        assert!(matches!(
            TraversalController::new(unknown_controller),
            Err(TraversalControllerError::UnsupportedController)
        ));

        let mut margin_profile = profile();
        margin_profile.collision_margin_m = 0.01;
        assert!(matches!(
            TraversalController::new(margin_profile),
            Err(TraversalControllerError::UnsupportedCollisionMargin)
        ));
    }

    #[test]
    fn rejects_unsupported_step_policy_and_gravity_frame() {
        let mut step_profile = profile();
        step_profile.step_policy = StepPolicy::BoundedAutoStep;
        step_profile.max_step_height_m = 0.2;
        step_profile.max_step_width_m = 0.3;
        assert!(matches!(
            TraversalController::new(step_profile),
            Err(TraversalControllerError::UnsupportedStepPolicy)
        ));

        let mut gravity_profile = profile();
        gravity_profile.gravity_mps2 = [0.0, 0.0, -9.81];
        assert!(matches!(
            TraversalController::new(gravity_profile),
            Err(TraversalControllerError::UnsupportedGravityFrame)
        ));
    }

    #[test]
    fn rejects_non_finite_observations_and_skipped_ticks() {
        let mut controller = TraversalController::new(profile()).unwrap();
        let mut invalid = ground();
        invalid.linear_velocity_mps[0] = f64::NAN;
        assert!(matches!(
            controller.advance(&frame(0, Vec::new(), Vec::new()), &invalid),
            Err(TraversalControllerError::InvalidVector(
                "linear_velocity_mps"
            ))
        ));

        assert!(matches!(
            controller.advance(&frame(1, Vec::new(), Vec::new()), &ground()),
            Err(TraversalControllerError::UnexpectedTick {
                expected: 0,
                actual: 1
            })
        ));
    }
}
