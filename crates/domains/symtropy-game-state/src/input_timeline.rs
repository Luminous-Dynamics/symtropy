// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Portable, ordered input timelines for deterministic gameplay replay.
//!
//! Input timestamps are relative to a run-local monotonic origin. A rational
//! tick rate maps each nanosecond timestamp to an integer tick plus an exact
//! integer phase within that tick. This avoids accumulating rounded
//! nanosecond timestep drift at rates such as 120 Hz or 60000/1001 Hz.
//!
//! The timeline records input changes, not claims about who generated them.
//! Its digest provides content identity; it is not an authentication token or
//! proof of human authorship.

use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, error::Error, fmt};

use super::hash_bytes;

/// Nanoseconds in one second.
const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// Schema version for serialized input timelines.
pub const INPUT_TIMELINE_SCHEMA_VERSION: u32 = 1;

/// Reduced rational simulation frequency, expressed as ticks per second.
///
/// For example, 120 Hz is 120/1 and the NTSC-derived rate is 60000/1001.
/// Rates above one billion ticks per second are rejected because a
/// nanosecond-resolution capture clock cannot distinguish every tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RationalTickRate {
    numerator_hz: u32,
    denominator: u32,
}

impl RationalTickRate {
    /// Creates and reduces a positive rational tick rate.
    pub fn new(numerator_hz: u32, denominator: u32) -> Result<Self, InputTimelineError> {
        if numerator_hz == 0 || denominator == 0 {
            return Err(InputTimelineError::InvalidTickRate {
                numerator_hz,
                denominator,
            });
        }

        if u128::from(numerator_hz) > NANOS_PER_SECOND * u128::from(denominator) {
            return Err(InputTimelineError::TickRateExceedsTimestampResolution {
                numerator_hz,
                denominator,
            });
        }

        let divisor = gcd(numerator_hz, denominator);
        Ok(Self {
            numerator_hz: numerator_hz / divisor,
            denominator: denominator / divisor,
        })
    }

    /// Returns the reduced numerator.
    pub const fn numerator_hz(self) -> u32 {
        self.numerator_hz
    }

    /// Returns the reduced denominator.
    pub const fn denominator(self) -> u32 {
        self.denominator
    }

    /// Returns the exact phase denominator for nanosecond timestamps.
    ///
    /// The phase numerator returned by locate is always in the half-open
    /// interval [0, phase_denominator).
    pub fn phase_denominator(self) -> u64 {
        (NANOS_PER_SECOND * u128::from(self.denominator)) as u64
    }

    /// Maps elapsed nanoseconds to a tick and exact rational sub-tick phase.
    ///
    /// No floating-point arithmetic or rounded fixed timestep is used:
    ///
    /// scaled = elapsed_ns * numerator_hz
    /// tick = scaled / (1e9 * denominator)
    /// phase = scaled % (1e9 * denominator)
    pub fn locate(self, elapsed_ns: u64) -> Result<TickPhase, InputTimelineError> {
        self.validate()?;
        let period = NANOS_PER_SECOND * u128::from(self.denominator);
        let scaled = u128::from(elapsed_ns) * u128::from(self.numerator_hz);
        let tick = u64::try_from(scaled / period).map_err(|_| InputTimelineError::TickOverflow)?;
        let phase_numerator = (scaled % period) as u64;

        Ok(TickPhase {
            tick,
            phase_numerator,
            phase_denominator: period as u64,
        })
    }

    fn validate(self) -> Result<(), InputTimelineError> {
        let canonical = Self::new(self.numerator_hz, self.denominator)?;
        if canonical != self {
            return Err(InputTimelineError::NonCanonicalTickRate);
        }
        Ok(())
    }
}

/// Exact position within a rational simulation tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TickPhase {
    /// Zero-based simulation tick.
    pub tick: u64,
    /// Numerator of the phase within the tick.
    pub phase_numerator: u64,
    /// Denominator of the phase within the tick.
    pub phase_denominator: u64,
}

