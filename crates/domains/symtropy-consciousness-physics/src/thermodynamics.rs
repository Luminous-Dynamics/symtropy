// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
// Commercial licensing: see COMMERCIAL_LICENSE.md at repository root
//! Model-level energy bookkeeping and reference thermodynamic calculations.
//!
//! The ledger records selected simulation channels. It is not a complete
//! system-boundary energy inventory and cannot by itself establish first-law
//! closure, entropy production, or empirical thermodynamic validity.
//!
//! Landauer's k_B T ln(2) expression is a lower bound associated with
//! logically irreversible bit erasure under its thermodynamic assumptions.
//! It is not a universal energy floor for arbitrary computation, movement,
//! or modelled energy consumption.

/// Exact SI Boltzmann constant, in joules per kelvin.
pub const BOLTZMANN_CONSTANT_J_PER_K: f64 = 1.380_649e-23;

/// Landauer bit-erasure reference at 310 K: k_B * T * ln(2).
pub const LANDAUER_BOUND_310K: f64 = 2.966_678_181_248_014_7e-21;

/// Error in a temperature-aware Landauer bit-erasure calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandauerInputError {
    InvalidEnergy,
    InvalidBitCount,
    InvalidTemperature,
    NonFiniteResult,
}

impl core::fmt::Display for LandauerInputError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::InvalidEnergy => "energy must be finite and non-negative",
            Self::InvalidBitCount => "erased bit count must be finite and non-negative",
            Self::InvalidTemperature => "temperature must be finite and positive",
            Self::NonFiniteResult => "Landauer reference calculation produced a non-finite result",
        };
        f.write_str(message)
    }
}

impl std::error::Error for LandauerInputError {}

/// Calculate k_B * T * ln(2) per logically erased bit.
///
/// This is a reference lower bound for logically irreversible bit erasure,
/// not a generic minimum energy for processing or computation.
pub fn landauer_erasure_floor_joules(
    bits_erased: f64,
    temperature_k: f64,
) -> Result<f64, LandauerInputError> {
    if !bits_erased.is_finite() || bits_erased < 0.0 {
        return Err(LandauerInputError::InvalidBitCount);
    }
    if !temperature_k.is_finite() || temperature_k <= 0.0 {
        return Err(LandauerInputError::InvalidTemperature);
    }
    let floor = BOLTZMANN_CONSTANT_J_PER_K * temperature_k * core::f64::consts::LN_2 * bits_erased;
    if floor.is_finite() {
        Ok(floor)
    } else {
        Err(LandauerInputError::NonFiniteResult)
    }
}

/// Body (baseline) temperature for consciousness clarity calculations.
/// At or below this temperature, no penalty applies.
pub const BODY_TEMPERATURE_K: f64 = 310.0;

/// Sigmoid midpoint for temperature-consciousness coupling.
/// Penalty reaches 0.55 at this temperature (halfway between baseline and max reduction).
pub const TEMP_SIGMOID_MIDPOINT_K: f64 = 360.0;

/// Sigmoid steepness for temperature-consciousness coupling.
/// At 0.1/K the transition spans ~100K (310K → 410K).
pub const TEMP_SIGMOID_STEEPNESS: f64 = 0.1;

/// Minimum consciousness clarity under extreme heat (asymptotic floor).
pub const TEMP_CLARITY_FLOOR: f64 = 0.1;

