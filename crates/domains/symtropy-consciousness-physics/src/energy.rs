// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
// Commercial licensing: see COMMERCIAL_LICENSE.md at repository root
//! Modelled usable-energy reserve and thermal telemetry for an entity.
//!
//! The usable reserve is a simulation variable, not a complete physical
//! system-energy inventory. Consumption removes usable reserve; regeneration
//! adds accepted reserve; heat dissipation updates a separate thermal state.
//! A first-law claim requires a declared system boundary and all relevant
//! work/heat exchanges, which this type does not represent by itself.
//!
//! When the usable reserve reaches zero, the model marks the entity collapsed.

use core::fmt;

/// Invalid input or state encountered while updating an energy budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnergyBudgetError {
    InvalidMaximum,
    InvalidAmount,
    InvalidState,
    InvalidThermalState,
    NonFiniteResult,
}

impl fmt::Display for EnergyBudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidMaximum => "maximum energy must be finite and non-negative",
            Self::InvalidAmount => "energy amount must be finite and non-negative",
            Self::InvalidState => "energy budget state is outside its declared bounds",
            Self::InvalidThermalState => {
                "temperature and heat capacity must be finite and positive"
            }
            Self::NonFiniteResult => "energy budget update produced a non-finite result",
        };
        f.write_str(message)
    }
}

impl std::error::Error for EnergyBudgetError {}

/// Modelled usable-energy reserve for a consciousness-coupled entity.
///
/// The available field is the usable reserve, not total internal energy U.
/// Temperature and entropy are separate thermal-response state. The
/// available_work method is a legacy heuristic proxy, not a qualified
/// Helmholtz free-energy calculation without validated state/boundary semantics.
#[derive(Debug, Clone)]
pub struct EnergyBudget {
    /// Maximum energy capacity.
    pub max_energy: f64,
    /// Current usable energy reserve in Joules (persistent; not total internal energy).
    pub available: f64,
    /// Modelled entity temperature in Kelvin (updated by accepted heat input).
    pub temperature: f64,
    /// Cumulative entropy change in J/K under a constant-heat-capacity approximation.
    pub entropy: f64,
    /// Assumed constant heat capacity in J/K.
    pub heat_capacity: f64,
    /// Total energy consumed this tick (reset each tick for telemetry).
    pub consumed_this_tick: f64,
    /// Total energy regenerated this tick (reset each tick for telemetry).
    pub regenerated_this_tick: f64,
    /// Cumulative energy spent across all ticks.
    pub lifetime_consumed: f64,
    /// Whether this entity has collapsed (energy depleted to zero).
    pub collapsed: bool,
    /// Latches rejected legacy-wrapper inputs until the tick is finalized.
    invalid_input_seen: bool,
}

impl EnergyBudget {
    /// Create a new energy budget with starting energy.
    ///
    /// Panics when max_energy is negative or non-finite. Use try_new for
    /// values that originate outside trusted model configuration.
    pub fn new(max_energy: f64) -> Self {
        Self::try_new(max_energy)
            .expect("EnergyBudget::new requires finite, non-negative max_energy")
    }

    /// Fallible constructor for external or untrusted configuration.
    pub fn try_new(max_energy: f64) -> Result<Self, EnergyBudgetError> {
        if !max_energy.is_finite() || max_energy < 0.0 {
            return Err(EnergyBudgetError::InvalidMaximum);
        }
        Ok(Self {
            max_energy,
            available: max_energy,
            temperature: 310.0,
            entropy: 0.0,
            heat_capacity: 100.0,
            consumed_this_tick: 0.0,
            regenerated_this_tick: 0.0,
            lifetime_consumed: 0.0,
            collapsed: max_energy == 0.0,
            invalid_input_seen: false,
        })
    }

    /// Reset per-tick counters (call at start of each tick).
    pub fn tick_reset(&mut self) {
        self.consumed_this_tick = 0.0;
        self.regenerated_this_tick = 0.0;
        self.invalid_input_seen = false;
    }