/// Authoritative fixed-step simulation clock for rational tick rates.
///
/// This is additive to the legacy `SimulationClock`, whose serialized
/// integer-nanosecond step remains unchanged. Use the same `RationalTickRate`
/// for input capture and simulation so input-to-tick assignment has one
/// declared timebase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RationalSimulationClock {
    tick: u64,
    tick_rate: RationalTickRate,
}

impl RationalSimulationClock {
    /// Creates a zeroed clock at a validated rational frequency.
    pub fn new(tick_rate: RationalTickRate) -> Result<Self, RationalClockError> {
        tick_rate
            .validate()
            .map_err(RationalClockError::InvalidRate)?;
        Ok(Self { tick: 0, tick_rate })
    }

    /// Returns the current authoritative simulation tick.
    pub const fn tick(self) -> u64 {
        self.tick
    }

    /// Returns the declared rational tick rate.
    pub const fn tick_rate(self) -> RationalTickRate {
        self.tick_rate
    }

    /// Advances exactly one simulation tick.
    pub fn advance(&mut self) -> Result<u64, RationalClockError> {
        self.advance_by(1)
    }

    /// Advances a bounded number of simulation ticks.
    pub fn advance_by(&mut self, ticks: u64) -> Result<u64, RationalClockError> {
        self.tick_rate
            .validate()
            .map_err(RationalClockError::InvalidRate)?;
        self.tick = self
            .tick
            .checked_add(ticks)
            .ok_or(RationalClockError::TickOverflow)?;
        Ok(self.tick)
    }

    /// Returns exact elapsed simulation time as a reduced rational nanosecond value.
    pub fn elapsed_time(self) -> Result<RationalSimulationTime, RationalClockError> {
        self.tick_rate
            .validate()
            .map_err(RationalClockError::InvalidRate)?;

        let numerator = u128::from(self.tick)
            .checked_mul(NANOS_PER_SECOND)
            .and_then(|value| value.checked_mul(u128::from(self.tick_rate.denominator())))
            .ok_or(RationalClockError::TimeOverflow)?;
        let denominator = u128::from(self.tick_rate.numerator_hz());
        let divisor = gcd_u128(numerator, denominator);

        Ok(RationalSimulationTime {
            nanoseconds_numerator: numerator / divisor,
            nanoseconds_denominator: (denominator / divisor) as u32,
        })
    }

    /// Returns the floor of elapsed simulation time in nanoseconds.
    ///
    /// This is suitable for diagnostics and display. Do not use the floored
    /// value to advance the simulation; retain the rational tick counter.
    pub fn elapsed_nanoseconds_floor(self) -> Result<u128, RationalClockError> {
        let time = self.elapsed_time()?;
        Ok(time.nanoseconds_numerator / u128::from(time.nanoseconds_denominator))
    }

    /// Validates the clock, including rates deserialized from untrusted data.
    pub fn verify(self) -> Result<(), RationalClockError> {
        self.tick_rate
            .validate()
            .map_err(RationalClockError::InvalidRate)
    }
}

/// Exact elapsed simulation time in reduced rational nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RationalSimulationTime {
    nanoseconds_numerator: u128,
    nanoseconds_denominator: u32,
}

impl RationalSimulationTime {
    /// Returns the reduced numerator of elapsed nanoseconds.
    pub const fn numerator(self) -> u128 {
        self.nanoseconds_numerator
    }

    /// Returns the positive denominator of elapsed nanoseconds.
    pub const fn denominator(self) -> u32 {
        self.nanoseconds_denominator
    }

    /// Returns the numerator of the fractional-nanosecond remainder.
    ///
    /// The represented sub-nanosecond remainder is this value divided by
    /// denominator() nanoseconds.
    pub fn fractional_nanosecond_numerator(self) -> u32 {
        (self.nanoseconds_numerator % u128::from(self.nanoseconds_denominator)) as u32
    }

    /// Returns elapsed nanoseconds rounded down.
    pub fn floor_nanoseconds(self) -> u128 {
        self.nanoseconds_numerator / u128::from(self.nanoseconds_denominator)
    }
}