/// Smooth temperature-to-consciousness clarity penalty.
///
/// Returns a multiplier in [TEMP_CLARITY_FLOOR, 1.0]:
/// - At body temperature (310K): ≈ 0.994 (essentially no penalty)
/// - At midpoint (360K): 0.55 (half capacity)
/// - At fever peak (410K+): ≈ 0.106 (near floor)
///
/// Uses a logistic sigmoid centred at TEMP_SIGMOID_MIDPOINT_K so the
/// penalty is **continuous and differentiable** — no binary step at any
/// temperature, which previously caused a Dirac-like jump at 311K.
///
/// Formula: `FLOOR + (1 - FLOOR) / (1 + exp(k * (T - T_mid)))`
///
/// # References
/// - Somjen et al. (2001) — cortical activity suppressed above 42°C
/// - Kiyatkin (2010) — brain temperature and neural activity review
#[inline]
pub fn smooth_temperature_penalty(temperature_k: f64) -> f64 {
    let exponent = TEMP_SIGMOID_STEEPNESS * (temperature_k - TEMP_SIGMOID_MIDPOINT_K);
    let sigmoid = 1.0 / (1.0 + exponent.exp());
    (TEMP_CLARITY_FLOOR + (1.0 - TEMP_CLARITY_FLOOR) * sigmoid).clamp(TEMP_CLARITY_FLOOR, 1.0)
}

/// Model-scale reference parameter set to 16.6 times the 310 K Landauer
/// bit-erasure reference. This is not a measured cortical synaptic energy or
/// a universal energy-per-cognitive-operation constant.
pub const ENERGY_PER_COGNITIVE_OP: f64 = LANDAUER_BOUND_310K * 16.6;

/// Tunable model parameters for reserve depletion and regeneration.
///
/// These values define simulation behavior and scenario calibration. They are
/// not measured thermodynamic constants or universal physical parameters.
#[derive(Debug, Clone)]
pub struct ThermodynamicConstants {
    /// Starting Joules for a new entity.
    pub initial_energy: f64,
    /// Maximum energy an entity can hold.
    pub max_energy: f64,
    /// Joules per physics-unit of displacement (walking).
    /// At WALK_SPEED=100 u/s, 64Hz: ~0.0078 J/tick for movement.
    pub movement_cost_per_unit: f64,
    /// Sprint cost multiplier (applied on top of movement_cost_per_unit).
    pub sprint_cost_multiplier: f64,
    /// Modelled reserve cost per tick when the configured Φ threshold is met.
    /// Higher Φ costs more: actual = base * (1.0 + phi * 0.5).
    pub consciousness_maintenance_per_tick: f64,
    /// Fraction of collision impulse magnitude drained as energy.
    pub collision_energy_drain: f64,
    /// Joules per tick gained when harmony resonance > 0.5 with a nearby agent.
    pub harmony_resonance_regen_rate: f64,
    /// Joules per tick gained when standing in an energy well.
    pub energy_well_regen_rate: f64,
    /// Slow background regeneration (too slow alone).
    pub ambient_regen_rate: f64,
    /// Harmony resonance threshold to rescue a collapsed entity.
    pub collapse_recovery_harmony_threshold: f64,
    /// Range within which harmony resonance transfers energy.
    pub harmony_range: f64,
}

impl ThermodynamicConstants {
    /// Example parameter set for scarcity-driven simulation experiments.
    /// Survival and cooperation outcomes must be re-evaluated for each scenario.
    pub fn research() -> Self {
        Self {
            initial_energy: 200.0,
            max_energy: 200.0,
            movement_cost_per_unit: 0.008,
            sprint_cost_multiplier: 2.5,
            consciousness_maintenance_per_tick: 0.20,
            collision_energy_drain: 0.05,
            harmony_resonance_regen_rate: 0.06,
            energy_well_regen_rate: 0.12,
            ambient_regen_rate: 0.005,
            collapse_recovery_harmony_threshold: 0.5,
            harmony_range: 40.0,
        }
    }
}

impl Default for ThermodynamicConstants {
    fn default() -> Self {
        Self {
            initial_energy: 1000.0,
            max_energy: 1000.0,
            movement_cost_per_unit: 0.005,
            sprint_cost_multiplier: 2.5,
            consciousness_maintenance_per_tick: 0.08,
            collision_energy_drain: 0.05,
            harmony_resonance_regen_rate: 0.15,
            energy_well_regen_rate: 0.25,
            ambient_regen_rate: 0.02,
            collapse_recovery_harmony_threshold: 0.5,
            harmony_range: 50.0,
        }
    }
}

