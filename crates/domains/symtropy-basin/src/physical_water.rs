// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Dimensioned water-budget accounting for a declared control volume.
//!
//! This module is intentionally separate from the normalized ecological
//! WaterState used by Living Basin OS. It accounts for volumes in SI units;
//! it does not solve rainfall-runoff, open-channel hydraulics, groundwater
//! flow, coastal circulation, sediment transport, water quality, or legal
//! allocation. Those require separate calibrated models and authoritative
//! inputs.
//!
//! Every flux supplied to WaterBalanceTerms is an accumulated volume over
//! the declared TimeWindow. Use integrate_constant_flow only for a constant
//! volumetric flow rate over that entire interval. For varying rates, callers
//! must integrate time-stamped observations / model steps and preserve their
//! uncertainty and provenance.

use std::fmt;

/// Water volume, in cubic metres (m³).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicMetres(pub f64);

/// Volumetric flow rate, in cubic metres per second (m³/s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicMetresPerSecond(pub f64);

/// A half-open accounting interval represented by Unix timestamps in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeWindow {
    pub start_unix_seconds: u64,
    pub end_unix_seconds: u64,
}

impl TimeWindow {
    pub fn duration_seconds(self) -> Result<u64, WaterBalanceError> {
        if self.end_unix_seconds <= self.start_unix_seconds {
            return Err(WaterBalanceError::InvalidTimeWindow);
        }
        Ok(self.end_unix_seconds - self.start_unix_seconds)
    }
}

/// Accumulated volumes crossing a declared control-volume boundary.
///
/// All fields are non-negative volumes in m³ over the same TimeWindow.
/// Inflow and outflow directions are represented by separate fields; negative
/// values are rejected rather than overloaded to indicate reverse flow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterBalanceTerms {
    pub initial_storage: CubicMetres,
    pub precipitation: CubicMetres,
    pub surface_inflow: CubicMetres,
    pub groundwater_inflow: CubicMetres,
    pub reclaimed_water_inflow: CubicMetres,
    pub abstraction: CubicMetres,
    pub evapotranspiration: CubicMetres,
    pub environmental_release: CubicMetres,
    pub other_outflow: CubicMetres,
    pub observed_final_storage: CubicMetres,
}

/// Absolute plus relative mass-balance closure tolerance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosureTolerance {
    pub absolute_m3: f64,
    pub relative_fraction: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterBalanceReport {
    pub duration_seconds: u64,
    pub total_inflow: CubicMetres,
    pub total_outflow: CubicMetres,
    pub expected_final_storage: CubicMetres,
    pub observed_final_storage: CubicMetres,
    /// Observed minus expected final storage.
    pub residual: CubicMetres,
    pub allowed_residual: CubicMetres,
    pub closed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WaterBalanceError {
    InvalidTimeWindow,
    InvalidQuantity(&'static str),
    InvalidTolerance,
    ArithmeticOverflow(&'static str),
    NegativeExpectedStorage(f64),
}

impl fmt::Display for WaterBalanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTimeWindow => write!(f, "time window must have end > start"),
            Self::InvalidQuantity(name) => {
                write!(f, "{name} must be finite and non-negative")
            }
            Self::InvalidTolerance => {
                write!(f, "closure tolerances must be finite and non-negative")
            }
            Self::ArithmeticOverflow(name) => {
                write!(f, "arithmetic overflow while computing {name}")
            }
            Self::NegativeExpectedStorage(value) => {
                write!(f, "water balance implies negative final storage: {value} m³")
            }
        }
    }
}

impl std::error::Error for WaterBalanceError {}

fn validate_volume(name: &'static str, volume: CubicMetres) -> Result<(), WaterBalanceError> {
    if !volume.0.is_finite() || volume.0 < 0.0 {
        return Err(WaterBalanceError::InvalidQuantity(name));
    }
    Ok(())
}

fn finite_sum(name: &'static str, values: &[f64]) -> Result<f64, WaterBalanceError> {
    let total: f64 = values.iter().sum();
    if !total.is_finite() {
        return Err(WaterBalanceError::ArithmeticOverflow(name));
    }
    Ok(total)
}

/// Integrate a constant, non-negative flow rate over a TimeWindow.
///
/// This does not integrate varying hydrographs. Callers must perform
/// time-stepped integration for variable rates and retain input provenance.
pub fn integrate_constant_flow(
    flow_rate: CubicMetresPerSecond,
    window: TimeWindow,
) -> Result<CubicMetres, WaterBalanceError> {
    if !flow_rate.0.is_finite() || flow_rate.0 < 0.0 {
        return Err(WaterBalanceError::InvalidQuantity("flow_rate_m3_per_s"));
    }

    let duration = window.duration_seconds()? as f64;
    let volume = flow_rate.0 * duration;
    if !volume.is_finite() {
        return Err(WaterBalanceError::ArithmeticOverflow(
            "constant-flow volume",
        ));
    }
    Ok(CubicMetres(volume))
}