/// Errors from the rational simulation clock.
#[derive(Debug)]
pub enum RationalClockError {
    /// The embedded tick rate is invalid or non-canonical.
    InvalidRate(InputTimelineError),
    /// The tick counter exceeded u64.
    TickOverflow,
    /// Exact elapsed time exceeded u128.
    TimeOverflow,
}

impl fmt::Display for RationalClockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRate(error) => {
                write!(formatter, "invalid rational simulation rate: {error}")
            }
            Self::TickOverflow => formatter.write_str("rational simulation tick overflow"),
            Self::TimeOverflow => formatter.write_str("rational simulation time overflow"),
        }
    }
}

impl Error for RationalClockError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidRate(error) => Some(error),
            _ => None,
        }
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

/// A button or analog-axis change captured from an input device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputChange {
    /// A button transition. Press and release edges are both preserved.
    Button {
        /// Stable game-defined button code.
        code: u16,
        /// true for down, false for up.
        down: bool,
    },
    /// A signed fixed-point analog-axis sample.
    Axis {
        /// Stable game-defined axis code.
        code: u16,
        /// Signed sample in the full i16 range.
        value: i16,
    },
}

/// One axis value in the input state at the beginning of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitialAxisValue {
    /// Stable game-defined axis code.
    pub code: u16,
    /// Signed fixed-point value.
    pub value: i16,
}

/// Input state already held at the run's initial boundary.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitialInputState {
    /// Button codes held when the run begins, sorted and unique.
    pub buttons_down: Vec<u16>,
    /// Initial axis values, sorted by code and unique.
    pub axes: Vec<InitialAxisValue>,
}

/// One timestamped input change assigned to an authoritative simulation tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedInputChange {
    /// Zero-based simulation tick.
    pub tick: u64,
    /// Exact phase numerator within the tick.
    pub phase_numerator: u64,
    /// Capture sequence number; unique across the complete timeline.
    ///
    /// This disambiguates multiple transitions with the same timestamp.
    pub sequence: u64,
    /// The state change to apply.
    pub change: InputChange,
}

/// Ordered, portable input history for a deterministic run.
///
/// Events are stored canonically by (tick, phase_numerator, sequence).
/// Empty ticks need no synthetic event: held button and axis state is carried
/// forward from the initial state and the recorded transitions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputTimeline {
    /// Serialized timeline schema.
    pub schema_version: u32,
    /// Exact rational simulation frequency.
    pub tick_rate: RationalTickRate,
    /// Input state before the first event.
    pub initial_state: InitialInputState,
    /// Canonically ordered state changes.
    pub events: Vec<TimedInputChange>,
}

impl InputTimeline {
    /// Creates an empty timeline with a declared tick rate and initial state.
    pub fn new(tick_rate: RationalTickRate, initial_state: InitialInputState) -> Self {
        Self {
            schema_version: INPUT_TIMELINE_SCHEMA_VERSION,
            tick_rate,
            initial_state,
            events: Vec::new(),
        }
    }

    /// Records a state change at elapsed nanoseconds from the run-local origin.
    ///
    /// Call canonicalize after collecting events from multiple input devices
    /// or queues. sequence must be unique for the entire run.
    pub fn record_elapsed_ns(
        &mut self,
        elapsed_ns: u64,
        sequence: u64,
        change: InputChange,
    ) -> Result<TickPhase, InputTimelineError> {
        let phase = self.tick_rate.locate(elapsed_ns)?;
        self.events.push(TimedInputChange {
            tick: phase.tick,
            phase_numerator: phase.phase_numerator,
            sequence,
            change,
        });
        Ok(phase)
    }

    /// Canonicalizes event and initial-state ordering, then validates the tape.
    pub fn canonicalize(&mut self) -> Result<(), InputTimelineError> {
        self.initial_state.buttons_down.sort_unstable();
        self.initial_state
            .axes
            .sort_unstable_by_key(|axis| axis.code);
        self.events
            .sort_unstable_by_key(|event| (event.tick, event.phase_numerator, event.sequence));
        self.verify()
    }

