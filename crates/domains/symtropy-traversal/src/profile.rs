// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Versioned, content-addressed traversal rules.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{error::Error, fmt};
use symtropy_game_state::{StableId, input_timeline::RationalTickRate};

/// Serialized traversal-profile schema.
pub const TRAVERSAL_PROFILE_SCHEMA_VERSION: u32 = 1;

/// Explicit policy for assigning sub-tick input changes to controller updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtickInputPolicy {
    /// Apply every ordered event assigned to a tick before that tick's one
    /// controller update. Sub-tick phases and sequence order are preserved in
    /// the source timeline, but do not create extra physics substeps.
    ApplyAllEventsAtTickBoundary,
}

/// Declared traversal step-up capability. The controller must implement the
/// selected rule or reject the profile; it must never silently approximate it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepPolicy {
    /// No automatic step-up is permitted.
    Disabled,
    /// Permit only steps within the profile's explicit height and width bounds.
    BoundedAutoStep,
}

/// A complete identity for one controller/ruleset/body/timebase combination.
///
/// Profile digests identify declared configuration. They do not prove that a
/// build used the profile or that a physics engine honoured its parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraversalProfile {
    pub schema_version: u32,
    pub profile_id: String,
    pub controller_id: String,
    pub controller_version: u32,
    pub collider_shape_id: String,
    pub tick_rate: RationalTickRate,
    /// World-space gravity used by this profile, in metres per second squared.
    pub gravity_mps2: [f64; 3],
    pub subtick_input_policy: SubtickInputPolicy,
    pub forward_axis_code: u16,
    pub strafe_axis_code: u16,
    pub jump_button_code: u16,
    pub max_ground_speed_mps: f64,
    pub ground_acceleration_mps2: f64,
    pub ground_braking_mps2: f64,
    pub air_acceleration_mps2: f64,
    pub jump_takeoff_speed_mps: f64,
    pub body_radius_m: f64,
    /// Half-height measured from the collider centre; must be at least radius.
    pub body_half_height_m: f64,
    pub collision_margin_m: f64,
    /// Minimum acceptable upward component of a support normal.
    /// 1.0 is a flat floor only; 0.0 accepts vertical surfaces.
    pub max_slope_cosine: f64,
    pub step_policy: StepPolicy,
    pub max_step_height_m: f64,
    pub max_step_width_m: f64,
    pub coyote_time_ticks: u16,
    pub jump_buffer_ticks: u16,
}

impl TraversalProfile {
    /// Validates this profile before it is used to configure a run.
    pub fn verify(&self) -> Result<(), TraversalProfileError> {
        if self.schema_version != TRAVERSAL_PROFILE_SCHEMA_VERSION {
            return Err(TraversalProfileError::UnsupportedSchema(
                self.schema_version,
            ));
        }
        if self.controller_version == 0 {
            return Err(TraversalProfileError::InvalidField("controller_version"));
        }
        StableId::parse(self.profile_id.clone())
            .map_err(|_| TraversalProfileError::InvalidField("profile_id"))?;
        StableId::parse(self.controller_id.clone())
            .map_err(|_| TraversalProfileError::InvalidField("controller_id"))?;
        StableId::parse(self.collider_shape_id.clone())
            .map_err(|_| TraversalProfileError::InvalidField("collider_shape_id"))?;

        let canonical_rate =
            RationalTickRate::new(self.tick_rate.numerator_hz(), self.tick_rate.denominator())
                .map_err(|_| TraversalProfileError::InvalidField("tick_rate"))?;
        if canonical_rate != self.tick_rate {
            return Err(TraversalProfileError::InvalidField("tick_rate"));
        }

        if self.gravity_mps2.iter().any(|value| !value.is_finite()) {
            return Err(TraversalProfileError::NonFiniteField("gravity_mps2"));
        }

        for (name, value) in [
            ("max_ground_speed_mps", self.max_ground_speed_mps),
            ("ground_acceleration_mps2", self.ground_acceleration_mps2),
            ("ground_braking_mps2", self.ground_braking_mps2),
            ("air_acceleration_mps2", self.air_acceleration_mps2),
            ("jump_takeoff_speed_mps", self.jump_takeoff_speed_mps),
            ("body_radius_m", self.body_radius_m),
            ("body_half_height_m", self.body_half_height_m),
            ("collision_margin_m", self.collision_margin_m),
            ("max_slope_cosine", self.max_slope_cosine),
            ("max_step_height_m", self.max_step_height_m),
            ("max_step_width_m", self.max_step_width_m),
        ] {
            if !value.is_finite() {
                return Err(TraversalProfileError::NonFiniteField(name));
            }
        }

        for (name, value) in [
            ("max_ground_speed_mps", self.max_ground_speed_mps),
            ("ground_acceleration_mps2", self.ground_acceleration_mps2),
            ("ground_braking_mps2", self.ground_braking_mps2),
            ("air_acceleration_mps2", self.air_acceleration_mps2),
            ("jump_takeoff_speed_mps", self.jump_takeoff_speed_mps),
            ("body_radius_m", self.body_radius_m),
        ] {
            if value <= 0.0 {
                return Err(TraversalProfileError::NonPositiveField(name));
            }
        }

        if self.body_half_height_m < self.body_radius_m {
            return Err(TraversalProfileError::InvalidField("body_half_height_m"));
        }
        if self.collision_margin_m < 0.0 || self.collision_margin_m >= self.body_radius_m {
            return Err(TraversalProfileError::InvalidField("collision_margin_m"));
        }
        if !(0.0..=1.0).contains(&self.max_slope_cosine) {
            return Err(TraversalProfileError::InvalidField("max_slope_cosine"));
        }
        if self.max_step_height_m < 0.0 || self.max_step_width_m < 0.0 {
            return Err(TraversalProfileError::InvalidField("step_bounds"));
        }
        match self.step_policy {
            StepPolicy::Disabled
                if self.max_step_height_m != 0.0 || self.max_step_width_m != 0.0 =>
            {
                return Err(TraversalProfileError::InvalidField("step_bounds"));
            }
            StepPolicy::BoundedAutoStep
                if self.max_step_height_m <= 0.0 || self.max_step_width_m <= 0.0 =>
            {
                return Err(TraversalProfileError::InvalidField("step_bounds"));
            }
            _ => {}
        }
        if self.forward_axis_code == self.strafe_axis_code {
            return Err(TraversalProfileError::AliasedMovementAxes);
        }
        Ok(())
    }

