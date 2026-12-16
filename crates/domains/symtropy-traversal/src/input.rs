// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Deterministic reduction from the canonical input tape to per-tick intent.

use std::collections::{BTreeMap, BTreeSet};
use symtropy_game_state::input_timeline::{
    InputChange, InputTimeline, RationalTickRate, TimedInputChange,
};

use crate::{TraversalProfile, TraversalProfileError};

/// A fixed-point analog axis value at a controller tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AxisValue {
    pub code: u16,
    pub value: i16,
}

/// Immutable input intent for one authoritative simulation tick.
///
/// Press and release edges are retained independently of the final held state,
/// so a press and release in the same tick are both observable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraversalInputFrame {
    pub(crate) tick: u64,
    pub(crate) held_buttons: Vec<u16>,
    pub(crate) pressed_buttons: Vec<u16>,
    pub(crate) released_buttons: Vec<u16>,
    /// Original ordered transitions for this tick, including exact phase and sequence.
    pub(crate) transitions: Vec<TimedInputChange>,
    pub(crate) axes: Vec<AxisValue>,
}

impl TraversalInputFrame {
    /// Authoritative simulation tick for this immutable input frame.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Sorted button codes held after applying this tick's transitions.
    pub fn held_buttons(&self) -> &[u16] {
        &self.held_buttons
    }

    /// Sorted press edges observed during this tick.
    pub fn pressed_buttons(&self) -> &[u16] {
        &self.pressed_buttons
    }

    /// Sorted release edges observed during this tick.
    pub fn released_buttons(&self) -> &[u16] {
        &self.released_buttons
    }

    /// Original ordered transitions, preserving phase and capture sequence.
    pub fn transitions(&self) -> &[TimedInputChange] {
        &self.transitions
    }

    /// Sorted analog-axis samples after applying this tick's transitions.
    pub fn axes(&self) -> &[AxisValue] {
        &self.axes
    }

    pub fn is_held(&self, code: u16) -> bool {
        self.held_buttons.binary_search(&code).is_ok()
    }

    pub fn was_pressed(&self, code: u16) -> bool {
        self.pressed_buttons.binary_search(&code).is_ok()
    }

    pub fn was_released(&self, code: u16) -> bool {
        self.released_buttons.binary_search(&code).is_ok()
    }

    /// Returns the latest signed axis sample, or zero when no sample exists.
    pub fn axis(&self, code: u16) -> i16 {
        self.axes
            .binary_search_by_key(&code, |axis| axis.code)
            .map_or(0, |index| self.axes[index].value)
    }

    /// Converts the full signed i16 range to a clamped [-1, 1] value.
    pub fn normalized_axis(&self, code: u16) -> f32 {
        (f32::from(self.axis(code)) / f32::from(i16::MAX)).clamp(-1.0, 1.0)
    }
}

/// Sequential reducer for an already-validated input timeline.
///
/// The cursor is intentionally strict: callers must request ticks starting at
/// zero and advance exactly one tick at a time. This prevents silent loss of
/// a press/release edge when a controller skips an update.
pub struct TraversalInputCursor<'a> {
    timeline: &'a InputTimeline,
    next_event: usize,
    next_tick: Option<u64>,
    held_buttons: BTreeSet<u16>,
    axes: BTreeMap<u16, i16>,
}

impl<'a> TraversalInputCursor<'a> {
    /// Verifies both inputs and requires the profile and tape to share a timebase.
    pub fn new(
        profile: &TraversalProfile,
        timeline: &'a InputTimeline,
    ) -> Result<Self, TraversalInputError> {
        profile
            .verify()
            .map_err(TraversalInputError::InvalidProfile)?;
        timeline
            .verify()
            .map_err(|error| TraversalInputError::InvalidTimeline(error.to_string()))?;

        let expected_rate = RationalTickRate::new(
            profile.tick_rate.numerator_hz(),
            profile.tick_rate.denominator(),
        )
        .map_err(|error| TraversalInputError::InvalidTimebase(error.to_string()))?;
        if timeline.tick_rate != expected_rate {
            return Err(TraversalInputError::TimebaseMismatch);
        }

        let held_buttons = timeline
            .initial_state
            .buttons_down
            .iter()
            .copied()
            .collect();
        let axes = timeline
            .initial_state
            .axes
            .iter()
            .map(|axis| (axis.code, axis.value))
            .collect();

        Ok(Self {
            timeline,
            next_event: 0,
            next_tick: Some(0),
            held_buttons,
            axes,
        })
    }