    /// Validates schema, canonical order, unique capture IDs and button edges.
    pub fn verify(&self) -> Result<(), InputTimelineError> {
        if self.schema_version != INPUT_TIMELINE_SCHEMA_VERSION {
            return Err(InputTimelineError::UnsupportedSchema(self.schema_version));
        }
        self.tick_rate.validate()?;

        if self
            .initial_state
            .buttons_down
            .windows(2)
            .any(|pair| pair[0] >= pair[1])
        {
            return Err(InputTimelineError::InvalidInitialButtons);
        }
        if self
            .initial_state
            .axes
            .windows(2)
            .any(|pair| pair[0].code >= pair[1].code)
        {
            return Err(InputTimelineError::InvalidInitialAxes);
        }

        let phase_denominator = self.tick_rate.phase_denominator();
        let mut sequences = BTreeSet::new();
        let mut held_buttons: BTreeSet<u16> =
            self.initial_state.buttons_down.iter().copied().collect();
        let mut previous_key = None;

        for event in &self.events {
            if event.phase_numerator >= phase_denominator {
                return Err(InputTimelineError::PhaseOutOfRange {
                    tick: event.tick,
                    phase_numerator: event.phase_numerator,
                    phase_denominator,
                });
            }

            let key = (event.tick, event.phase_numerator, event.sequence);
            if previous_key.is_some_and(|previous| key < previous) {
                return Err(InputTimelineError::NonCanonicalEventOrder);
            }
            previous_key = Some(key);

            if !sequences.insert(event.sequence) {
                return Err(InputTimelineError::DuplicateSequence(event.sequence));
            }

            match event.change {
                InputChange::Button { code, down: true } => {
                    if !held_buttons.insert(code) {
                        return Err(InputTimelineError::DuplicateButtonPress {
                            tick: event.tick,
                            code,
                        });
                    }
                }
                InputChange::Button { code, down: false } => {
                    if !held_buttons.remove(&code) {
                        return Err(InputTimelineError::ReleaseWithoutPress {
                            tick: event.tick,
                            code,
                        });
                    }
                }
                InputChange::Axis { .. } => {}
            }
        }

        Ok(())
    }

    /// Returns the canonical SHA-256 content digest after successful validation.
    ///
    /// This digest binds the serialized timeline contents. It does not prove
    /// input-device authenticity, human authorship or replay correctness.
    pub fn digest(&self) -> Result<String, InputTimelineError> {
        self.verify()?;
        let bytes = serde_json::to_vec(self).map_err(InputTimelineError::Serialization)?;
        Ok(hash_bytes(&bytes))
    }
}

/// Errors produced while constructing or verifying an input timeline.
#[derive(Debug)]
pub enum InputTimelineError {
    /// A zero or otherwise invalid rational tick rate was supplied.
    InvalidTickRate { numerator_hz: u32, denominator: u32 },
    /// The requested tick rate exceeds nanosecond capture resolution.
    TickRateExceedsTimestampResolution { numerator_hz: u32, denominator: u32 },
    /// A deserialized tick rate was not reduced to canonical form.
    NonCanonicalTickRate,
    /// A timestamp maps beyond the supported u64 tick index.
    TickOverflow,
    /// The serialized schema is newer or older than this implementation.
    UnsupportedSchema(u32),
    /// Initial held-button codes were not sorted and unique.
    InvalidInitialButtons,
    /// Initial axis codes were not sorted and unique.
    InvalidInitialAxes,
    /// Event phase is outside its tick.
    PhaseOutOfRange {
        tick: u64,
        phase_numerator: u64,
        phase_denominator: u64,
    },
    /// Events were not serialized in canonical time/sequence order.
    NonCanonicalEventOrder,
    /// A capture sequence number appeared more than once.
    DuplicateSequence(u64),
    /// A button was pressed while already held.
    DuplicateButtonPress { tick: u64, code: u16 },
    /// A button was released without an earlier down transition.
    ReleaseWithoutPress { tick: u64, code: u16 },
    /// Canonical serialization failed.
    Serialization(serde_json::Error),
}