/// Legacy model telemetry for selected action-cost and signed dissipation channels.
///
/// In the current coupling path, energy_in accumulates recorded action costs,
/// while energy_out accumulates signed dissipation/transfer values (negative
/// values are used for some model inflows). These fields are not a complete
/// first-law system boundary.
#[derive(Debug, Clone)]
pub struct ThermodynamicLedger {
    /// Total energy input this tick (forces applied, work done).
    pub energy_in: f64,
    /// Total energy output this tick (dissipated as heat via damping/friction).
    pub energy_out: f64,
    /// Phi-weighted energy integral: Σ(energy_i × phi_i) across all entities.
    /// Used to compute Joules-per-Phi.
    pub phi_energy_integral: f64,
    /// Total Phi change this tick: Σ|Δphi_i|.
    pub phi_change_total: f64,
    /// Cumulative energy consumed across all ticks.
    pub lifetime_energy: f64,
    /// Cumulative absolute mismatch between the recorded channels.
    pub lifetime_error: f64,
    /// Cumulative normalization scale for the recorded channel mismatch.
    pub lifetime_scale_energy: f64,
    /// Whether a legacy recording method rejected an invalid input this tick.
    pub invalid_input_seen: bool,
    /// Number of ticks processed.
    pub tick_count: u64,
}

impl ThermodynamicLedger {
    pub fn new() -> Self {
        Self {
            energy_in: 0.0,
            energy_out: 0.0,
            phi_energy_integral: 0.0,
            phi_change_total: 0.0,
            lifetime_energy: 0.0,
            lifetime_error: 0.0,
            lifetime_scale_energy: 0.0,
            invalid_input_seen: false,
            tick_count: 0,
        }
    }