    /// Applies every event assigned to tick and returns the resulting intent.
    ///
    /// Under ApplyAllEventsAtTickBoundary, event phase and sequence determine
    /// their canonical order inside the source tick, then the final held/axis
    /// state is presented to one controller update. No extra physics substep is
    /// implied by a sub-tick phase.
    pub fn advance_tick(&mut self, tick: u64) -> Result<TraversalInputFrame, TraversalInputError> {
        let expected = self.next_tick.ok_or(TraversalInputError::TickOverflow)?;
        if tick != expected {
            return Err(TraversalInputError::UnexpectedTick {
                expected,
                actual: tick,
            });
        }

        let mut pressed_buttons = BTreeSet::new();
        let mut released_buttons = BTreeSet::new();
        let mut transitions = Vec::new();

        while let Some(event) = self.timeline.events.get(self.next_event) {
            if event.tick < tick {
                return Err(TraversalInputError::UnconsumedPastEvent {
                    event_tick: event.tick,
                    requested_tick: tick,
                });
            }
            if event.tick > tick {
                break;
            }

            transitions.push(*event);
            match event.change {
                InputChange::Button { code, down: true } => {
                    if !self.held_buttons.insert(code) {
                        return Err(TraversalInputError::InvalidButtonTransition(code));
                    }
                    pressed_buttons.insert(code);
                }
                InputChange::Button { code, down: false } => {
                    if !self.held_buttons.remove(&code) {
                        return Err(TraversalInputError::InvalidButtonTransition(code));
                    }
                    released_buttons.insert(code);
                }
                InputChange::Axis { code, value } => {
                    self.axes.insert(code, value);
                }
            }
            self.next_event += 1;
        }

        let frame = TraversalInputFrame {
            tick,
            held_buttons: self.held_buttons.iter().copied().collect(),
            pressed_buttons: pressed_buttons.into_iter().collect(),
            released_buttons: released_buttons.into_iter().collect(),
            transitions,
            axes: self
                .axes
                .iter()
                .map(|(&code, &value)| AxisValue { code, value })
                .collect(),
        };

        self.next_tick = tick.checked_add(1);
        Ok(frame)
    }
}

/// Errors from profile/timeline validation and sequential intent reduction.
#[derive(Debug)]
pub enum TraversalInputError {
    InvalidProfile(TraversalProfileError),
    InvalidTimeline(String),
    InvalidTimebase(String),
    TimebaseMismatch,
    UnexpectedTick {
        expected: u64,
        actual: u64,
    },
    UnconsumedPastEvent {
        event_tick: u64,
        requested_tick: u64,
    },
    InvalidButtonTransition(u16),
    TickOverflow,
}

impl std::fmt::Display for TraversalInputError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidProfile(error) => write!(formatter, "invalid traversal profile: {error}"),
            Self::InvalidTimeline(error) => write!(formatter, "invalid input timeline: {error}"),
            Self::InvalidTimebase(error) => write!(formatter, "invalid input timebase: {error}"),
            Self::TimebaseMismatch => {
                formatter.write_str("input timeline and traversal profile tick rates differ")
            }
            Self::UnexpectedTick { expected, actual } => {
                write!(
                    formatter,
                    "expected traversal tick {expected}, received {actual}"
                )
            }
            Self::UnconsumedPastEvent {
                event_tick,
                requested_tick,
            } => write!(
                formatter,
                "input event at tick {event_tick} was not consumed before tick {requested_tick}"
            ),
            Self::InvalidButtonTransition(code) => {
                write!(formatter, "invalid button transition for code {code}")
            }
            Self::TickOverflow => formatter.write_str("traversal input tick counter overflow"),
        }
    }
}