impl fmt::Display for InputTimelineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTickRate {
                numerator_hz,
                denominator,
            } => write!(formatter, "invalid tick rate {numerator_hz}/{denominator}"),
            Self::TickRateExceedsTimestampResolution {
                numerator_hz,
                denominator,
            } => write!(
                formatter,
                "tick rate {numerator_hz}/{denominator} exceeds nanosecond timestamp resolution"
            ),
            Self::NonCanonicalTickRate => {
                formatter.write_str("tick rate is not in reduced canonical form")
            }
            Self::TickOverflow => formatter.write_str("input timestamp exceeds u64 tick range"),
            Self::UnsupportedSchema(version) => {
                write!(formatter, "unsupported input timeline schema {version}")
            }
            Self::InvalidInitialButtons => {
                formatter.write_str("initial button codes must be sorted and unique")
            }
            Self::InvalidInitialAxes => {
                formatter.write_str("initial axis codes must be sorted and unique")
            }
            Self::PhaseOutOfRange {
                tick,
                phase_numerator,
                phase_denominator,
            } => write!(
                formatter,
                "tick {tick} phase {phase_numerator}/{phase_denominator} is outside the tick"
            ),
            Self::NonCanonicalEventOrder => {
                formatter.write_str("input events are not in canonical tick/phase/sequence order")
            }
            Self::DuplicateSequence(sequence) => {
                write!(formatter, "duplicate input capture sequence {sequence}")
            }
            Self::DuplicateButtonPress { tick, code } => {
                write!(
                    formatter,
                    "button {code} pressed twice without release at tick {tick}"
                )
            }
            Self::ReleaseWithoutPress { tick, code } => {
                write!(formatter, "button {code} released while up at tick {tick}")
            }
            Self::Serialization(error) => {
                write!(formatter, "input timeline serialization failed: {error}")
            }
        }
    }
}