    /// SHA-256 digest of the validated canonical serde representation.
    ///
    /// Keep this serialization schema stable; semantic changes must increment
    /// TRAVERSAL_PROFILE_SCHEMA_VERSION.
    pub fn digest(&self) -> Result<String, TraversalProfileError> {
        self.verify()?;
        let bytes = serde_json::to_vec(self).map_err(TraversalProfileError::Serialization)?;
        let digest = Sha256::digest(bytes);
        Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
    }
}

/// Fail-closed validation errors for traversal profiles.
#[derive(Debug)]
pub enum TraversalProfileError {
    UnsupportedSchema(u32),
    InvalidField(&'static str),
    NonFiniteField(&'static str),
    NonPositiveField(&'static str),
    AliasedMovementAxes,
    Serialization(serde_json::Error),
}

impl fmt::Display for TraversalProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchema(version) => {
                write!(formatter, "unsupported traversal profile schema {version}")
            }
            Self::InvalidField(name) => write!(formatter, "invalid traversal profile field {name}"),
            Self::NonFiniteField(name) => {
                write!(formatter, "traversal profile field {name} must be finite")
            }
            Self::NonPositiveField(name) => {
                write!(formatter, "traversal profile field {name} must be positive")
            }
            Self::AliasedMovementAxes => {
                formatter.write_str("forward and strafe axes must use distinct codes")
            }
            Self::Serialization(error) => {
                write!(formatter, "could not serialize traversal profile: {error}")
            }
        }
    }
}

impl Error for TraversalProfileError {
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
            collision_margin_m: 0.02,
            max_slope_cosine: std::f64::consts::FRAC_1_SQRT_2,
            step_policy: StepPolicy::Disabled,
            max_step_height_m: 0.0,
            max_step_width_m: 0.0,
            coyote_time_ticks: 6,
            jump_buffer_ticks: 8,
        }
    }

    #[test]
    fn valid_profile_has_stable_digest() {
        let value = profile();
        assert_eq!(value.digest().unwrap(), value.digest().unwrap());
        assert_eq!(value.digest().unwrap().len(), 64);
    }

    #[test]
    fn digest_changes_when_a_competitive_parameter_changes() {
        let mut changed = profile();
        let original = changed.digest().unwrap();
        changed.max_ground_speed_mps += 0.25;
        assert_ne!(original, changed.digest().unwrap());
    }

    #[test]
    fn profile_serialization_round_trip_preserves_identity() {
        let original = profile();
        let encoded = serde_json::to_vec(&original).unwrap();
        let decoded: TraversalProfile = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(original.digest().unwrap(), decoded.digest().unwrap());
    }

    #[test]
    fn gravity_and_step_rules_are_part_of_profile_identity() {
        let original = profile();
        let original_digest = original.digest().unwrap();

        let mut changed_gravity = original.clone();
        changed_gravity.gravity_mps2[1] = -9.8;
        assert_ne!(original_digest, changed_gravity.digest().unwrap());

        let mut changed_step_rule = original;
        changed_step_rule.step_policy = StepPolicy::BoundedAutoStep;
        changed_step_rule.max_step_height_m = 0.25;
        changed_step_rule.max_step_width_m = 0.35;
        assert_ne!(original_digest, changed_step_rule.digest().unwrap());
    }

    #[test]
    fn bounded_auto_step_requires_explicit_positive_bounds() {
        let mut invalid = profile();
        invalid.step_policy = StepPolicy::BoundedAutoStep;
        assert!(invalid.verify().is_err());

        invalid.max_step_height_m = 0.2;
        invalid.max_step_width_m = 0.3;
        assert!(invalid.verify().is_ok());
    }

    #[test]
    fn rejects_non_finite_physics_parameters() {
        let mut invalid = profile();
        invalid.jump_takeoff_speed_mps = f64::NAN;
        assert!(matches!(
            invalid.verify(),
            Err(TraversalProfileError::NonFiniteField(
                "jump_takeoff_speed_mps"
            ))
        ));
    }

    #[test]
    fn rejects_aliased_movement_axes() {
        let mut invalid = profile();
        invalid.forward_axis_code = invalid.strafe_axis_code;
        assert!(matches!(
            invalid.verify(),
            Err(TraversalProfileError::AliasedMovementAxes)
        ));
    }

    #[test]
    fn rejects_collider_and_margin_inconsistency() {
        let mut invalid = profile();
        invalid.body_half_height_m = 0.2;
        assert!(invalid.verify().is_err());

        invalid.body_half_height_m = 0.9;
        invalid.collision_margin_m = invalid.body_radius_m;
        assert!(invalid.verify().is_err());
    }
}