    /// Fallibly record a non-negative action cost and Phi in [0, 1].
    pub fn try_record_action(
        &mut self,
        energy_cost: f64,
        phi: f64,
    ) -> Result<(), LedgerInputError> {
        if !self.inputs_valid() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::InvalidState);
        }
        if !energy_cost.is_finite() || energy_cost < 0.0 {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::InvalidEnergy);
        }
        if !phi.is_finite() || !(0.0..=1.0).contains(&phi) {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::InvalidPhi);
        }
        let next_energy = self.energy_in + energy_cost;
        let next_phi_integral = self.phi_energy_integral + energy_cost * phi;
        if !next_energy.is_finite() || !next_phi_integral.is_finite() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::NonFiniteAccumulation);
        }
        self.energy_in = next_energy;
        self.phi_energy_integral = next_phi_integral;
        Ok(())
    }

    /// Compatibility wrapper. Invalid inputs are rejected and mark this tick
    /// unsuitable for promotion; use try_record_action for the specific error.
    pub fn record_action(&mut self, energy_cost: f64, phi: f64) {
        if self.try_record_action(energy_cost, phi).is_err() {
            self.invalid_input_seen = true;
        }
    }

    /// Fallibly record a signed dissipation/transfer channel value.
    ///
    /// Negative values are retained for compatibility with existing coupling
    /// paths that encode modelled regeneration as a negative outflow.
    pub fn try_record_dissipation(&mut self, energy: f64) -> Result<(), LedgerInputError> {
        if !self.inputs_valid() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::InvalidState);
        }
        if !energy.is_finite() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::InvalidEnergy);
        }
        let next_energy = self.energy_out + energy;
        if !next_energy.is_finite() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::NonFiniteAccumulation);
        }
        self.energy_out = next_energy;
        Ok(())
    }

    /// Compatibility wrapper; invalid values are rejected and mark this tick.
    pub fn record_dissipation(&mut self, energy: f64) {
        if self.try_record_dissipation(energy).is_err() {
            self.invalid_input_seen = true;
        }
    }

    /// Fallibly record a finite change in model Phi.
    pub fn try_record_phi_change(&mut self, delta_phi: f64) -> Result<(), LedgerInputError> {
        if !self.inputs_valid() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::InvalidState);
        }
        if !delta_phi.is_finite() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::InvalidPhi);
        }
        let next_total = self.phi_change_total + delta_phi.abs();
        if !next_total.is_finite() {
            self.invalid_input_seen = true;
            return Err(LedgerInputError::NonFiniteAccumulation);
        }
        self.phi_change_total = next_total;
        Ok(())
    }

    /// Compatibility wrapper; invalid values are rejected and mark this tick.
    pub fn record_phi_change(&mut self, delta_phi: f64) {
        if self.try_record_phi_change(delta_phi).is_err() {
            self.invalid_input_seen = true;
        }
    }
    /// Mark the current tick invalid when a containing subsystem rejects an input.
    pub(crate) fn mark_invalid_input(&mut self) {
        self.invalid_input_seen = true;
    }

    /// Whether every public accumulator remains finite and within its
    /// declared sign constraints, and no rejected input has been observed.
    pub fn inputs_valid(&self) -> bool {
        !self.invalid_input_seen
            && self.energy_in.is_finite()
            && self.energy_in >= 0.0
            && self.energy_out.is_finite()
            && self.phi_energy_integral.is_finite()
            && self.phi_energy_integral >= 0.0
            && self.phi_change_total.is_finite()
            && self.phi_change_total >= 0.0
            && self.lifetime_energy.is_finite()
            && self.lifetime_energy >= 0.0
            && self.lifetime_error.is_finite()
            && self.lifetime_error >= 0.0
            && self.lifetime_scale_energy.is_finite()
            && self.lifetime_scale_energy >= 0.0
            && self.joules_per_phi().is_none_or(f64::is_finite)
    }

    /// Finalize the selected model channels and report their normalized mismatch.
    ///
    /// The ratio is |in - out| / (|in| + |out|). It is model-accounting
    /// telemetry, not a first-law conservation audit. A physical audit requires
    /// a complete declared system boundary and all work/heat/storage terms.
    pub fn tick_balance(&mut self) -> TickBalance {
        let balance = self.energy_in - self.energy_out;
        let error = balance.abs();
        let scale = self.energy_in.abs() + self.energy_out.abs();
        let channel_imbalance = if scale > 1e-15 { error / scale } else { 0.0 };
        let mut inputs_valid = self.inputs_valid()
            && balance.is_finite()
            && scale.is_finite()
            && channel_imbalance.is_finite();

        let lifetime_energy = self.lifetime_energy + self.energy_in;
        let lifetime_error = self.lifetime_error + error;
        let lifetime_scale_energy = self.lifetime_scale_energy + scale;
        if lifetime_energy.is_finite()
            && lifetime_error.is_finite()
            && lifetime_scale_energy.is_finite()
        {
            self.lifetime_energy = lifetime_energy;
            self.lifetime_error = lifetime_error;
            self.lifetime_scale_energy = lifetime_scale_energy;
        } else {
            inputs_valid = false;
        }
        if let Some(next_tick_count) = self.tick_count.checked_add(1) {
            self.tick_count = next_tick_count;
        } else {
            inputs_valid = false;
        }

        let joules_per_phi = self.joules_per_phi();
        if joules_per_phi.is_some_and(|value| !value.is_finite()) {
            inputs_valid = false;
        }

        let result = TickBalance {
            energy_in: self.energy_in,
            energy_out: self.energy_out,
            balance,
            conservation_error: channel_imbalance,
            channel_imbalance,
            inputs_valid,
            joules_per_phi,
        };

        self.energy_in = 0.0;
        self.energy_out = 0.0;
        self.phi_energy_integral = 0.0;
        self.phi_change_total = 0.0;
        self.invalid_input_seen = false;

        result
    }

    /// Energy-weighted model Phi-change diagnostic (legacy API name retained).
    ///
    /// This is path- and parameter-dependent model telemetry, not a physical
    /// energy cost of consciousness. Returns None if no Phi change this tick.
    pub fn joules_per_phi(&self) -> Option<f64> {
        if self.phi_change_total < 1e-15 {
            return None;
        }
        Some(self.phi_energy_integral / self.phi_change_total)
    }

    /// Fixed-310 K bit-erasure reference for compatibility with older callers.
    ///
    /// bits_erased must describe logically irreversible erasure; this is not
    /// a generic minimum energy for information processing.
    pub fn landauer_floor(bits_erased: f64) -> f64 {
        LANDAUER_BOUND_310K * bits_erased
    }

    /// Legacy fixed-310 K comparison that applies only to bit erasure.
    pub fn above_landauer_floor(energy: f64, bits_erased: f64) -> bool {
        energy >= Self::landauer_floor(bits_erased)
    }

    /// Temperature-aware comparison for logically irreversible bit erasure.
    pub fn erasure_energy_meets_landauer_bound(
        energy_j: f64,
        bits_erased: f64,
        temperature_k: f64,
    ) -> Result<bool, LandauerInputError> {
        if !energy_j.is_finite() || energy_j < 0.0 {
            return Err(LandauerInputError::InvalidEnergy);
        }
        let floor = landauer_erasure_floor_joules(bits_erased, temperature_k)?;
        Ok(energy_j >= floor)
    }

    /// Lifetime normalized mismatch across the recorded model channels.
    pub fn lifetime_error_rate(&self) -> f64 {
        if self.lifetime_scale_energy < 1e-15 {
            return 0.0;
        }
        self.lifetime_error / self.lifetime_scale_energy
    }
}

