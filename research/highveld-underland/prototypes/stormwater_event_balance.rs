//! Research prototype: single-event catchment runoff capture and storage balance.
//!
//! This is a deterministic bookkeeping model for a single rainfall event.
//! It is not a hydrological, hydraulic, water-quality, infiltration, or
//! annual-yield model.
//!
//! Run standalone with:
//!   rustc --edition=2024 --test stormwater_event_balance.rs -o /tmp/water-balance-tests
//!   /tmp/water-balance-tests

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterBalanceError {
    NonFiniteInput,
    NegativeInput,
    FractionOutOfRange,
    InitialStorageExceedsCapacity,
    ResultOutOfRange,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventWaterBalance {
    pub rainfall_volume_m3: f64,
    pub generated_runoff_m3: f64,
    pub captured_runoff_m3: f64,
    pub overflow_m3: f64,
    pub withdrawn_m3: f64,
    pub unmet_demand_m3: f64,
    pub final_storage_m3: f64,
    pub mass_balance_residual_m3: f64,
}

/// Computes one event's runoff capture, overflow, withdrawal, and final storage.
///
/// Units:
/// - catchment_area_m2: square metres
/// - rainfall_depth_mm: millimetres
/// - storage/demand/outputs: cubic metres
///
/// runoff_coefficient and capture_fraction must lie in [0, 1].
/// Runoff not captured is counted as overflow leaving the modeled storage
/// boundary. Rainfall losses represented by (1 - runoff_coefficient) are
/// outside this runoff-storage balance and must be modeled separately.
pub fn calculate_event_balance(
    catchment_area_m2: f64,
    rainfall_depth_mm: f64,
    runoff_coefficient: f64,
    capture_fraction: f64,
    storage_capacity_m3: f64,
    initial_storage_m3: f64,
    demand_m3: f64,
) -> Result<EventWaterBalance, WaterBalanceError> {
    let inputs = [
        catchment_area_m2,
        rainfall_depth_mm,
        runoff_coefficient,
        capture_fraction,
        storage_capacity_m3,
        initial_storage_m3,
        demand_m3,
    ];
    if inputs.iter().any(|value| !value.is_finite()) {
        return Err(WaterBalanceError::NonFiniteInput);
    }
    if catchment_area_m2 < 0.0
        || rainfall_depth_mm < 0.0
        || storage_capacity_m3 < 0.0
        || initial_storage_m3 < 0.0
        || demand_m3 < 0.0
    {
        return Err(WaterBalanceError::NegativeInput);
    }
    if !(0.0..=1.0).contains(&runoff_coefficient)
        || !(0.0..=1.0).contains(&capture_fraction)
    {
        return Err(WaterBalanceError::FractionOutOfRange);
    }
    if initial_storage_m3 > storage_capacity_m3 {
        return Err(WaterBalanceError::InitialStorageExceedsCapacity);
    }

    let rainfall_volume_m3 = catchment_area_m2 * (rainfall_depth_mm / 1000.0);
    let generated_runoff_m3 = rainfall_volume_m3 * runoff_coefficient;
    let capture_potential_m3 = generated_runoff_m3 * capture_fraction;
    let storage_headroom_m3 = storage_capacity_m3 - initial_storage_m3;
    let captured_runoff_m3 = capture_potential_m3.min(storage_headroom_m3);
    let overflow_m3 = generated_runoff_m3 - captured_runoff_m3;

    let available_storage_m3 = initial_storage_m3 + captured_runoff_m3;
    let withdrawn_m3 = demand_m3.min(available_storage_m3);
    let unmet_demand_m3 = demand_m3 - withdrawn_m3;
    let final_storage_m3 = available_storage_m3 - withdrawn_m3;
    let mass_balance_residual_m3 = initial_storage_m3 + generated_runoff_m3
        - final_storage_m3
        - overflow_m3
        - withdrawn_m3;

    let outputs = [
        rainfall_volume_m3,
        generated_runoff_m3,
        captured_runoff_m3,
        overflow_m3,
        withdrawn_m3,
        unmet_demand_m3,
        final_storage_m3,
        mass_balance_residual_m3,
    ];
    if outputs.iter().any(|value| !value.is_finite())
        || outputs[..7].iter().any(|value| *value < 0.0)
    {
        return Err(WaterBalanceError::ResultOutOfRange);
    }

    Ok(EventWaterBalance {
        rainfall_volume_m3,
        generated_runoff_m3,
        captured_runoff_m3,
        overflow_m3,
        withdrawn_m3,
        unmet_demand_m3,
        final_storage_m3,
        mass_balance_residual_m3,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual:.15}, expected {expected:.15}, tolerance {tolerance}"
        );
    }

    #[test]
    fn golden_event_with_storage_limit_and_demand() {
        let result = calculate_event_balance(1_000.0, 25.0, 0.8, 0.75, 10.0, 2.0, 5.0)
            .unwrap();
        close(result.rainfall_volume_m3, 25.0, 1e-12);
        close(result.generated_runoff_m3, 20.0, 1e-12);
        close(result.captured_runoff_m3, 8.0, 1e-12);
        close(result.overflow_m3, 12.0, 1e-12);
        close(result.withdrawn_m3, 5.0, 1e-12);
        close(result.unmet_demand_m3, 0.0, 1e-12);
        close(result.final_storage_m3, 5.0, 1e-12);
        close(result.mass_balance_residual_m3, 0.0, 1e-12);
    }

    #[test]
    fn zero_rainfall_only_draws_existing_storage() {
        let result = calculate_event_balance(1_000.0, 0.0, 0.8, 1.0, 10.0, 3.0, 1.0)
            .unwrap();
        close(result.generated_runoff_m3, 0.0, 1e-12);
        close(result.withdrawn_m3, 1.0, 1e-12);
        close(result.final_storage_m3, 2.0, 1e-12);
        close(result.overflow_m3, 0.0, 1e-12);
    }

    #[test]
    fn zero_capture_fraction_routes_all_runoff_to_overflow() {
        let result = calculate_event_balance(1_000.0, 10.0, 0.5, 0.0, 100.0, 0.0, 0.0)
            .unwrap();
        close(result.generated_runoff_m3, 5.0, 1e-12);
        close(result.captured_runoff_m3, 0.0, 1e-12);
        close(result.overflow_m3, 5.0, 1e-12);
    }

    #[test]
    fn full_storage_cannot_capture_additional_runoff() {
        let result = calculate_event_balance(1_000.0, 10.0, 0.5, 1.0, 10.0, 10.0, 0.0)
            .unwrap();
        close(result.captured_runoff_m3, 0.0, 1e-12);
        close(result.overflow_m3, 5.0, 1e-12);
    }

    #[test]
    fn demand_exceeding_available_water_is_reported_as_unmet() {
        let result = calculate_event_balance(1_000.0, 2.0, 0.5, 1.0, 10.0, 1.0, 8.0)
            .unwrap();
        close(result.withdrawn_m3, 2.0, 1e-12);
        close(result.unmet_demand_m3, 6.0, 1e-12);
        close(result.final_storage_m3, 0.0, 1e-12);
    }

    #[test]
    fn mass_balance_closes_for_frozen_parameter_matrix() {
        for (area, rain, runoff, capture, capacity, initial, demand) in [
            (500.0, 12.0, 0.4, 0.8, 5.0, 1.0, 0.5),
            (1_000.0, 25.0, 0.8, 0.75, 10.0, 2.0, 5.0),
            (2_500.0, 80.0, 0.95, 1.0, 100.0, 50.0, 20.0),
            (100.0, 5.0, 0.0, 1.0, 2.0, 1.0, 0.0),
        ] {
            let result = calculate_event_balance(
                area, rain, runoff, capture, capacity, initial, demand,
            )
            .unwrap();
            assert!(result.mass_balance_residual_m3.abs() <= 1e-10);
        }
    }

    #[test]
    fn rejects_non_finite_negative_and_invalid_fraction_inputs() {
        assert_eq!(
            calculate_event_balance(f64::NAN, 10.0, 0.5, 0.5, 10.0, 0.0, 0.0),
            Err(WaterBalanceError::NonFiniteInput)
        );
        assert_eq!(
            calculate_event_balance(100.0, -1.0, 0.5, 0.5, 10.0, 0.0, 0.0),
            Err(WaterBalanceError::NegativeInput)
        );
        assert_eq!(
            calculate_event_balance(100.0, 10.0, 1.1, 0.5, 10.0, 0.0, 0.0),
            Err(WaterBalanceError::FractionOutOfRange)
        );
        assert_eq!(
            calculate_event_balance(100.0, 10.0, 0.5, 0.5, 10.0, 11.0, 0.0),
            Err(WaterBalanceError::InitialStorageExceedsCapacity)
        );
    }
}