    /// Whether this budget's complete public state remains valid for the tick.
    pub fn inputs_valid(&self) -> bool {
        self.validate_operational_state().is_ok()
    }

    /// Mark a rejected input when a containing subsystem handles a fallible error.
    pub(crate) fn mark_invalid_input(&mut self) {
        self.invalid_input_seen = true;
    }

    /// Clear the per-tick input latch after the containing subsystem records it.
    pub(crate) fn clear_input_status(&mut self) {
        self.invalid_input_seen = false;
    }

    /// Consume a finite, non-negative amount from the usable reserve.
    ///
    /// Consumption does not itself determine entropy change: the destination
    /// and dissipation pathway of the removed energy are modelled separately.
    #[inline]
    pub fn try_consume(&mut self, amount: f64) -> Result<f64, EnergyBudgetError> {
        if !amount.is_finite() || amount < 0.0 {
            self.invalid_input_seen = true;
            return Err(EnergyBudgetError::InvalidAmount);
        }
        if let Err(error) = self.validate_operational_state() {
            self.invalid_input_seen = true;
            return Err(error);
        }
        if self.collapsed {
            return Ok(0.0);
        }

        let actual = amount.min(self.available);
        let next_available = self.available - actual;
        let next_consumed = self.consumed_this_tick + actual;
        let next_lifetime = self.lifetime_consumed + actual;
        if !next_available.is_finite() || !next_consumed.is_finite() || !next_lifetime.is_finite() {
            self.invalid_input_seen = true;
            return Err(EnergyBudgetError::NonFiniteResult);
        }

        self.available = next_available.max(0.0);
        self.consumed_this_tick = next_consumed;
        self.lifetime_consumed = next_lifetime;
        if self.available == 0.0 {
            self.collapsed = true;
        }
        Ok(actual)
    }

    /// Compatibility wrapper for try_consume.
    ///
    /// Invalid amounts are rejected without mutating state and return 0.0.
    /// Use try_consume when callers must distinguish rejection from an
    /// exhausted or collapsed reserve.
    #[inline]
    pub fn consume(&mut self, amount: f64) -> f64 {
        match self.try_consume(amount) {
            Ok(consumed) => consumed,
            Err(_) => {
                self.invalid_input_seen = true;
                0.0
            }
        }
    }

    /// Absorb heat using a constant-heat-capacity model.
    ///
    /// For accepted heat Q, this updates T2 = T1 + Q/C and
    /// delta_S = C * ln(T2/T1). It updates thermal telemetry only; it does not
    /// add heat to the separate usable-energy reserve.
    pub fn try_dissipate_heat(&mut self, energy: f64) -> Result<(), EnergyBudgetError> {
        if !energy.is_finite() || energy < 0.0 {
            self.invalid_input_seen = true;
            return Err(EnergyBudgetError::InvalidAmount);
        }
        if let Err(error) = self.validate_reserve_state() {
            self.invalid_input_seen = true;
            return Err(error);
        }
        if let Err(error) = self.validate_thermal_state() {
            self.invalid_input_seen = true;
            return Err(error);
        }
        if energy == 0.0 {
            return Ok(());
        }

        let temperature_after = self.temperature + energy / self.heat_capacity;
        if !temperature_after.is_finite() || temperature_after <= 0.0 {
            self.invalid_input_seen = true;
            return Err(EnergyBudgetError::NonFiniteResult);
        }
        let entropy_change = self.heat_capacity * (temperature_after.ln() - self.temperature.ln());
        let entropy_after = self.entropy + entropy_change;
        if !entropy_change.is_finite() || !entropy_after.is_finite() {
            self.invalid_input_seen = true;
            return Err(EnergyBudgetError::NonFiniteResult);
        }

        self.temperature = temperature_after;
        self.entropy = entropy_after;
        Ok(())
    }