impl std::error::Error for TraversalInputError {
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
    use crate::{SubtickInputPolicy, TRAVERSAL_PROFILE_SCHEMA_VERSION, TraversalProfile};
    use symtropy_game_state::input_timeline::{InitialAxisValue, InitialInputState};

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
            step_policy: crate::StepPolicy::Disabled,
            max_step_height_m: 0.0,
            max_step_width_m: 0.0,
            coyote_time_ticks: 6,
            jump_buffer_ticks: 8,
        }
    }

    #[test]
    fn same_tick_press_and_release_edges_are_both_preserved() {
        let mut timeline = InputTimeline::new(
            RationalTickRate::new(120, 1).unwrap(),
            InitialInputState::default(),
        );
        timeline
            .record_elapsed_ns(
                1,
                1,
                InputChange::Button {
                    code: 3,
                    down: true,
                },
            )
            .unwrap();
        timeline
            .record_elapsed_ns(
                2,
                2,
                InputChange::Button {
                    code: 3,
                    down: false,
                },
            )
            .unwrap();
        timeline.canonicalize().unwrap();

        let mut cursor = TraversalInputCursor::new(&profile(), &timeline).unwrap();
        let frame = cursor.advance_tick(0).unwrap();

        assert!(frame.was_pressed(3));
        assert!(frame.was_released(3));
        assert!(!frame.is_held(3));
        assert_eq!(
            frame
                .transitions
                .iter()
                .map(|event| event.sequence)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert!(frame.transitions[0].phase_numerator < frame.transitions[1].phase_numerator);
    }

    #[test]
    fn initial_state_is_present_before_any_new_event() {
        let mut timeline = InputTimeline::new(
            RationalTickRate::new(120, 1).unwrap(),
            InitialInputState {
                buttons_down: vec![3],
                axes: vec![InitialAxisValue {
                    code: 1,
                    value: 12_000,
                }],
            },
        );
        timeline.canonicalize().unwrap();

        let mut cursor = TraversalInputCursor::new(&profile(), &timeline).unwrap();
        let frame = cursor.advance_tick(0).unwrap();

        assert!(frame.is_held(3));
        assert!((frame.normalized_axis(1) - 12_000.0 / 32_767.0).abs() < 1e-6);
    }

    #[test]
    fn latest_axis_sample_wins_for_the_tick() {
        let mut timeline = InputTimeline::new(
            RationalTickRate::new(120, 1).unwrap(),
            InitialInputState::default(),
        );
        timeline
            .record_elapsed_ns(
                1,
                1,
                InputChange::Axis {
                    code: 1,
                    value: 100,
                },
            )
            .unwrap();
        timeline
            .record_elapsed_ns(
                2,
                2,
                InputChange::Axis {
                    code: 1,
                    value: 200,
                },
            )
            .unwrap();
        timeline.canonicalize().unwrap();

        let mut cursor = TraversalInputCursor::new(&profile(), &timeline).unwrap();
        assert_eq!(cursor.advance_tick(0).unwrap().axis(1), 200);
    }

    #[test]
    fn timeline_events_are_consumed_on_their_declared_tick() {
        let mut timeline = InputTimeline::new(
            RationalTickRate::new(120, 1).unwrap(),
            InitialInputState::default(),
        );
        timeline
            .record_elapsed_ns(
                9_000_000,
                1,
                InputChange::Button {
                    code: 3,
                    down: true,
                },
            )
            .unwrap();
        timeline.canonicalize().unwrap();

        let mut cursor = TraversalInputCursor::new(&profile(), &timeline).unwrap();
        assert!(!cursor.advance_tick(0).unwrap().is_held(3));
        let frame = cursor.advance_tick(1).unwrap();
        assert!(frame.was_pressed(3));
        assert!(frame.is_held(3));
    }

    #[test]
    fn cursor_rejects_skipped_or_repeated_ticks() {
        let timeline = InputTimeline::new(
            RationalTickRate::new(120, 1).unwrap(),
            InitialInputState::default(),
        );
        let mut cursor = TraversalInputCursor::new(&profile(), &timeline).unwrap();
        assert!(matches!(
            cursor.advance_tick(1),
            Err(TraversalInputError::UnexpectedTick {
                expected: 0,
                actual: 1
            })
        ));
        cursor.advance_tick(0).unwrap();
        assert!(matches!(
            cursor.advance_tick(0),
            Err(TraversalInputError::UnexpectedTick {
                expected: 1,
                actual: 0
            })
        ));
    }

    #[test]
    fn cursor_rejects_timebase_mismatch() {
        let timeline = InputTimeline::new(
            RationalTickRate::new(60, 1).unwrap(),
            InitialInputState::default(),
        );
        assert!(matches!(
            TraversalInputCursor::new(&profile(), &timeline),
            Err(TraversalInputError::TimebaseMismatch)
        ));
    }

    #[test]
    fn full_negative_axis_range_is_clamped() {
        let mut timeline = InputTimeline::new(
            RationalTickRate::new(120, 1).unwrap(),
            InitialInputState {
                buttons_down: Vec::new(),
                axes: vec![InitialAxisValue {
                    code: 1,
                    value: i16::MIN,
                }],
            },
        );
        timeline.canonicalize().unwrap();
        let mut cursor = TraversalInputCursor::new(&profile(), &timeline).unwrap();
        assert_eq!(cursor.advance_tick(0).unwrap().normalized_axis(1), -1.0);
    }
}