impl Default for ThermodynamicLedger {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of one tick of the legacy model-accounting channels.
#[derive(Debug, Clone)]
pub struct TickBalance {
    /// Recorded action costs; retained under the legacy field name.
    pub energy_in: f64,
    /// Signed dissipation/transfer channel; negative values represent model inflows.
    pub energy_out: f64,
    /// Signed difference between the two recorded model channels.
    pub balance: f64,
    /// Legacy field name for normalized channel mismatch; not a physical conservation error.
    pub conservation_error: f64,
    /// Explicit name for the normalized model-channel mismatch.
    pub channel_imbalance: f64,
    /// False when invalid input or non-finite accumulation occurred in this tick.
    pub inputs_valid: bool,
    /// Joules per unit model Phi change (None if no Phi change).
    pub joules_per_phi: Option<f64>,
}

/// Errors returned by fallible model-ledger recording methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerInputError {
    InvalidEnergy,
    InvalidPhi,
    InvalidState,
    NonFiniteAccumulation,
}

impl core::fmt::Display for LedgerInputError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::InvalidEnergy => "energy input must be finite and action costs non-negative",
            Self::InvalidPhi => {
                "Phi values and changes must be finite; action Phi must lie in [0, 1]"
            }
            Self::InvalidState => "ledger input rejected until the current tick is finalized",
            Self::NonFiniteAccumulation => "ledger accumulation produced a non-finite value",
        };
        f.write_str(message)
    }
}

