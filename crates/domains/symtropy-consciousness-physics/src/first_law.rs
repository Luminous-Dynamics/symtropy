// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
// Commercial licensing: see COMMERCIAL_LICENSE.md at repository root

//! Explicit system-boundary first-law bookkeeping primitives.
//!
//! This module deliberately does not wire itself into the legacy
//! thermodynamics::ThermodynamicLedger. A caller must identify a single system
//! boundary and account for every relevant stored-energy, work, and heat term
//! over the same interval before interpreting the result. A small residual is
//! necessary for a closed energy balance, but does not establish that the
//! model, constitutive laws, measurements, or boundary choices are physically
//! correct.

use core::fmt;

/// Complete boundary terms for one energy-balance interval.
///
/// All fields are non-negative magnitudes in joules. Direction is represented
/// by the explicit in and out fields. The storage terms describe the same
/// declared system at the beginning and end of the interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FirstLawSnapshot {
    pub stored_energy_before_j: f64,
    pub stored_energy_after_j: f64,
    pub work_in_j: f64,
    pub work_out_j: f64,
    pub heat_in_j: f64,
    pub heat_out_j: f64,
}

/// Auditable arithmetic result for a declared first-law boundary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FirstLawReport {
    /// Observed change in stored energy: after minus before.
    pub delta_stored_energy_j: f64,
    /// Boundary-implied change: work in - work out + heat in - heat out.
    pub expected_delta_stored_energy_j: f64,
    /// Observed minus expected change. Zero is exact arithmetic closure.
    pub residual_j: f64,
    /// Absolute residual divided by the sum of absolute interval-scale terms.
    pub normalized_residual: f64,
}

/// Invalid boundary data or an unrepresentable derived value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstLawError {
    NonFiniteInput,
    NegativeEnergyMagnitude,
    NonFiniteDerivedValue,
}

impl fmt::Display for FirstLawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::NonFiniteInput => "first-law boundary input must be finite",
            Self::NegativeEnergyMagnitude => "first-law energy magnitudes must be non-negative",
            Self::NonFiniteDerivedValue => "first-law calculation produced a non-finite value",
        };
        f.write_str(message)
    }
}

impl std::error::Error for FirstLawError {}

/// Assess energy arithmetic for a fully declared system boundary.
///
/// The balance convention is:
///
///     delta_stored = work_in - work_out + heat_in - heat_out
///
/// The caller remains responsible for including all relevant terms and for
/// justifying the boundary. This function does not infer omitted flows,
/// convert model-specific scores into joules, or certify physical validity.
pub fn assess_first_law(snapshot: FirstLawSnapshot) -> Result<FirstLawReport, FirstLawError> {
    let values = [
        snapshot.stored_energy_before_j,
        snapshot.stored_energy_after_j,
        snapshot.work_in_j,
        snapshot.work_out_j,
        snapshot.heat_in_j,
        snapshot.heat_out_j,
    ];

    if values.iter().any(|value| !value.is_finite()) {
        return Err(FirstLawError::NonFiniteInput);
    }
    if values.iter().any(|value| *value < 0.0) {
        return Err(FirstLawError::NegativeEnergyMagnitude);
    }

    let delta_stored_energy_j =
        snapshot.stored_energy_after_j - snapshot.stored_energy_before_j;
    let expected_delta_stored_energy_j =
        snapshot.work_in_j - snapshot.work_out_j + snapshot.heat_in_j - snapshot.heat_out_j;
    let residual_j = delta_stored_energy_j - expected_delta_stored_energy_j;
    let scale = delta_stored_energy_j.abs()
        + expected_delta_stored_energy_j.abs()
        + snapshot.work_in_j
        + snapshot.work_out_j
        + snapshot.heat_in_j
        + snapshot.heat_out_j;
    let normalized_residual = if scale > 0.0 {
        residual_j.abs() / scale
    } else {
        0.0
    };

    if !delta_stored_energy_j.is_finite()
        || !expected_delta_stored_energy_j.is_finite()
        || !residual_j.is_finite()
        || !scale.is_finite()
        || !normalized_residual.is_finite()
    {
        return Err(FirstLawError::NonFiniteDerivedValue);
    }

    Ok(FirstLawReport {
        delta_stored_energy_j,
        expected_delta_stored_energy_j,
        residual_j,
        normalized_residual,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(
        before: f64,
        after: f64,
        work_in: f64,
        work_out: f64,
        heat_in: f64,
        heat_out: f64,
    ) -> FirstLawSnapshot {
        FirstLawSnapshot {
            stored_energy_before_j: before,
            stored_energy_after_j: after,
            work_in_j: work_in,
            work_out_j: work_out,
            heat_in_j: heat_in,
            heat_out_j: heat_out,
        }
    }

    #[test]
    fn exact_closed_boundary_has_zero_residual() {
        let report = assess_first_law(snapshot(100.0, 125.0, 40.0, 10.0, 5.0, 10.0)).unwrap();
        assert_eq!(report.delta_stored_energy_j, 25.0);
        assert_eq!(report.expected_delta_stored_energy_j, 25.0);
        assert_eq!(report.residual_j, 0.0);
        assert_eq!(report.normalized_residual, 0.0);
    }

    #[test]
    fn heat_and_work_exports_reduce_stored_energy() {
        let report = assess_first_law(snapshot(100.0, 70.0, 5.0, 20.0, 10.0, 25.0)).unwrap();
        assert_eq!(report.expected_delta_stored_energy_j, -30.0);
        assert_eq!(report.residual_j, 0.0);
    }

    #[test]
    fn omitted_boundary_flow_appears_as_residual() {
        let report = assess_first_law(snapshot(100.0, 90.0, 0.0, 0.0, 0.0, 0.0)).unwrap();
        assert_eq!(report.residual_j, -10.0);
        assert_eq!(report.normalized_residual, 1.0);
    }

    #[test]
    fn rejects_negative_energy_magnitudes() {
        let error = assess_first_law(snapshot(100.0, 90.0, -1.0, 0.0, 0.0, 0.0)).unwrap_err();
        assert_eq!(error, FirstLawError::NegativeEnergyMagnitude);
    }

    #[test]
    fn rejects_non_finite_inputs() {
        let error = assess_first_law(snapshot(100.0, f64::NAN, 0.0, 0.0, 0.0, 0.0)).unwrap_err();
        assert_eq!(error, FirstLawError::NonFiniteInput);
    }

    #[test]
    fn zero_energy_boundary_is_well_defined() {
        let report = assess_first_law(snapshot(0.0, 0.0, 0.0, 0.0, 0.0, 0.0)).unwrap();
        assert_eq!(report.normalized_residual, 0.0);
    }
}