impl Error for InputTimelineError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Serialization(error) => Some(error),
            _ => None,
        }
    }
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timeline() -> InputTimeline {
        InputTimeline::new(
            RationalTickRate::new(120, 1).expect("valid 120 Hz rate"),
            InitialInputState::default(),
        )
    }

    #[test]
    fn rational_clock_preserves_fractional_120_hz_tick_duration() {
        let rate = RationalTickRate::new(120, 1).expect("valid rate");
        let mut clock = RationalSimulationClock::new(rate).expect("clock");
        clock.advance().expect("one tick");

        let elapsed = clock.elapsed_time().expect("exact time");
        assert_eq!(elapsed.numerator(), 25_000_000);
        assert_eq!(elapsed.denominator(), 3);
        assert_eq!(elapsed.floor_nanoseconds(), 8_333_333);
        assert_eq!(elapsed.fractional_nanosecond_numerator(), 1);
    }

    #[test]
    fn rational_clock_reaches_one_second_at_120_ticks() {
        let rate = RationalTickRate::new(120, 1).expect("valid rate");
        let mut clock = RationalSimulationClock::new(rate).expect("clock");
        clock.advance_by(120).expect("120 ticks");

        let elapsed = clock.elapsed_time().expect("exact time");
        assert_eq!(elapsed.numerator(), 1_000_000_000);
        assert_eq!(elapsed.denominator(), 1);
    }

    #[test]
    fn rational_clock_reaches_exact_1001_seconds_at_60000_over_1001_ticks() {
        let rate = RationalTickRate::new(60_000, 1_001).expect("valid rate");
        let mut clock = RationalSimulationClock::new(rate).expect("clock");
        clock.advance_by(60_000).expect("60,000 ticks");

        let elapsed = clock.elapsed_time().expect("exact time");
        assert_eq!(elapsed.numerator(), 1_001_000_000_000);
        assert_eq!(elapsed.denominator(), 1);
    }

    #[test]
    fn rational_clock_and_input_timeline_share_tick_boundaries() {
        let rate = RationalTickRate::new(60_000, 1_001).expect("valid rate");
        let mut clock = RationalSimulationClock::new(rate).expect("clock");
        clock.advance_by(60_000).expect("60,000 ticks");

        let elapsed = clock.elapsed_time().expect("exact time");
        let phase = rate
            .locate(elapsed.floor_nanoseconds() as u64)
            .expect("map exact integral boundary");
        assert_eq!(phase.tick, clock.tick());
        assert_eq!(phase.phase_numerator, 0);
    }

    #[test]
    fn rational_clock_rejects_tick_overflow() {
        let rate = RationalTickRate::new(120, 1).expect("valid rate");
        let mut clock = RationalSimulationClock::new(rate).expect("clock");
        clock.tick = u64::MAX;
        assert!(matches!(
            clock.advance(),
            Err(RationalClockError::TickOverflow)
        ));
    }

    #[test]
    fn rational_clock_rejects_noncanonical_deserialized_rate() {
        let serialized = r#"{"tick":0,"tick_rate":{"numerator_hz":240,"denominator":2}}"#;
        let clock: RationalSimulationClock =
            serde_json::from_str(serialized).expect("deserialize clock");
        assert!(matches!(
            clock.verify(),
            Err(RationalClockError::InvalidRate(
                InputTimelineError::NonCanonicalTickRate
            ))
        ));
    }

    #[test]
    fn input_timeline_json_round_trip_preserves_canonical_digest() {
        let mut tape = timeline();
        tape.record_elapsed_ns(
            1_000,
            1,
            InputChange::Button {
                code: 9,
                down: true,
            },
        )
        .expect("press");
        tape.record_elapsed_ns(
            2_000,
            2,
            InputChange::Axis {
                code: 0,
                value: i16::MIN,
            },
        )
        .expect("axis sample");
        tape.canonicalize().expect("canonicalize");

        let digest_before = tape.digest().expect("digest before serialization");
        let encoded = serde_json::to_vec(&tape).expect("serialize timeline");
        let decoded: InputTimeline =
            serde_json::from_slice(&encoded).expect("deserialize timeline");

        decoded.verify().expect("decoded timeline verifies");
        assert_eq!(
            decoded.digest().expect("digest after serialization"),
            digest_before
        );
    }

    #[test]
    fn rational_clock_json_round_trip_preserves_exact_time() {
        let rate = RationalTickRate::new(60_000, 1_001).expect("valid rate");
        let mut clock = RationalSimulationClock::new(rate).expect("clock");
        clock.advance_by(60_000).expect("advance");

        let expected = clock.elapsed_time().expect("exact elapsed time");
        let encoded = serde_json::to_vec(&clock).expect("serialize rational clock");
        let decoded: RationalSimulationClock =
            serde_json::from_slice(&encoded).expect("deserialize rational clock");

        decoded.verify().expect("decoded clock verifies");
        assert_eq!(decoded.tick(), clock.tick());
        assert_eq!(decoded.tick_rate(), rate);
        assert_eq!(decoded.elapsed_time().expect("decoded elapsed"), expected);
    }

    #[test]
    fn rational_120_hz_boundary_does_not_accumulate_nanosecond_rounding() {
        let rate = RationalTickRate::new(120, 1).expect("valid rate");
        let before = rate.locate(8_333_333).expect("timestamp before boundary");
        let after = rate.locate(8_333_334).expect("timestamp after boundary");
        let one_second = rate.locate(1_000_000_000).expect("one second");

        assert_eq!(before.tick, 0);
        assert_eq!(after.tick, 1);
        assert_eq!(after.phase_numerator, 80);
        assert_eq!(one_second.tick, 120);
        assert_eq!(one_second.phase_numerator, 0);
    }

    #[test]
    fn rational_60000_over_1001_rate_has_exact_long_horizon_boundary() {
        let rate = RationalTickRate::new(60_000, 1_001).expect("valid NTSC rate");
        let after_1001_seconds = rate
            .locate(1_001_000_000_000)
            .expect("representable timestamp");

        assert_eq!(after_1001_seconds.tick, 60_000);
        assert_eq!(after_1001_seconds.phase_numerator, 0);
    }

    #[test]
    fn short_press_release_press_edges_in_one_tick_are_preserved() {
        let mut tape = timeline();
        tape.record_elapsed_ns(
            1_000,
            10,
            InputChange::Button {
                code: 7,
                down: true,
            },
        )
        .expect("press");
        tape.record_elapsed_ns(
            1_001,
            11,
            InputChange::Button {
                code: 7,
                down: false,
            },
        )
        .expect("release");
        tape.record_elapsed_ns(
            1_002,
            12,
            InputChange::Button {
                code: 7,
                down: true,
            },
        )
        .expect("second press");
        tape.canonicalize().expect("valid ordered edges");

        assert_eq!(tape.events.len(), 3);
        assert_eq!(tape.events[0].tick, tape.events[1].tick);
        assert_eq!(tape.events[1].tick, tape.events[2].tick);
        assert!(matches!(
            tape.events[0].change,
            InputChange::Button { down: true, .. }
        ));
        assert!(matches!(
            tape.events[1].change,
            InputChange::Button { down: false, .. }
        ));
        assert!(matches!(
            tape.events[2].change,
            InputChange::Button { down: true, .. }
        ));
    }

    #[test]
    fn canonicalization_is_independent_of_device_queue_arrival_order() {
        let mut first = timeline();
        first
            .record_elapsed_ns(2_000, 2, InputChange::Axis { code: 1, value: 90 })
            .expect("later sample");
        first
            .record_elapsed_ns(
                1_000,
                1,
                InputChange::Button {
                    code: 3,
                    down: true,
                },
            )
            .expect("earlier edge");
        first.canonicalize().expect("canonicalize first");

        let mut second = timeline();
        second
            .record_elapsed_ns(
                1_000,
                1,
                InputChange::Button {
                    code: 3,
                    down: true,
                },
            )
            .expect("earlier edge");
        second
            .record_elapsed_ns(2_000, 2, InputChange::Axis { code: 1, value: 90 })
            .expect("later sample");
        second.canonicalize().expect("canonicalize second");

        assert_eq!(
            first.digest().expect("first digest"),
            second.digest().expect("second digest")
        );
    }

    #[test]
    fn equal_timestamp_edges_use_capture_sequence_as_tie_breaker() {
        let mut tape = timeline();
        tape.record_elapsed_ns(
            5_000,
            30,
            InputChange::Button {
                code: 4,
                down: true,
            },
        )
        .expect("press");
        tape.record_elapsed_ns(
            5_000,
            31,
            InputChange::Button {
                code: 4,
                down: false,
            },
        )
        .expect("release");
        tape.canonicalize().expect("canonicalize");

        assert_eq!(tape.events[0].sequence, 30);
        assert_eq!(tape.events[1].sequence, 31);
    }

    #[test]
    fn duplicate_capture_sequence_is_rejected() {
        let mut tape = timeline();
        tape.record_elapsed_ns(1_000, 5, InputChange::Axis { code: 0, value: 1 })
            .expect("first");
        tape.record_elapsed_ns(2_000, 5, InputChange::Axis { code: 0, value: 2 })
            .expect("second");
        tape.canonicalize()
            .expect_err("duplicate sequence must fail");
    }

    #[test]
    fn duplicate_button_down_is_rejected() {
        let mut tape = timeline();
        tape.record_elapsed_ns(
            1_000,
            1,
            InputChange::Button {
                code: 2,
                down: true,
            },
        )
        .expect("first press");
        tape.record_elapsed_ns(
            2_000,
            2,
            InputChange::Button {
                code: 2,
                down: true,
            },
        )
        .expect("second press");
        assert!(matches!(
            tape.canonicalize(),
            Err(InputTimelineError::DuplicateButtonPress { .. })
        ));
    }

    #[test]
    fn release_without_prior_press_is_rejected() {
        let mut tape = timeline();
        tape.record_elapsed_ns(
            1_000,
            1,
            InputChange::Button {
                code: 2,
                down: false,
            },
        )
        .expect("release");
        assert!(matches!(
            tape.canonicalize(),
            Err(InputTimelineError::ReleaseWithoutPress { .. })
        ));
    }

    #[test]
    fn initial_held_button_can_be_released() {
        let mut tape = InputTimeline::new(
            RationalTickRate::new(120, 1).expect("valid rate"),
            InitialInputState {
                buttons_down: vec![2],
                axes: vec![InitialAxisValue { code: 0, value: 10 }],
            },
        );
        tape.record_elapsed_ns(
            1_000,
            1,
            InputChange::Button {
                code: 2,
                down: false,
            },
        )
        .expect("release initial state");
        tape.canonicalize().expect("valid initial release");
    }

    #[test]
    fn invalid_initial_duplicate_button_is_rejected() {
        let tape = InputTimeline::new(
            RationalTickRate::new(120, 1).expect("valid rate"),
            InitialInputState {
                buttons_down: vec![3, 3],
                axes: Vec::new(),
            },
        );
        assert!(matches!(
            tape.verify(),
            Err(InputTimelineError::InvalidInitialButtons)
        ));
    }

    #[test]
    fn invalid_initial_duplicate_axis_is_rejected() {
        let tape = InputTimeline::new(
            RationalTickRate::new(120, 1).expect("valid rate"),
            InitialInputState {
                buttons_down: Vec::new(),
                axes: vec![
                    InitialAxisValue { code: 1, value: 0 },
                    InitialAxisValue { code: 1, value: 5 },
                ],
            },
        );
        assert!(matches!(
            tape.verify(),
            Err(InputTimelineError::InvalidInitialAxes)
        ));
    }

    #[test]
    fn axis_full_range_is_preserved() {
        let mut tape = timeline();
        tape.record_elapsed_ns(
            1_000,
            1,
            InputChange::Axis {
                code: 2,
                value: i16::MIN,
            },
        )
        .expect("minimum sample");
        tape.record_elapsed_ns(
            2_000,
            2,
            InputChange::Axis {
                code: 2,
                value: i16::MAX,
            },
        )
        .expect("maximum sample");
        tape.canonicalize().expect("valid axis samples");

        assert!(matches!(
            tape.events[0].change,
            InputChange::Axis {
                value: i16::MIN,
                ..
            }
        ));
        assert!(matches!(
            tape.events[1].change,
            InputChange::Axis {
                value: i16::MAX,
                ..
            }
        ));
    }

    #[test]
    fn invalid_zero_rate_is_rejected() {
        assert!(matches!(
            RationalTickRate::new(0, 1),
            Err(InputTimelineError::InvalidTickRate { .. })
        ));
        assert!(matches!(
            RationalTickRate::new(60, 0),
            Err(InputTimelineError::InvalidTickRate { .. })
        ));
    }

    #[test]
    fn rate_above_nanosecond_resolution_is_rejected() {
        assert!(matches!(
            RationalTickRate::new(1_000_000_001, 1),
            Err(InputTimelineError::TickRateExceedsTimestampResolution { .. })
        ));
    }

    #[test]
    fn equivalent_tick_rates_reduce_to_one_canonical_profile() {
        let a = RationalTickRate::new(120, 1).expect("120/1");
        let b = RationalTickRate::new(240, 2).expect("240/2");
        assert_eq!(a, b);
    }

    #[test]
    fn uncanonicalized_timeline_cannot_be_hashed() {
        let mut tape = timeline();
        tape.record_elapsed_ns(2_000, 2, InputChange::Axis { code: 1, value: 1 })
            .expect("later");
        tape.record_elapsed_ns(1_000, 1, InputChange::Axis { code: 0, value: 1 })
            .expect("earlier");
        assert!(matches!(
            tape.digest(),
            Err(InputTimelineError::NonCanonicalEventOrder)
        ));
    }

    #[test]
    fn digest_changes_when_an_input_value_changes() {
        let mut first = timeline();
        first
            .record_elapsed_ns(1_000, 1, InputChange::Axis { code: 0, value: 10 })
            .expect("sample");
        first.canonicalize().expect("canonicalize");

        let mut second = timeline();
        second
            .record_elapsed_ns(1_000, 1, InputChange::Axis { code: 0, value: 11 })
            .expect("sample");
        second.canonicalize().expect("canonicalize");

        assert_ne!(
            first.digest().expect("first"),
            second.digest().expect("second")
        );
    }
}
