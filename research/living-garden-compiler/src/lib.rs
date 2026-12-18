//! Deterministic, fail-closed calculation primitives for household garden planning.
//!
//! This crate is deliberately small and has no plant-growth or food-safety model.
//! Unknown inputs remain errors or None values; no local crop coefficients are
//! silently supplied.

mod claim;
mod evidence;
mod feasibility;
mod lineage;
mod pareto;
mod polygonal;
mod spatial;

pub use claim::*;
pub use evidence::*;
pub use feasibility::*;
pub use lineage::*;
pub use pareto::*;
pub use polygonal::*;
pub use spatial::*;

#[derive(Debug, Clone, PartialEq)]
pub enum ModelError {
    NonFinite(&'static str),
    Negative(&'static str),
    Zero(&'static str),
    FractionOutOfRange(&'static str),
    OpeningStorageExceedsCapacity,
    Missing(&'static str),
    InvalidComparison(&'static str),
}

fn finite(name: &'static str, value: f64) -> Result<(), ModelError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ModelError::NonFinite(name))
    }
}

fn non_negative(name: &'static str, value: f64) -> Result<(), ModelError> {
    finite(name, value)?;
    if value < 0.0 {
        Err(ModelError::Negative(name))
    } else {
        Ok(())
    }
}

fn positive(name: &'static str, value: f64) -> Result<(), ModelError> {
    non_negative(name, value)?;
    if value == 0.0 {
        Err(ModelError::Zero(name))
    } else {
        Ok(())
    }
}

fn fraction(name: &'static str, value: f64) -> Result<(), ModelError> {
    finite(name, value)?;
    if !(0.0..=1.0).contains(&value) {
        Err(ModelError::FractionOutOfRange(name))
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropWaterInputs {
    pub area_m2: f64,
    pub eto_mm_per_day: f64,
    pub mean_kc: f64,
    pub days: f64,
    pub effective_rain_mm: f64,
    /// Explicit root-zone water drawdown used during this period.
    /// This is not a generic credit; provide only a measured or modelled value.
    pub soil_water_drawdown_mm: f64,
    /// Field application efficiency, 0 < efficiency <= 1.
    pub application_efficiency: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropWaterRequirement {
    pub crop_et_mm: f64,
    pub net_irrigation_mm: f64,
    pub gross_irrigation_litres: f64,
    pub gross_litres_per_day: f64,
}

/// Estimate crop ET and gross applied irrigation over the interval.
///
/// Uses ETc = ETo × Kc × days. Net irrigation subtracts effective rainfall
/// and the explicitly declared root-zone drawdown. Gross applied volume then
/// accounts for field application efficiency. One mm over one m² equals one L.
///
/// This bucket-style estimate omits runoff, deep percolation, salinity leaching,
/// capillary rise, spatial nonuniformity, and stress-adjusted ET unless those
/// effects are represented in the supplied effective-rain/drawdown assumptions.
pub fn crop_water_requirement(input: CropWaterInputs) -> Result<CropWaterRequirement, ModelError> {
    positive("area_m2", input.area_m2)?;
    non_negative("eto_mm_per_day", input.eto_mm_per_day)?;
    non_negative("mean_kc", input.mean_kc)?;
    positive("days", input.days)?;
    non_negative("effective_rain_mm", input.effective_rain_mm)?;
    non_negative("soil_water_drawdown_mm", input.soil_water_drawdown_mm)?;
    positive("application_efficiency", input.application_efficiency)?;
    if input.application_efficiency > 1.0 {
        return Err(ModelError::FractionOutOfRange("application_efficiency"));
    }

    let crop_et_mm = input.eto_mm_per_day * input.mean_kc * input.days;
    let net_irrigation_mm =
        (crop_et_mm - input.effective_rain_mm - input.soil_water_drawdown_mm).max(0.0);
    let gross_irrigation_litres = net_irrigation_mm * input.area_m2 / input.application_efficiency;

    Ok(CropWaterRequirement {
        crop_et_mm,
        net_irrigation_mm,
        gross_irrigation_litres,
        gross_litres_per_day: gross_irrigation_litres / input.days,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoofCaptureInputs {
    pub projected_roof_area_m2: f64,
    pub rainfall_mm: f64,
    pub runoff_coefficient: f64,
    pub conveyance_capture_efficiency: f64,
    pub first_flush_loss_fraction: f64,
}

pub fn roof_capture_litres(input: RoofCaptureInputs) -> Result<f64, ModelError> {
    positive("projected_roof_area_m2", input.projected_roof_area_m2)?;
    non_negative("rainfall_mm", input.rainfall_mm)?;
    fraction("runoff_coefficient", input.runoff_coefficient)?;
    fraction(
        "conveyance_capture_efficiency",
        input.conveyance_capture_efficiency,
    )?;
    fraction("first_flush_loss_fraction", input.first_flush_loss_fraction)?;

    Ok(input.projected_roof_area_m2
        * input.rainfall_mm
        * input.runoff_coefficient
        * input.conveyance_capture_efficiency
        * (1.0 - input.first_flush_loss_fraction))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StorageInputs {
    pub capacity_litres: f64,
    pub opening_litres: f64,
    pub captured_litres: f64,
    pub other_withdrawals_litres: f64,
    pub garden_demand_litres: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StorageBalance {
    pub closing_litres: f64,
    pub overflow_litres: f64,
    pub unmet_demand_litres: f64,
}

pub fn storage_balance(input: StorageInputs) -> Result<StorageBalance, ModelError> {
    positive("capacity_litres", input.capacity_litres)?;
    non_negative("opening_litres", input.opening_litres)?;
    non_negative("captured_litres", input.captured_litres)?;
    non_negative("other_withdrawals_litres", input.other_withdrawals_litres)?;
    non_negative("garden_demand_litres", input.garden_demand_litres)?;

    if input.opening_litres > input.capacity_litres {
        return Err(ModelError::OpeningStorageExceedsCapacity);
    }

    // Period convention: captured rainfall enters storage before the
    // period's aggregate withdrawals. Overflow is therefore computed before
    // demand. If event timing matters, split the period into smaller intervals.
    let pre_demand = input.opening_litres + input.captured_litres;
    let overflow_litres = (pre_demand - input.capacity_litres).max(0.0);
    let available_in_storage = pre_demand.min(input.capacity_litres);
    let demand = input.other_withdrawals_litres + input.garden_demand_litres;
    let unmet_demand_litres = (demand - available_in_storage).max(0.0);
    let closing_litres = (available_in_storage - demand).max(0.0);

    Ok(StorageBalance {
        closing_litres,
        overflow_litres,
        unmet_demand_litres,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CohortObservations {
    pub edible_harvest_kg: Option<f64>,
    pub net_harvest_area_m2: Option<f64>,
    pub supplemental_irrigation_litres: Option<f64>,
    pub total_labour_hours: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CohortMetrics {
    pub yield_kg_per_m2: Option<f64>,
    pub irrigation_litres_per_kg: Option<f64>,
    pub edible_kg_per_labour_hour: Option<f64>,
}

pub fn cohort_metrics(obs: CohortObservations) -> Result<CohortMetrics, ModelError> {
    if let Some(v) = obs.edible_harvest_kg {
        non_negative("edible_harvest_kg", v)?;
    }
    if let Some(v) = obs.net_harvest_area_m2 {
        positive("net_harvest_area_m2", v)?;
    }
    if let Some(v) = obs.supplemental_irrigation_litres {
        non_negative("supplemental_irrigation_litres", v)?;
    }
    if let Some(v) = obs.total_labour_hours {
        non_negative("total_labour_hours", v)?;
    }

    let yield_kg_per_m2 = match (obs.edible_harvest_kg, obs.net_harvest_area_m2) {
        (Some(kg), Some(area)) => Some(kg / area),
        _ => None,
    };

    let irrigation_litres_per_kg = match (obs.supplemental_irrigation_litres, obs.edible_harvest_kg)
    {
        (Some(litres), Some(kg)) if kg > 0.0 => Some(litres / kg),
        _ => None,
    };

    let edible_kg_per_labour_hour = match (obs.edible_harvest_kg, obs.total_labour_hours) {
        (Some(kg), Some(hours)) if hours > 0.0 => Some(kg / hours),
        _ => None,
    };

    Ok(CohortMetrics {
        yield_kg_per_m2,
        irrigation_litres_per_kg,
        edible_kg_per_labour_hour,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelativeYield {
    pub intercrop_kg_per_m2: f64,
    pub sole_crop_kg_per_m2: f64,
}

/// Land Equivalent Ratio for matched intercrop and sole-crop yields.
///
/// The caller must ensure crop, cultivar, season, harvest definition,
/// density/area basis, and management window are comparable.
pub fn land_equivalent_ratio(yields: &[RelativeYield]) -> Result<f64, ModelError> {
    if yields.is_empty() {
        return Err(ModelError::Missing("relative_yields"));
    }

    let mut ler = 0.0;
    for pair in yields {
        non_negative("intercrop_kg_per_m2", pair.intercrop_kg_per_m2)?;
        positive("sole_crop_kg_per_m2", pair.sole_crop_kg_per_m2)?;
        ler += pair.intercrop_kg_per_m2 / pair.sole_crop_kg_per_m2;
    }
    Ok(ler)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewState {
    Pass,
    Fail,
    Unassessed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdibleZoneReviews {
    pub soil: ReviewState,
    pub irrigation_water: ReviewState,
    pub botanical_identity: ReviewState,
    pub legal_species_status: ReviewState,
    pub harvest_hygiene: ReviewState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdibleQualification {
    Qualified,
    Blocked,
}

impl EdibleZoneReviews {
    /// Qualification requires every independent gate to be PASS.
    /// FAIL and UNASSESSED both block edible-consumption qualification.
    pub fn qualification(self) -> EdibleQualification {
        if self.soil == ReviewState::Pass
            && self.irrigation_water == ReviewState::Pass
            && self.botanical_identity == ReviewState::Pass
            && self.legal_species_status == ReviewState::Pass
            && self.harvest_hygiene == ReviewState::Pass
        {
            EdibleQualification::Qualified
        } else {
            EdibleQualification::Blocked
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_water_converts_mm_over_area_to_litres() {
        let result = crop_water_requirement(CropWaterInputs {
            area_m2: 2.0,
            eto_mm_per_day: 5.0,
            mean_kc: 0.8,
            days: 10.0,
            effective_rain_mm: 10.0,
            soil_water_drawdown_mm: 5.0,
            application_efficiency: 0.5,
        })
        .expect("valid inputs");
        assert!((result.crop_et_mm - 40.0).abs() < 1e-9);
        assert!((result.net_irrigation_mm - 25.0).abs() < 1e-9);
        assert!((result.gross_irrigation_litres - 100.0).abs() < 1e-9);
        assert!((result.gross_litres_per_day - 10.0).abs() < 1e-9);
    }

    #[test]
    fn invalid_application_efficiency_is_rejected() {
        let input = CropWaterInputs {
            area_m2: 2.0,
            eto_mm_per_day: 5.0,
            mean_kc: 0.8,
            days: 10.0,
            effective_rain_mm: 10.0,
            soil_water_drawdown_mm: 0.0,
            application_efficiency: 0.0,
        };
        assert_eq!(
            crop_water_requirement(input),
            Err(ModelError::Zero("application_efficiency"))
        );
    }

    #[test]
    fn roof_capture_accounts_for_runoff_conveyance_and_first_flush() {
        let litres = roof_capture_litres(RoofCaptureInputs {
            projected_roof_area_m2: 50.0,
            rainfall_mm: 20.0,
            runoff_coefficient: 0.8,
            conveyance_capture_efficiency: 0.9,
            first_flush_loss_fraction: 0.1,
        })
        .expect("valid inputs");
        assert!((litres - 648.0).abs() < 1e-9);
    }

    #[test]
    fn storage_balance_tracks_closing_overflow_and_unmet_demand() {
        let result = storage_balance(StorageInputs {
            capacity_litres: 500.0,
            opening_litres: 200.0,
            captured_litres: 648.0,
            other_withdrawals_litres: 300.0,
            garden_demand_litres: 100.0,
        })
        .expect("valid inputs");
        assert!((result.closing_litres - 100.0).abs() < 1e-9);
        assert!((result.overflow_litres - 348.0).abs() < 1e-9);
        assert_eq!(result.unmet_demand_litres, 0.0);
    }

    #[test]
    fn storage_balance_reports_unmet_demand() {
        let result = storage_balance(StorageInputs {
            capacity_litres: 500.0,
            opening_litres: 50.0,
            captured_litres: 0.0,
            other_withdrawals_litres: 20.0,
            garden_demand_litres: 100.0,
        })
        .expect("valid inputs");
        assert_eq!(result.closing_litres, 0.0);
        assert_eq!(result.overflow_litres, 0.0);
        assert_eq!(result.unmet_demand_litres, 70.0);
    }

    #[test]
    fn metrics_remain_unknown_when_harvest_or_labour_is_missing() {
        let metrics = cohort_metrics(CohortObservations {
            edible_harvest_kg: None,
            net_harvest_area_m2: Some(1.0),
            supplemental_irrigation_litres: Some(20.0),
            total_labour_hours: None,
        })
        .expect("valid partial observations");
        assert_eq!(metrics.yield_kg_per_m2, None);
        assert_eq!(metrics.irrigation_litres_per_kg, None);
        assert_eq!(metrics.edible_kg_per_labour_hour, None);
    }

    #[test]
    fn zero_harvest_does_not_create_infinite_irrigation_intensity() {
        let metrics = cohort_metrics(CohortObservations {
            edible_harvest_kg: Some(0.0),
            net_harvest_area_m2: Some(1.0),
            supplemental_irrigation_litres: Some(10.0),
            total_labour_hours: Some(2.0),
        })
        .expect("valid observations");
        assert_eq!(metrics.yield_kg_per_m2, Some(0.0));
        assert_eq!(metrics.irrigation_litres_per_kg, None);
        assert_eq!(metrics.edible_kg_per_labour_hour, Some(0.0));
    }

    #[test]
    fn land_equivalent_ratio_uses_partial_relative_yields() {
        let ler = land_equivalent_ratio(&[
            RelativeYield {
                intercrop_kg_per_m2: 1.2,
                sole_crop_kg_per_m2: 2.0,
            },
            RelativeYield {
                intercrop_kg_per_m2: 1.0,
                sole_crop_kg_per_m2: 1.0,
            },
        ])
        .expect("valid matched yields");
        assert!((ler - 1.6).abs() < 1e-9);
    }

    #[test]
    fn edible_zone_fails_closed_when_any_review_is_unassessed() {
        let result = EdibleZoneReviews {
            soil: ReviewState::Pass,
            irrigation_water: ReviewState::Pass,
            botanical_identity: ReviewState::Pass,
            legal_species_status: ReviewState::Unassessed,
            harvest_hygiene: ReviewState::Pass,
        }
        .qualification();
        assert_eq!(result, EdibleQualification::Blocked);
    }
}