impl std::error::Error for LedgerInputError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_ledger_zero_error() {
        let mut ledger = ThermodynamicLedger::new();
        let balance = ledger.tick_balance();
        assert_eq!(balance.conservation_error, 0.0);
    }

    #[test]
    fn balanced_energy_zero_error() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_action(100.0, 0.5);
        ledger.record_dissipation(100.0);
        let balance = ledger.tick_balance();
        assert!(
            balance.conservation_error < 1e-10,
            "error = {}",
            balance.conservation_error
        );
    }

    #[test]
    fn unbalanced_energy_nonzero_error() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_action(100.0, 0.5);
        ledger.record_dissipation(80.0); // 20 J channel difference
        let balance = ledger.tick_balance();
        assert!(
            (balance.conservation_error - (1.0 / 9.0)).abs() < 1e-10,
            "error = {}",
            balance.conservation_error
        );
    }

    #[test]
    fn joules_per_phi() {
        let mut ledger = ThermodynamicLedger::new();
        // Entity with phi=0.8 consumes 100J
        ledger.record_action(100.0, 0.8);
        ledger.record_phi_change(0.2); // Phi changed by 0.2
        let j_per_phi = ledger.joules_per_phi().unwrap();
        // phi_energy_integral = 100 * 0.8 = 80
        // joules_per_phi = 80 / 0.2 = 400
        assert!((j_per_phi - 400.0).abs() < 1e-10, "j/phi = {}", j_per_phi);
    }

    #[test]
    fn no_phi_change_returns_none() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_action(100.0, 0.5);
        assert!(ledger.joules_per_phi().is_none());
    }

    #[test]
    fn landauer_bound() {
        let floor = ThermodynamicLedger::landauer_floor(1.0);
        assert!((floor - LANDAUER_BOUND_310K).abs() < 1e-30);

        // One billion logically erased bits at 310 K.
        let floor_1g = ThermodynamicLedger::landauer_floor(1e9);
        assert!(floor_1g > 2.96e-12 && floor_1g < 2.98e-12);
    }

    #[test]
    fn above_landauer_floor_check() {
        assert!(ThermodynamicLedger::above_landauer_floor(1e-20, 1.0)); // Way above
        assert!(!ThermodynamicLedger::above_landauer_floor(1e-22, 1.0)); // Below
    }

    #[test]
    fn zero_action_cost_with_nonzero_dissipation_has_full_channel_mismatch() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_dissipation(10.0);
        let balance = ledger.tick_balance();
        assert_eq!(balance.channel_imbalance, 1.0);
        assert_eq!(balance.conservation_error, 1.0);
        assert!(balance.inputs_valid);
        assert_eq!(ledger.lifetime_error_rate(), 1.0);
    }

    #[test]
    fn invalid_action_is_rejected_and_marks_tick_invalid() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_action(-1.0, 0.5);
        let balance = ledger.tick_balance();
        assert!(!ledger.inputs_valid());
        assert_eq!(
            ledger.try_record_action(1.0, 0.5).unwrap_err(),
            LedgerInputError::InvalidState
        );
        let balance = ledger.tick_balance();
        assert!(!balance.inputs_valid);
        assert_eq!(balance.energy_in, 0.0);
        assert_eq!(balance.channel_imbalance, 0.0);
    }

    #[test]
    fn non_finite_dissipation_is_rejected_without_poisoning_ledger() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_dissipation(f64::NAN);
        ledger.record_action(2.0, 0.5);
        let balance = ledger.tick_balance();
        assert!(!balance.inputs_valid);
        assert_eq!(balance.energy_in, 0.0);
        assert_eq!(balance.energy_out, 0.0);
        assert!(balance.balance.is_finite());
    }

    #[test]
    fn fallible_rejection_latches_until_tick_finalization() {
        let mut ledger = ThermodynamicLedger::new();
        assert_eq!(
            ledger.try_record_action(-1.0, 0.5).unwrap_err(),
            LedgerInputError::InvalidEnergy
        );
        assert!(!ledger.inputs_valid());
        assert_eq!(
            ledger.try_record_dissipation(1.0).unwrap_err(),
            LedgerInputError::InvalidState
        );
        let report = ledger.tick_balance();
        assert!(!report.inputs_valid);
        assert!(ledger.inputs_valid());
    }

    #[test]
    fn direct_non_finite_phi_metric_state_blocks_recording_and_promotion() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.phi_change_total = 1.0;
        ledger.phi_energy_integral = f64::INFINITY;
        assert!(!ledger.inputs_valid());
        assert_eq!(
            ledger.try_record_action(1.0, 0.5).unwrap_err(),
            LedgerInputError::InvalidState
        );
        let report = ledger.tick_balance();
        assert!(!report.inputs_valid);
        assert!(
            report
                .joules_per_phi
                .is_some_and(|value| !value.is_finite())
        );
    }

    #[test]
    fn landauer_reference_scales_with_temperature() {
        let at_300 = landauer_erasure_floor_joules(1.0, 300.0).unwrap();
        let at_310 = landauer_erasure_floor_joules(1.0, 310.0).unwrap();
        assert!((at_300 - 2.870_978_885_078_724e-21).abs() < 1e-35);
        assert!((at_310 - LANDAUER_BOUND_310K).abs() < 1e-35);
        assert!(at_310 > at_300);
    }

    #[test]
    fn landauer_reference_rejects_invalid_inputs() {
        assert_eq!(
            landauer_erasure_floor_joules(-1.0, 310.0).unwrap_err(),
            LandauerInputError::InvalidBitCount
        );
        assert_eq!(
            landauer_erasure_floor_joules(1.0, 0.0).unwrap_err(),
            LandauerInputError::InvalidTemperature
        );
        assert_eq!(
            landauer_erasure_floor_joules(1.0, f64::INFINITY).unwrap_err(),
            LandauerInputError::InvalidTemperature
        );
    }

    #[test]
    fn erasure_comparison_is_temperature_aware() {
        let floor_310 = landauer_erasure_floor_joules(1.0, 310.0).unwrap();
        assert!(
            ThermodynamicLedger::erasure_energy_meets_landauer_bound(floor_310, 1.0, 310.0)
                .unwrap()
        );
        assert!(
            !ThermodynamicLedger::erasure_energy_meets_landauer_bound(floor_310, 1.0, 320.0)
                .unwrap()
        );
    }

    #[test]
    fn lifetime_accumulates() {
        let mut ledger = ThermodynamicLedger::new();

        ledger.record_action(100.0, 0.5);
        ledger.record_dissipation(100.0);
        ledger.tick_balance();

        ledger.record_action(200.0, 0.7);
        ledger.record_dissipation(200.0);
        ledger.tick_balance();

        assert!((ledger.lifetime_energy - 300.0).abs() < 1e-10);
        assert_eq!(ledger.tick_count, 2);
    }

    #[test]
    fn tick_resets_accumulators() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_action(100.0, 0.5);
        ledger.tick_balance();

        // After tick, per-tick values should be reset
        assert!(ledger.energy_in < 1e-15);
        assert!(ledger.energy_out < 1e-15);
    }

    #[test]
    fn lifetime_error_rate() {
        let mut ledger = ThermodynamicLedger::new();
        ledger.record_action(100.0, 0.5);
        ledger.record_dissipation(90.0); // 10 J channel difference
        ledger.tick_balance();

        let rate = ledger.lifetime_error_rate();
        assert!((rate - (1.0 / 19.0)).abs() < 1e-10, "error rate = {}", rate);
    }

    #[test]
    fn constants_default_survival_times() {
        // Verify the calibration math from the plan
        let c = ThermodynamicConstants::default();
        let ticks_per_sec = 64.0;

        // Idle survival: energy / maintenance_per_tick
        let idle_ticks = c.initial_energy / c.consciousness_maintenance_per_tick;
        let idle_seconds = idle_ticks / ticks_per_sec;
        assert!(
            idle_seconds > 150.0,
            "idle survival {idle_seconds}s should be > 150s"
        );
        assert!(
            idle_seconds < 250.0,
            "idle survival {idle_seconds}s should be < 250s"
        );

        // Walking survival: energy / (maintenance + movement_cost * speed/tick_rate)
        let walk_speed = 100.0; // physics units/sec
        let walk_displacement_per_tick = walk_speed / ticks_per_sec;
        let walk_cost_per_tick = c.movement_cost_per_unit * walk_displacement_per_tick;
        let walk_ticks =
            c.initial_energy / (c.consciousness_maintenance_per_tick + walk_cost_per_tick);
        let walk_seconds = walk_ticks / ticks_per_sec;
        assert!(
            walk_seconds > 100.0,
            "walk survival {walk_seconds}s should be > 100s"
        );
        assert!(
            walk_seconds < 200.0,
            "walk survival {walk_seconds}s should be < 200s"
        );

        // Sprinting: faster depletion
        let sprint_cost_per_tick =
            c.movement_cost_per_unit * (200.0 / ticks_per_sec) * c.sprint_cost_multiplier;
        let sprint_ticks =
            c.initial_energy / (c.consciousness_maintenance_per_tick + sprint_cost_per_tick);
        let sprint_seconds = sprint_ticks / ticks_per_sec;
        assert!(
            sprint_seconds < walk_seconds,
            "sprint should deplete faster than walk"
        );

        // With harmony partner: should regenerate (net positive)
        let harmony_net = c.harmony_resonance_regen_rate - c.consciousness_maintenance_per_tick;
        assert!(
            harmony_net > 0.0,
            "harmony regen should exceed maintenance: {harmony_net}"
        );
    }

    #[test]
    fn energy_per_cognitive_op() {
        // Verify the constant is physically reasonable
        // Brain uses ~20W for ~10^11 synapses at ~10Hz = 10^12 ops/sec
        // 20W / 10^12 = 2×10^-11 J/op
        // Our constant: ~4.8×10^-20 J/op (much lower — Landauer-based, not metabolic)
        const { assert!(ENERGY_PER_COGNITIVE_OP > 0.0) };
        const { assert!(ENERGY_PER_COGNITIVE_OP < 1e-15) }; // Not absurdly large
    }

    // ── smooth_temperature_penalty ────────────────────────────────────────────

    #[test]
    fn penalty_at_body_temp_is_near_one() {
        let p = smooth_temperature_penalty(BODY_TEMPERATURE_K);
        assert!(
            p > 0.98,
            "penalty at body temp ({BODY_TEMPERATURE_K}K) should be ≈1.0, got {p}"
        );
    }

    #[test]
    fn penalty_at_midpoint_is_half() {
        let p = smooth_temperature_penalty(TEMP_SIGMOID_MIDPOINT_K);
        // sigmoid(0) = 0.5 → penalty = FLOOR + (1-FLOOR)*0.5 = 0.1 + 0.45 = 0.55
        assert!(
            (p - 0.55).abs() < 1e-10,
            "penalty at midpoint should be 0.55, got {p}"
        );
    }

    #[test]
    fn penalty_at_410k_near_floor() {
        let p = smooth_temperature_penalty(410.0);
        assert!(
            p < 0.15,
            "penalty at 410K should be near floor ({TEMP_CLARITY_FLOOR}), got {p}"
        );
        assert!(p >= TEMP_CLARITY_FLOOR, "penalty should not go below floor");
    }

    #[test]
    fn penalty_is_strictly_decreasing() {
        // Sample 10 points from 310K to 420K — each must be less than the previous.
        let mut prev = smooth_temperature_penalty(310.0);
        for t in (320..=420).step_by(10) {
            let curr = smooth_temperature_penalty(t as f64);
            assert!(
                curr < prev,
                "penalty should decrease: penalty({t}K)={curr} ≥ prev={prev}"
            );
            prev = curr;
        }
    }

    #[test]
    fn penalty_is_smooth_no_kink_at_body_temp() {
        // Finite-difference test: derivative should be continuous around 310K.
        // If there were a kink (binary switch), the derivative would jump.
        let eps = 1.0;
        let t = BODY_TEMPERATURE_K;
        let d_before = smooth_temperature_penalty(t) - smooth_temperature_penalty(t - eps);
        let d_after = smooth_temperature_penalty(t + eps) - smooth_temperature_penalty(t);
        assert!(
            (d_before - d_after).abs() < 0.01,
            "derivative should be continuous at body temp: d_before={d_before}, d_after={d_after}"
        );
    }

    #[test]
    fn penalty_clamps_at_floor() {
        // At extreme temperatures (1000K), penalty must not go below floor.
        let p = smooth_temperature_penalty(1000.0);
        assert!(
            (p - TEMP_CLARITY_FLOOR).abs() < 1e-6,
            "extreme temp should clamp to floor {TEMP_CLARITY_FLOOR}, got {p}"
        );
    }

    #[test]
    fn penalty_monotonic_cold() {
        // Below body temperature, penalty should be ≥ body_temp penalty (no super-clarity).
        let p_cold = smooth_temperature_penalty(280.0);
        let p_body = smooth_temperature_penalty(BODY_TEMPERATURE_K);
        assert!(
            p_cold >= p_body,
            "cold temp penalty {p_cold} should be ≥ body temp penalty {p_body}"
        );
    }
}