    /// Compatibility wrapper for try_dissipate_heat.
    ///
    /// Invalid heat inputs are rejected without mutating state. Use the
    /// fallible method when callers must observe rejection.
    pub fn dissipate_heat(&mut self, energy: f64) {
        if self.try_dissipate_heat(energy).is_err() {
            self.invalid_input_seen = true;
        }
    }

    /// Legacy heuristic free-energy proxy, available - temperature * entropy.
    ///
    /// This is not a certified maximum-work calculation: available is a
    /// usable reserve and entropy is a modelled entropy change, not a fully
    /// specified thermodynamic state with a declared environment.
    pub fn available_work(&self) -> f64 {
        (self.available - self.temperature * self.entropy).max(0.0)
    }

    /// Add energy from a regeneration source, capped at the reserve maximum.
    ///
    /// Returns the amount actually accepted (which may be less than requested).
    #[inline]
    pub fn try_regenerate(&mut self, amount: f64) -> Result<f64, EnergyBudgetError> {
        if !amount.is_finite() || amount < 0.0 {
            self.invalid_input_seen = true;
            return Err(EnergyBudgetError::InvalidAmount);
        }
        if let Err(error) = self.validate_operational_state() {
            self.invalid_input_seen = true;
            return Err(error);
        }

        let capacity_remaining = self.max_energy - self.available;
        let accepted = amount.min(capacity_remaining.max(0.0));
        let next_available = self.available + accepted;
        let next_regenerated = self.regenerated_this_tick + accepted;
        if !next_available.is_finite() || !next_regenerated.is_finite() {
            self.invalid_input_seen = true;
            return Err(EnergyBudgetError::NonFiniteResult);
        }

        self.available = next_available.min(self.max_energy);
        self.regenerated_this_tick = next_regenerated;
        if self.collapsed && self.available > 0.0 {
            self.collapsed = false;
        }
        Ok(accepted)
    }

    /// Compatibility wrapper for try_regenerate.
    ///
    /// Invalid amounts are rejected without mutation. Telemetry counts the
    /// accepted amount, not a request that exceeds reserve capacity.
    #[inline]
    pub fn regenerate(&mut self, amount: f64) {
        if self.try_regenerate(amount).is_err() {
            self.invalid_input_seen = true;
        }
    }

    fn validate_reserve_state(&self) -> Result<(), EnergyBudgetError> {
        if self.invalid_input_seen
            || !self.max_energy.is_finite()
            || self.max_energy < 0.0
            || !self.available.is_finite()
            || self.available < 0.0
            || self.available > self.max_energy
            || !self.consumed_this_tick.is_finite()
            || self.consumed_this_tick < 0.0
            || !self.regenerated_this_tick.is_finite()
            || self.regenerated_this_tick < 0.0
            || !self.lifetime_consumed.is_finite()
            || self.lifetime_consumed < 0.0
        {
            return Err(EnergyBudgetError::InvalidState);
        }
        Ok(())
    }

    fn validate_thermal_state(&self) -> Result<(), EnergyBudgetError> {
        if !self.temperature.is_finite()
            || self.temperature <= 0.0
            || !self.heat_capacity.is_finite()
            || self.heat_capacity <= 0.0
            || !self.entropy.is_finite()
        {
            return Err(EnergyBudgetError::InvalidThermalState);
        }
        Ok(())
    }

    fn validate_operational_state(&self) -> Result<(), EnergyBudgetError> {
        self.validate_reserve_state()?;
        self.validate_thermal_state()
    }

    /// Whether any energy is available.
    #[inline]
    pub fn has_energy(&self) -> bool {
        self.available > 1e-10 && !self.collapsed
    }

    /// Whether this entity has collapsed (zero energy).
    #[inline]
    pub fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    /// Fraction of energy remaining [0.0, 1.0].
    #[inline]
    pub fn fraction_remaining(&self) -> f64 {
        if self.max_energy < 1e-10 {
            return 0.0;
        }
        self.available / self.max_energy
    }