/// Close a water-volume balance for one explicit control volume and interval.
///
/// Expected final storage is:
///
/// initial storage
/// + precipitation + surface inflow + groundwater inflow + reclaimed inflow
/// - abstraction - evapotranspiration - environmental release - other outflow.
///
/// The observed-minus-expected residual is compared with:
/// absolute tolerance + relative tolerance × (initial storage + total inflow).
///
/// A report can be returned with closed=false. That is a valid calculation
/// result indicating that the supplied evidence does not close the balance;
/// it must not be silently coerced to a passing state.
pub fn compute_water_balance(
    window: TimeWindow,
    terms: WaterBalanceTerms,
    tolerance: ClosureTolerance,
) -> Result<WaterBalanceReport, WaterBalanceError> {
    let duration_seconds = window.duration_seconds()?;

    for (name, volume) in [
        ("initial_storage_m3", terms.initial_storage),
        ("precipitation_m3", terms.precipitation),
        ("surface_inflow_m3", terms.surface_inflow),
        ("groundwater_inflow_m3", terms.groundwater_inflow),
        ("reclaimed_water_inflow_m3", terms.reclaimed_water_inflow),
        ("abstraction_m3", terms.abstraction),
        ("evapotranspiration_m3", terms.evapotranspiration),
        ("environmental_release_m3", terms.environmental_release),
        ("other_outflow_m3", terms.other_outflow),
        ("observed_final_storage_m3", terms.observed_final_storage),
    ] {
        validate_volume(name, volume)?;
    }

    if !tolerance.absolute_m3.is_finite()
        || tolerance.absolute_m3 < 0.0
        || !tolerance.relative_fraction.is_finite()
        || tolerance.relative_fraction < 0.0
    {
        return Err(WaterBalanceError::InvalidTolerance);
    }

    let total_inflow = finite_sum(
        "total inflow",
        &[
            terms.precipitation.0,
            terms.surface_inflow.0,
            terms.groundwater_inflow.0,
            terms.reclaimed_water_inflow.0,
        ],
    )?;
    let total_outflow = finite_sum(
        "total outflow",
        &[
            terms.abstraction.0,
            terms.evapotranspiration.0,
            terms.environmental_release.0,
            terms.other_outflow.0,
        ],
    )?;
    let available_storage = finite_sum(
        "available storage",
        &[terms.initial_storage.0, total_inflow],
    )?;

    let expected_final = available_storage - total_outflow;
    if !expected_final.is_finite() {
        return Err(WaterBalanceError::ArithmeticOverflow(
            "expected final storage",
        ));
    }
    if expected_final < 0.0 {
        return Err(WaterBalanceError::NegativeExpectedStorage(
            expected_final,
        ));
    }

    let residual = terms.observed_final_storage.0 - expected_final;
    if !residual.is_finite() {
        return Err(WaterBalanceError::ArithmeticOverflow(
            "storage residual",
        ));
    }

    let allowed_residual =
        tolerance.absolute_m3 + tolerance.relative_fraction * available_storage;
    if !allowed_residual.is_finite() {
        return Err(WaterBalanceError::ArithmeticOverflow(
            "allowed residual",
        ));
    }

    Ok(WaterBalanceReport {
        duration_seconds,
        total_inflow: CubicMetres(total_inflow),
        total_outflow: CubicMetres(total_outflow),
        expected_final_storage: CubicMetres(expected_final),
        observed_final_storage: terms.observed_final_storage,
        residual: CubicMetres(residual),
        allowed_residual: CubicMetres(allowed_residual),
        closed: residual.abs() <= allowed_residual,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: TimeWindow = TimeWindow {
        start_unix_seconds: 1_800_000_000,
        end_unix_seconds: 1_800_086_400,
    };

    fn tolerance() -> ClosureTolerance {
        ClosureTolerance {
            absolute_m3: 0.5,
            relative_fraction: 0.0,
        }
    }

    fn balanced_terms() -> WaterBalanceTerms {
        WaterBalanceTerms {
            initial_storage: CubicMetres(1_000.0),
            precipitation: CubicMetres(100.0),
            surface_inflow: CubicMetres(50.0),
            groundwater_inflow: CubicMetres(10.0),
            reclaimed_water_inflow: CubicMetres(0.0),
            abstraction: CubicMetres(20.0),
            evapotranspiration: CubicMetres(30.0),
            environmental_release: CubicMetres(40.0),
            other_outflow: CubicMetres(10.0),
            observed_final_storage: CubicMetres(1_060.0),
        }
    }

    #[test]
    fn exact_balance_closes() {
        let report = compute_water_balance(WINDOW, balanced_terms(), tolerance()).unwrap();
        assert!(report.closed);
        assert_eq!(report.expected_final_storage, CubicMetres(1_060.0));
        assert_eq!(report.residual, CubicMetres(0.0));
        assert_eq!(report.duration_seconds, 86_400);
    }

    #[test]
    fn residual_within_absolute_tolerance_closes() {
        let mut terms = balanced_terms();
        terms.observed_final_storage = CubicMetres(1_060.4);
        let report = compute_water_balance(WINDOW, terms, tolerance()).unwrap();
        assert!(report.closed);
        assert!((report.residual.0 - 0.4).abs() < 1e-9);
    }

    #[test]
    fn residual_outside_tolerance_is_reported_not_hidden() {
        let mut terms = balanced_terms();
        terms.observed_final_storage = CubicMetres(1_062.0);
        let report = compute_water_balance(WINDOW, terms, tolerance()).unwrap();
        assert!(!report.closed);
        assert_eq!(report.residual, CubicMetres(2.0));
    }

    #[test]
    fn relative_tolerance_scales_with_accounted_volume() {
        let mut terms = balanced_terms();
        terms.observed_final_storage = CubicMetres(1_061.0);
        let report = compute_water_balance(
            WINDOW,
            terms,
            ClosureTolerance {
                absolute_m3: 0.0,
                relative_fraction: 0.001,
            },
        )
        .unwrap();
        assert!(report.closed);
        assert!((report.allowed_residual.0 - 1.16).abs() < 1e-9);
    }

    #[test]
    fn constant_flow_integrates_rate_over_time() {
        let volume = integrate_constant_flow(
            CubicMetresPerSecond(2.0),
            TimeWindow {
                start_unix_seconds: 0,
                end_unix_seconds: 3_600,
            },
        )
        .unwrap();
        assert_eq!(volume, CubicMetres(7_200.0));
    }

    #[test]
    fn zero_flow_produces_zero_volume() {
        let volume = integrate_constant_flow(
            CubicMetresPerSecond(0.0),
            TimeWindow {
                start_unix_seconds: 0,
                end_unix_seconds: 10,
            },
        )
        .unwrap();
        assert_eq!(volume, CubicMetres(0.0));
    }

    #[test]
    fn invalid_time_window_is_rejected() {
        let invalid = TimeWindow {
            start_unix_seconds: 10,
            end_unix_seconds: 10,
        };
        assert_eq!(
            integrate_constant_flow(CubicMetresPerSecond(1.0), invalid),
            Err(WaterBalanceError::InvalidTimeWindow)
        );
    }

    #[test]
    fn negative_flow_rate_is_rejected() {
        assert_eq!(
            integrate_constant_flow(
                CubicMetresPerSecond(-1.0),
                TimeWindow {
                    start_unix_seconds: 0,
                    end_unix_seconds: 10,
                }
            ),
            Err(WaterBalanceError::InvalidQuantity("flow_rate_m3_per_s"))
        );
    }

    #[test]
    fn negative_volume_is_rejected() {
        let mut terms = balanced_terms();
        terms.abstraction = CubicMetres(-1.0);
        assert_eq!(
            compute_water_balance(WINDOW, terms, tolerance()),
            Err(WaterBalanceError::InvalidQuantity("abstraction_m3"))
        );
    }

    #[test]
    fn nan_volume_is_rejected() {
        let mut terms = balanced_terms();
        terms.precipitation = CubicMetres(f64::NAN);
        assert_eq!(
            compute_water_balance(WINDOW, terms, tolerance()),
            Err(WaterBalanceError::InvalidQuantity("precipitation_m3"))
        );
    }

    #[test]
    fn physically_impossible_negative_storage_is_rejected() {
        let mut terms = balanced_terms();
        terms.abstraction = CubicMetres(2_000.0);
        assert_eq!(
            compute_water_balance(WINDOW, terms, tolerance()),
            Err(WaterBalanceError::NegativeExpectedStorage(-1_000.0))
        );
    }

    #[test]
    fn reclaimed_water_is_an_explicit_inflow() {
        let mut terms = balanced_terms();
        terms.reclaimed_water_inflow = CubicMetres(25.0);
        terms.observed_final_storage = CubicMetres(1_085.0);
        let report = compute_water_balance(WINDOW, terms, tolerance()).unwrap();
        assert!(report.closed);
        assert_eq!(report.total_inflow, CubicMetres(185.0));
    }

    #[test]
    fn invalid_tolerance_is_rejected() {
        let invalid = ClosureTolerance {
            absolute_m3: -1.0,
            relative_fraction: 0.0,
        };
        assert_eq!(
            compute_water_balance(WINDOW, balanced_terms(), invalid),
            Err(WaterBalanceError::InvalidTolerance)
        );
    }
}