    /// Net energy flow this tick (positive = regenerating, negative = depleting).
    pub fn net_flow_this_tick(&self) -> f64 {
        self.regenerated_this_tick - self.consumed_this_tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallible_constructor_rejects_negative_and_non_finite_maxima() {
        assert_eq!(
            EnergyBudget::try_new(-1.0).unwrap_err(),
            EnergyBudgetError::InvalidMaximum
        );
        assert_eq!(
            EnergyBudget::try_new(f64::NAN).unwrap_err(),
            EnergyBudgetError::InvalidMaximum
        );
        assert_eq!(
            EnergyBudget::try_new(f64::INFINITY).unwrap_err(),
            EnergyBudgetError::InvalidMaximum
        );
    }

    #[test]
    fn negative_and_nan_consumption_do_not_mutate_reserve() {
        let mut budget = EnergyBudget::new(100.0);
        assert_eq!(
            budget.try_consume(-1.0).unwrap_err(),
            EnergyBudgetError::InvalidAmount
        );
        assert_eq!(
            budget.try_consume(f64::NAN).unwrap_err(),
            EnergyBudgetError::InvalidAmount
        );
        assert_eq!(budget.consume(-1.0), 0.0);
        assert_eq!(budget.available, 100.0);
        assert_eq!(budget.consumed_this_tick, 0.0);
        assert_eq!(budget.lifetime_consumed, 0.0);
        assert!(!budget.inputs_valid());
        assert_eq!(
            budget.try_consume(1.0).unwrap_err(),
            EnergyBudgetError::InvalidState
        );
        assert_eq!(budget.available, 100.0);
        budget.tick_reset();
        assert!(budget.inputs_valid());
        assert_eq!(budget.try_consume(1.0).unwrap(), 1.0);
    }

    #[test]
    fn fallible_rejection_latches_tick_until_reset() {
        let mut budget = EnergyBudget::new(100.0);
        assert_eq!(
            budget.try_consume(-1.0).unwrap_err(),
            EnergyBudgetError::InvalidAmount
        );
        assert!(!budget.inputs_valid());
        assert_eq!(
            budget.try_regenerate(1.0).unwrap_err(),
            EnergyBudgetError::InvalidState
        );
        assert_eq!(budget.available, 100.0);
        budget.tick_reset();
        assert!(budget.inputs_valid());
        assert_eq!(budget.try_consume(1.0).unwrap(), 1.0);
    }

    #[test]
    fn public_thermal_state_corruption_is_not_eligible_for_promotion() {
        let mut budget = EnergyBudget::new(100.0);
        budget.temperature = f64::NAN;
        assert!(!budget.inputs_valid());
        assert_eq!(
            budget.try_consume(1.0).unwrap_err(),
            EnergyBudgetError::InvalidThermalState
        );
    }

    #[test]
    fn regeneration_counts_only_energy_accepted_by_capacity() {
        let mut budget = EnergyBudget::new(100.0);
        assert_eq!(budget.try_regenerate(50.0).unwrap(), 0.0);
        assert_eq!(budget.regenerated_this_tick, 0.0);
        budget.try_consume(40.0).unwrap();
        assert_eq!(budget.try_regenerate(60.0).unwrap(), 40.0);
        assert_eq!(budget.available, 100.0);
        assert_eq!(budget.regenerated_this_tick, 40.0);
    }

    #[test]
    fn negative_and_non_finite_regeneration_are_rejected() {
        let mut budget = EnergyBudget::new(100.0);
        assert_eq!(
            budget.try_regenerate(-1.0).unwrap_err(),
            EnergyBudgetError::InvalidAmount
        );
        assert_eq!(
            budget.try_regenerate(f64::INFINITY).unwrap_err(),
            EnergyBudgetError::InvalidAmount
        );
        assert_eq!(budget.available, 100.0);
        assert_eq!(budget.regenerated_this_tick, 0.0);
    }

    #[test]
    fn heat_entropy_uses_constant_heat_capacity_integral() {
        let mut budget = EnergyBudget::new(100.0);
        let initial_temperature = budget.temperature;
        let heat = 100.0;
        budget.try_dissipate_heat(heat).unwrap();
        let expected_temperature = initial_temperature + heat / budget.heat_capacity;
        let expected_entropy =
            budget.heat_capacity * (expected_temperature.ln() - initial_temperature.ln());
        assert!((budget.temperature - expected_temperature).abs() < 1e-12);
        assert!((budget.entropy - expected_entropy).abs() < 1e-12);
    }

    #[test]
    fn consumption_does_not_invent_an_entropy_change() {
        let mut budget = EnergyBudget::new(100.0);
        let initial_entropy = budget.entropy;
        budget.try_consume(25.0).unwrap();
        assert_eq!(budget.entropy, initial_entropy);
        assert_eq!(budget.available, 75.0);
    }

    #[test]
    fn invalid_heat_does_not_poison_thermal_state() {
        let mut budget = EnergyBudget::new(100.0);
        assert_eq!(
            budget.try_dissipate_heat(f64::NAN).unwrap_err(),
            EnergyBudgetError::InvalidAmount
        );
        assert!(budget.temperature.is_finite());
        assert!(budget.entropy.is_finite());
        assert_eq!(budget.temperature, 310.0);
        assert_eq!(budget.entropy, 0.0);
    }

    #[test]
    fn new_budget_has_full_energy() {
        let budget = EnergyBudget::new(100.0);
        assert!((budget.available - 100.0).abs() < 1e-10);
        assert!(!budget.collapsed);
    }

    #[test]
    fn consume_reduces_available() {
        let mut budget = EnergyBudget::new(100.0);
        let consumed = budget.consume(30.0);
        assert!((consumed - 30.0).abs() < 1e-10);
        assert!((budget.available - 70.0).abs() < 1e-10);
    }

    #[test]
    fn consume_capped_by_available() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(80.0);
        let consumed = budget.consume(50.0); // only 20 left
        assert!((consumed - 20.0).abs() < 1e-10);
        assert!(budget.is_collapsed());
    }

    #[test]
    fn collapse_on_zero_energy() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(100.0);
        assert!(budget.is_collapsed());
        assert!(!budget.has_energy());

        // Collapsed entity cannot consume
        let consumed = budget.consume(10.0);
        assert!((consumed - 0.0).abs() < 1e-10);
    }

    #[test]
    fn regenerate_adds_energy() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(50.0);
        budget.regenerate(20.0);
        assert!((budget.available - 70.0).abs() < 1e-10);
    }

    #[test]
    fn regenerate_capped_at_max() {
        let mut budget = EnergyBudget::new(100.0);
        budget.regenerate(50.0); // already at max
        assert!((budget.available - 100.0).abs() < 1e-10);
    }

    #[test]
    fn regenerate_recovers_from_collapse() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(100.0);
        assert!(budget.is_collapsed());

        budget.regenerate(10.0);
        assert!(!budget.is_collapsed());
        assert!(budget.has_energy());
    }

    #[test]
    fn lifetime_accumulates() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(30.0);
        budget.tick_reset();
        budget.consume(20.0);
        assert!((budget.lifetime_consumed - 50.0).abs() < 1e-10);
    }

    #[test]
    fn net_flow_tracks_correctly() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(10.0);
        budget.regenerate(15.0);
        assert!((budget.net_flow_this_tick() - 0.0).abs() < 1e-10); // only 10J fit in the reserve
    }

    #[test]
    fn tick_reset_clears_per_tick() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(10.0);
        budget.regenerate(5.0);
        budget.tick_reset();
        assert!((budget.consumed_this_tick - 0.0).abs() < 1e-10);
        assert!((budget.regenerated_this_tick - 0.0).abs() < 1e-10);
        // But available is unchanged
        assert!((budget.available - 95.0).abs() < 1e-10);
    }

    #[test]
    fn fraction_remaining() {
        let mut budget = EnergyBudget::new(100.0);
        budget.consume(25.0);
        assert!((budget.fraction_remaining() - 0.75).abs() < 1e-10);
    }
}
