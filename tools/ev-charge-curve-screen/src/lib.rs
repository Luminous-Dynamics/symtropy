//! Global, fail-closed SOC-banded EV charge acceptance reference.
//!
//! The model keeps three energy boundaries distinct:
//! EVSE AC input -> DC connector output -> energy stored in the battery.
//! It is a deterministic reference evaluator, not a live charger controller,
//! electrochemical model, certification tool or field-performance claim.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const BASIS_POINTS: u128 = 10_000;
const MS_PER_MWH_PER_W: u128 = 3_600;
const MAX_CURVE_BANDS: usize = 1_000;
const MAX_EVIDENCE_RECORDS: usize = 64;
const MAX_EVIDENCE_LIMITATIONS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceClass {
    Synthetic,
    ManufacturerPublished,
    ResearchPublished,
    MeasuredLab,
    MeasuredField,
    Derived,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub evidence_id: String,
    pub evidence_class: EvidenceClass,
    pub source_id: String,
    pub source_url: Option<String>,
    pub source_sha256: Option<String>,
    pub limitations: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceBindings {
    pub battery_parameters_evidence_id: String,
    pub charge_curve_evidence_id: String,
    pub temperature_derating_evidence_id: String,
    pub battery_energy_storage_evidence_id: String,
    pub charging_equipment_evidence_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SocAcceptanceBand {
    /// Inclusive lower bound in basis points; 10,000 = 100% SOC.
    pub soc_start_bps: u16,
    /// Exclusive upper bound, except the final band ends at 10,000.
    pub soc_end_bps: u16,
    /// Maximum DC power accepted at the battery pack terminals before temperature derating.
    pub pack_terminal_acceptance_limit_w: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeCurveInput {
    pub schema_version: String,
    pub scenario_id: String,
    /// Pack nameplate capacity at the declared reference condition.
    pub nominal_battery_capacity_wh: u64,
    /// Remaining capacity fraction relative to the reference capacity.
    pub state_of_health_capacity_bps: u16,
    /// Remaining usable-capacity fraction at the declared pack temperature.
    pub temperature_capacity_factor_bps: u16,
    /// Charge-acceptance multiplier at the declared pack temperature.
    pub temperature_acceptance_factor_bps: u16,
    /// Pack temperature in milli-degrees Celsius.
    pub pack_temperature_millideg_c: i32,
    /// SOC is defined against effective electrochemically available capacity
    /// after SOH and temperature-capacity factors.
    pub initial_soc_bps: u16,
    pub target_soc_bps: u16,
    /// Ordered, contiguous, piecewise-constant pack-terminal DC acceptance curve.
    /// It must cover the complete domain [0, 10,000], even for a partial charge.
    pub soc_acceptance_curve: Vec<SocAcceptanceBand>,
    /// AC active-power ceiling at the EVSE inlet.
    pub evse_ac_input_limit_w: u64,
    /// Allocated AC active-power budget at the site point of connection.
    pub site_input_cap_w: u64,
    /// DC active-power ceiling at the vehicle connector.
    pub connector_dc_output_limit_w: u64,
    /// AC EVSE input -> DC connector output efficiency.
    pub ac_to_connector_efficiency_bps: u16,
    /// DC connector output -> DC energy reaching the battery pack terminals.
    pub connector_to_pack_efficiency_bps: u16,
    /// Battery pack-terminal DC energy -> electrochemically stored energy.
    pub pack_to_stored_efficiency_bps: u16,
    pub evidence_bindings: EvidenceBindings,
    pub evidence_records: Vec<Evidence>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowerBottleneck {
    PackTerminalAcceptance,
    ConnectorDcLimit,
    EvseAcInputLimit,
    SiteInputCap,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeBandReport {
    pub curve_band_index: usize,
    pub soc_start_bps: u16,
    pub soc_end_bps: u16,
    pub pack_terminal_acceptance_before_temperature_w: u64,
    pub pack_terminal_acceptance_after_temperature_w: u64,
    pub battery_stored_power_w: u64,
    pub pack_terminal_input_power_w: u64,
    pub connector_dc_output_power_w: u64,
    pub evse_ac_input_power_w: u64,
    /// Conservative duration rounded upward to the next millisecond.
    pub duration_ms: u64,
    /// Energy quantities are based on the exact requested SOC-band transition;
    /// duration rounding does not silently increase the target battery SOC.
    pub battery_stored_energy_mwh: u64,
    pub pack_terminal_energy_mwh: u64,
    pub connector_energy_mwh: u64,
    pub evse_input_energy_mwh: u64,
    pub pack_conversion_loss_mwh: u64,
    pub connector_to_pack_conversion_loss_mwh: u64,
    pub evse_conversion_loss_mwh: u64,
    pub bottlenecks: Vec<PowerBottleneck>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChargeCurveDisposition {
    Feasible,
    NoEnergyRequired,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeCurveReport {
    pub schema_version: String,
    pub scenario_id: String,
    pub disposition: ChargeCurveDisposition,
    pub pack_temperature_millideg_c: i32,
    pub effective_battery_capacity_wh: u64,
    pub initial_soc_bps: u16,
    pub target_soc_bps: u16,
    pub initial_stored_energy_mwh: u64,
    pub target_stored_energy_mwh: u64,
    pub requested_stored_energy_mwh: u64,
    pub total_duration_ms: u64,
    pub total_battery_stored_energy_mwh: u64,
    pub total_pack_terminal_energy_mwh: u64,
    pub total_connector_energy_mwh: u64,
    pub total_evse_input_energy_mwh: u64,
    pub total_pack_conversion_loss_mwh: u64,
    pub total_connector_to_pack_conversion_loss_mwh: u64,
    pub total_evse_conversion_loss_mwh: u64,
    pub bands: Vec<ChargeBandReport>,
    pub evidence_bindings: EvidenceBindings,
    pub evidence_records: Vec<Evidence>,
    pub claim_ceiling: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChargeCurveError {
    InvalidJson(String),
    UnsupportedSchemaVersion(String),
    EmptyScenarioId,
    InvalidNominalCapacity,
    InvalidDeratingFactor(&'static str),
    InvalidTemperature,
    InvalidSocRange,
    EmptyCurve,
    TooManyCurveBands,
    CurveDoesNotStartAtZero,
    CurveDoesNotEndAtFullSoc,
    InvalidCurveBand(usize),
    CurveGapOrOverlap {
        band_index: usize,
        expected_start_bps: u16,
        actual_start_bps: u16,
    },
    ZeroPackTerminalAcceptance(usize),
    InvalidPowerLimit(&'static str),
    InvalidEfficiency(&'static str),
    EmptyEvidenceRecords,
    EmptyEvidenceId,
    TooManyEvidenceRecords,
    DuplicateEvidenceId(String),
    EmptyEvidenceSource,
    EmptyEvidenceLimitations,
    InvalidEvidenceBinding(&'static str),
    UnknownEvidenceBinding {
        binding: &'static str,
        evidence_id: String,
    },
    TooManyEvidenceLimitations,
    InvalidEvidenceUrl,
    InvalidEvidenceSha256,
    EffectiveCapacityRoundedToZero,
    NoFeasibleChargePower(usize),
    ArithmeticOverflow(&'static str),
}

impl std::fmt::Display for ChargeCurveError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for ChargeCurveError {}

fn checked_u64(value: u128, label: &'static str) -> Result<u64, ChargeCurveError> {
    u64::try_from(value).map_err(|_| ChargeCurveError::ArithmeticOverflow(label))
}

fn ceil_div(numerator: u128, denominator: u128) -> Result<u128, ChargeCurveError> {
    if denominator == 0 {
        return Err(ChargeCurveError::ArithmeticOverflow("division by zero"));
    }
    let adjusted = numerator
        .checked_add(denominator - 1)
        .ok_or(ChargeCurveError::ArithmeticOverflow("ceiling division"))?;
    Ok(adjusted / denominator)
}

fn mul_div_floor(
    left: u128,
    right: u128,
    denominator: u128,
    label: &'static str,
) -> Result<u128, ChargeCurveError> {
    left.checked_mul(right)
        .ok_or(ChargeCurveError::ArithmeticOverflow(label))
        .map(|product| product / denominator)
}

fn validate_factor(value: u16, label: &'static str) -> Result<(), ChargeCurveError> {
    if value == 0 || u128::from(value) > BASIS_POINTS {
        return Err(ChargeCurveError::InvalidDeratingFactor(label));
    }
    Ok(())
}

fn validate_input(input: &ChargeCurveInput) -> Result<u64, ChargeCurveError> {
    if input.schema_version != "ev-charge-curve-scenario-v0.1" {
        return Err(ChargeCurveError::UnsupportedSchemaVersion(
            input.schema_version.clone(),
        ));
    }
    if input.scenario_id.trim().is_empty() {
        return Err(ChargeCurveError::EmptyScenarioId);
    }
    if input.nominal_battery_capacity_wh == 0 {
        return Err(ChargeCurveError::InvalidNominalCapacity);
    }
    validate_factor(
        input.state_of_health_capacity_bps,
        "state_of_health_capacity_bps",
    )?;
    validate_factor(
        input.temperature_capacity_factor_bps,
        "temperature_capacity_factor_bps",
    )?;
    validate_factor(
        input.temperature_acceptance_factor_bps,
        "temperature_acceptance_factor_bps",
    )?;
    if !(-60_000..=100_000).contains(&input.pack_temperature_millideg_c) {
        return Err(ChargeCurveError::InvalidTemperature);
    }
    if input.initial_soc_bps > 10_000
        || input.target_soc_bps > 10_000
        || input.target_soc_bps < input.initial_soc_bps
    {
        return Err(ChargeCurveError::InvalidSocRange);
    }
    if input.soc_acceptance_curve.is_empty() {
        return Err(ChargeCurveError::EmptyCurve);
    }
    if input.soc_acceptance_curve.len() > MAX_CURVE_BANDS {
        return Err(ChargeCurveError::TooManyCurveBands);
    }
    if input.soc_acceptance_curve[0].soc_start_bps != 0 {
        return Err(ChargeCurveError::CurveDoesNotStartAtZero);
    }
    if input
        .soc_acceptance_curve
        .last()
        .map(|band| band.soc_end_bps)
        != Some(10_000)
    {
        return Err(ChargeCurveError::CurveDoesNotEndAtFullSoc);
    }
    let mut expected_start = 0_u16;
    for (index, band) in input.soc_acceptance_curve.iter().enumerate() {
        if band.soc_start_bps != expected_start {
            return Err(ChargeCurveError::CurveGapOrOverlap {
                band_index: index,
                expected_start_bps: expected_start,
                actual_start_bps: band.soc_start_bps,
            });
        }
        if band.soc_start_bps >= band.soc_end_bps || band.soc_end_bps > 10_000 {
            return Err(ChargeCurveError::InvalidCurveBand(index));
        }
        if band.pack_terminal_acceptance_limit_w == 0 {
            return Err(ChargeCurveError::ZeroPackTerminalAcceptance(index));
        }
        expected_start = band.soc_end_bps;
    }

    for (value, label) in [
        (input.evse_ac_input_limit_w, "evse_ac_input_limit_w"),
        (input.site_input_cap_w, "site_input_cap_w"),
        (
            input.connector_dc_output_limit_w,
            "connector_dc_output_limit_w",
        ),
    ] {
        if value == 0 {
            return Err(ChargeCurveError::InvalidPowerLimit(label));
        }
    }
    for (value, label) in [
        (
            input.ac_to_connector_efficiency_bps,
            "ac_to_connector_efficiency_bps",
        ),
        (
            input.connector_to_pack_efficiency_bps,
            "connector_to_pack_efficiency_bps",
        ),
        (
            input.pack_to_stored_efficiency_bps,
            "pack_to_stored_efficiency_bps",
        ),
    ] {
        if value == 0 || u128::from(value) > BASIS_POINTS {
            return Err(ChargeCurveError::InvalidEfficiency(label));
        }
    }

    if input.evidence_records.is_empty() {
        return Err(ChargeCurveError::EmptyEvidenceRecords);
    }
    if input.evidence_records.len() > MAX_EVIDENCE_RECORDS {
        return Err(ChargeCurveError::TooManyEvidenceRecords);
    }
    let mut evidence_ids = BTreeSet::new();
    for evidence in &input.evidence_records {
        if evidence.evidence_id.trim().is_empty() {
            return Err(ChargeCurveError::EmptyEvidenceId);
        }
        if !evidence_ids.insert(evidence.evidence_id.clone()) {
            return Err(ChargeCurveError::DuplicateEvidenceId(
                evidence.evidence_id.clone(),
            ));
        }
        if evidence.source_id.trim().is_empty() {
            return Err(ChargeCurveError::EmptyEvidenceSource);
        }
        if evidence.limitations.is_empty() {
            return Err(ChargeCurveError::EmptyEvidenceLimitations);
        }
        if evidence.limitations.len() > MAX_EVIDENCE_LIMITATIONS {
            return Err(ChargeCurveError::TooManyEvidenceLimitations);
        }
        if evidence
            .limitations
            .iter()
            .any(|item| item.trim().is_empty())
        {
            return Err(ChargeCurveError::EmptyEvidenceLimitations);
        }
        if let Some(url) = &evidence.source_url {
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err(ChargeCurveError::InvalidEvidenceUrl);
            }
        }
        if let Some(digest) = &evidence.source_sha256 {
            if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(ChargeCurveError::InvalidEvidenceSha256);
            }
        }
    }

    for (binding, evidence_id) in [
        (
            "battery_parameters_evidence_id",
            &input.evidence_bindings.battery_parameters_evidence_id,
        ),
        (
            "charge_curve_evidence_id",
            &input.evidence_bindings.charge_curve_evidence_id,
        ),
        (
            "temperature_derating_evidence_id",
            &input.evidence_bindings.temperature_derating_evidence_id,
        ),
        (
            "battery_energy_storage_evidence_id",
            &input.evidence_bindings.battery_energy_storage_evidence_id,
        ),
        (
            "charging_equipment_evidence_id",
            &input.evidence_bindings.charging_equipment_evidence_id,
        ),
    ] {
        if evidence_id.trim().is_empty() {
            return Err(ChargeCurveError::InvalidEvidenceBinding(binding));
        }
        if !evidence_ids.contains(evidence_id) {
            return Err(ChargeCurveError::UnknownEvidenceBinding {
                binding,
                evidence_id: evidence_id.clone(),
            });
        }
    }

    let effective_capacity = mul_div_floor(
        u128::from(input.nominal_battery_capacity_wh),
        u128::from(input.state_of_health_capacity_bps),
        BASIS_POINTS,
        "SOH capacity",
    )?;
    let effective_capacity = mul_div_floor(
        effective_capacity,
        u128::from(input.temperature_capacity_factor_bps),
        BASIS_POINTS,
        "temperature-adjusted capacity",
    )?;
    let effective_capacity = checked_u64(effective_capacity, "effective capacity")?;
    if effective_capacity == 0 {
        return Err(ChargeCurveError::EffectiveCapacityRoundedToZero);
    }
    Ok(effective_capacity)
}

fn power_required_at_stored_energy_boundary(
    stored_battery_power_w: u64,
    pack_to_stored_efficiency_bps: u16,
    connector_to_pack_efficiency_bps: u16,
    ac_to_connector_efficiency_bps: u16,
) -> Result<(u128, u128, u128), ChargeCurveError> {
    let pack_terminal_power = ceil_div(
        u128::from(stored_battery_power_w) * BASIS_POINTS,
        u128::from(pack_to_stored_efficiency_bps),
    )?;
    let connector_power = ceil_div(
        pack_terminal_power * BASIS_POINTS,
        u128::from(connector_to_pack_efficiency_bps),
    )?;
    let evse_power = ceil_div(
        connector_power * BASIS_POINTS,
        u128::from(ac_to_connector_efficiency_bps),
    )?;
    Ok((pack_terminal_power, connector_power, evse_power))
}

fn max_stored_power_under_limits(
    maximum_stored_power_w: u64,
    pack_terminal_limit_w: u64,
    connector_limit_w: u64,
    evse_limit_w: u64,
    pack_to_stored_efficiency_bps: u16,
    connector_to_pack_efficiency_bps: u16,
    ac_to_connector_efficiency_bps: u16,
) -> Result<u64, ChargeCurveError> {
    let mut low = 0_u64;
    let mut high = maximum_stored_power_w;
    while low < high {
        let midpoint = low + (high - low).div_ceil(2);
        let (pack_terminal_w, connector_w, evse_w) = power_required_at_stored_energy_boundary(
            midpoint,
            pack_to_stored_efficiency_bps,
            connector_to_pack_efficiency_bps,
            ac_to_connector_efficiency_bps,
        )?;
        if pack_terminal_w <= u128::from(pack_terminal_limit_w)
            && connector_w <= u128::from(connector_limit_w)
            && evse_w <= u128::from(evse_limit_w)
        {
            low = midpoint;
        } else {
            high = midpoint - 1;
        }
    }
    Ok(low)
}

fn battery_energy_at_soc_mwh(
    effective_capacity_wh: u64,
    soc_bps: u16,
) -> Result<u64, ChargeCurveError> {
    // One basis point of SOC corresponds to 0.1 mWh per Wh of capacity.
    // Floor each absolute SOC boundary, then difference boundaries so all
    // adjacent bands reconcile exactly to the session's requested energy.
    let numerator = u128::from(effective_capacity_wh)
        .checked_mul(u128::from(soc_bps))
        .ok_or(ChargeCurveError::ArithmeticOverflow("battery energy mWh"))?;
    checked_u64(numerator / 10, "battery energy mWh")
}

fn duration_ms_for_energy(energy_mwh: u64, battery_power_w: u64) -> Result<u64, ChargeCurveError> {
    let duration = ceil_div(
        u128::from(energy_mwh)
            .checked_mul(MS_PER_MWH_PER_W)
            .ok_or(ChargeCurveError::ArithmeticOverflow("duration numerator"))?,
        u128::from(battery_power_w),
    )?;
    checked_u64(duration, "duration milliseconds")
}

fn stage_energy_mwh(
    stored_battery_energy_mwh: u64,
    pack_to_stored_efficiency_bps: u16,
    connector_to_pack_efficiency_bps: u16,
    ac_to_connector_efficiency_bps: u16,
) -> Result<(u64, u64, u64), ChargeCurveError> {
    let pack_terminal = ceil_div(
        u128::from(stored_battery_energy_mwh) * BASIS_POINTS,
        u128::from(pack_to_stored_efficiency_bps),
    )?;
    let connector = ceil_div(
        pack_terminal * BASIS_POINTS,
        u128::from(connector_to_pack_efficiency_bps),
    )?;
    let evse = ceil_div(
        connector * BASIS_POINTS,
        u128::from(ac_to_connector_efficiency_bps),
    )?;
    Ok((
        checked_u64(pack_terminal, "pack-terminal energy mWh")?,
        checked_u64(connector, "connector energy mWh")?,
        checked_u64(evse, "EVSE energy mWh")?,
    ))
}

fn ordered_evidence_records(input: &ChargeCurveInput) -> Vec<Evidence> {
    let mut records = input.evidence_records.clone();
    records.sort_by(|left, right| left.evidence_id.cmp(&right.evidence_id));
    records
}

fn evaluate_validated(
    input: &ChargeCurveInput,
    effective_capacity_wh: u64,
) -> Result<ChargeCurveReport, ChargeCurveError> {
    let evidence_records = ordered_evidence_records(input);
    let initial_energy_mwh =
        battery_energy_at_soc_mwh(effective_capacity_wh, input.initial_soc_bps)?;
    let target_energy_mwh = battery_energy_at_soc_mwh(effective_capacity_wh, input.target_soc_bps)?;
    let requested_energy_mwh = target_energy_mwh
        .checked_sub(initial_energy_mwh)
        .ok_or(ChargeCurveError::ArithmeticOverflow("requested energy"))?;

    if requested_energy_mwh == 0 {
        return Ok(ChargeCurveReport {
            schema_version: input.schema_version.clone(),
            scenario_id: input.scenario_id.clone(),
            disposition: ChargeCurveDisposition::NoEnergyRequired,
            pack_temperature_millideg_c: input.pack_temperature_millideg_c,
            effective_battery_capacity_wh: effective_capacity_wh,
            initial_soc_bps: input.initial_soc_bps,
            target_soc_bps: input.target_soc_bps,
            initial_stored_energy_mwh: initial_energy_mwh,
            target_stored_energy_mwh: target_energy_mwh,
            requested_stored_energy_mwh: 0,
            total_duration_ms: 0,
            total_battery_stored_energy_mwh: 0,
            total_pack_terminal_energy_mwh: 0,
            total_connector_energy_mwh: 0,
            total_evse_input_energy_mwh: 0,
            total_pack_conversion_loss_mwh: 0,
            total_connector_to_pack_conversion_loss_mwh: 0,
            total_evse_conversion_loss_mwh: 0,
            bands: Vec::new(),
            evidence_bindings: input.evidence_bindings.clone(),
            evidence_records: evidence_records.clone(),
            claim_ceiling: concat!(
                "Deterministic model output for the declared evidence and constraints only; ",
                "not a measured charging-performance or safety claim."
            )
            .to_owned(),
        });
    }

    let mut report_bands = Vec::new();
    let mut total_duration_ms = 0_u64;
    let mut total_stored_battery = 0_u64;
    let mut total_pack_terminal = 0_u64;
    let mut total_connector = 0_u64;
    let mut total_evse = 0_u64;
    let mut total_pack_loss = 0_u64;
    let mut total_connector_to_pack_loss = 0_u64;
    let mut total_evse_loss = 0_u64;

    for (index, band) in input.soc_acceptance_curve.iter().enumerate() {
        let start = band.soc_start_bps.max(input.initial_soc_bps);
        let end = band.soc_end_bps.min(input.target_soc_bps);
        if start >= end {
            continue;
        }

        let pack_terminal_acceptance_after_temperature = checked_u64(
            mul_div_floor(
                u128::from(band.pack_terminal_acceptance_limit_w),
                u128::from(input.temperature_acceptance_factor_bps),
                BASIS_POINTS,
                "temperature acceptance derating",
            )?,
            "temperature-derated pack-terminal acceptance",
        )?;
        let maximum_stored_power_from_curve = checked_u64(
            mul_div_floor(
                u128::from(pack_terminal_acceptance_after_temperature),
                u128::from(input.pack_to_stored_efficiency_bps),
                BASIS_POINTS,
                "pack-terminal to stored-power conversion",
            )?,
            "maximum stored battery power",
        )?;

        let pack_cap = max_stored_power_under_limits(
            maximum_stored_power_from_curve,
            pack_terminal_acceptance_after_temperature,
            u64::MAX,
            u64::MAX,
            input.pack_to_stored_efficiency_bps,
            input.connector_to_pack_efficiency_bps,
            input.ac_to_connector_efficiency_bps,
        )?;
        let connector_cap = max_stored_power_under_limits(
            maximum_stored_power_from_curve,
            u64::MAX,
            input.connector_dc_output_limit_w,
            u64::MAX,
            input.pack_to_stored_efficiency_bps,
            input.connector_to_pack_efficiency_bps,
            input.ac_to_connector_efficiency_bps,
        )?;
        let evse_cap = max_stored_power_under_limits(
            maximum_stored_power_from_curve,
            u64::MAX,
            u64::MAX,
            input.evse_ac_input_limit_w,
            input.pack_to_stored_efficiency_bps,
            input.connector_to_pack_efficiency_bps,
            input.ac_to_connector_efficiency_bps,
        )?;
        let site_cap = max_stored_power_under_limits(
            maximum_stored_power_from_curve,
            u64::MAX,
            u64::MAX,
            input.site_input_cap_w,
            input.pack_to_stored_efficiency_bps,
            input.connector_to_pack_efficiency_bps,
            input.ac_to_connector_efficiency_bps,
        )?;

        let actual_stored_battery_power = maximum_stored_power_from_curve
            .min(pack_cap)
            .min(connector_cap)
            .min(evse_cap)
            .min(site_cap);
        if actual_stored_battery_power == 0 {
            return Err(ChargeCurveError::NoFeasibleChargePower(index));
        }

        let (pack_terminal_power, connector_power, evse_power) =
            power_required_at_stored_energy_boundary(
                actual_stored_battery_power,
                input.pack_to_stored_efficiency_bps,
                input.connector_to_pack_efficiency_bps,
                input.ac_to_connector_efficiency_bps,
            )?;
        if pack_terminal_power > u128::from(pack_terminal_acceptance_after_temperature)
            || connector_power > u128::from(input.connector_dc_output_limit_w)
            || evse_power > u128::from(input.evse_ac_input_limit_w)
            || evse_power > u128::from(input.site_input_cap_w)
        {
            return Err(ChargeCurveError::NoFeasibleChargePower(index));
        }

        // Determine bottlenecks from the physical boundary value, not from a
        // capped search result that may equal the curve maximum without binding.
        let mut bottlenecks = Vec::new();
        if pack_terminal_power == u128::from(pack_terminal_acceptance_after_temperature) {
            bottlenecks.push(PowerBottleneck::PackTerminalAcceptance);
        }
        if connector_power == u128::from(input.connector_dc_output_limit_w) {
            bottlenecks.push(PowerBottleneck::ConnectorDcLimit);
        }
        if evse_power == u128::from(input.evse_ac_input_limit_w) {
            bottlenecks.push(PowerBottleneck::EvseAcInputLimit);
        }
        if evse_power == u128::from(input.site_input_cap_w) {
            bottlenecks.push(PowerBottleneck::SiteInputCap);
        }

        let band_start_energy = battery_energy_at_soc_mwh(effective_capacity_wh, start)?;
        let band_end_energy = battery_energy_at_soc_mwh(effective_capacity_wh, end)?;
        let band_stored_energy = band_end_energy.checked_sub(band_start_energy).ok_or(
            ChargeCurveError::ArithmeticOverflow("SOC-band stored energy"),
        )?;
        let (band_pack_terminal_energy, band_connector_energy, band_evse_energy) =
            stage_energy_mwh(
                band_stored_energy,
                input.pack_to_stored_efficiency_bps,
                input.connector_to_pack_efficiency_bps,
                input.ac_to_connector_efficiency_bps,
            )?;
        let band_duration =
            duration_ms_for_energy(band_stored_energy, actual_stored_battery_power)?;
        let band_pack_loss = band_pack_terminal_energy
            .checked_sub(band_stored_energy)
            .ok_or(ChargeCurveError::ArithmeticOverflow("pack conversion loss"))?;
        let band_connector_to_pack_loss = band_connector_energy
            .checked_sub(band_pack_terminal_energy)
            .ok_or(ChargeCurveError::ArithmeticOverflow(
                "connector-to-pack conversion loss",
            ))?;
        let band_evse_loss = band_evse_energy
            .checked_sub(band_connector_energy)
            .ok_or(ChargeCurveError::ArithmeticOverflow("EVSE conversion loss"))?;

        total_duration_ms = total_duration_ms
            .checked_add(band_duration)
            .ok_or(ChargeCurveError::ArithmeticOverflow("total duration"))?;
        total_stored_battery = total_stored_battery.checked_add(band_stored_energy).ok_or(
            ChargeCurveError::ArithmeticOverflow("total stored battery energy"),
        )?;
        total_pack_terminal = total_pack_terminal
            .checked_add(band_pack_terminal_energy)
            .ok_or(ChargeCurveError::ArithmeticOverflow(
                "total pack-terminal energy",
            ))?;
        total_connector = total_connector.checked_add(band_connector_energy).ok_or(
            ChargeCurveError::ArithmeticOverflow("total connector energy"),
        )?;
        total_evse = total_evse
            .checked_add(band_evse_energy)
            .ok_or(ChargeCurveError::ArithmeticOverflow("total EVSE energy"))?;
        total_pack_loss = total_pack_loss.checked_add(band_pack_loss).ok_or(
            ChargeCurveError::ArithmeticOverflow("total pack conversion loss"),
        )?;
        total_connector_to_pack_loss = total_connector_to_pack_loss
            .checked_add(band_connector_to_pack_loss)
            .ok_or(ChargeCurveError::ArithmeticOverflow(
                "total connector-to-pack loss",
            ))?;
        total_evse_loss = total_evse_loss
            .checked_add(band_evse_loss)
            .ok_or(ChargeCurveError::ArithmeticOverflow("total EVSE loss"))?;

        report_bands.push(ChargeBandReport {
            curve_band_index: index,
            soc_start_bps: start,
            soc_end_bps: end,
            pack_terminal_acceptance_before_temperature_w: band.pack_terminal_acceptance_limit_w,
            pack_terminal_acceptance_after_temperature_w,
            battery_stored_power_w: actual_stored_battery_power,
            pack_terminal_input_power_w: checked_u64(
                pack_terminal_power,
                "pack-terminal input power",
            )?,
            connector_dc_output_power_w: checked_u64(connector_power, "connector output power")?,
            evse_ac_input_power_w: checked_u64(evse_power, "EVSE input power")?,
            duration_ms: band_duration,
            battery_stored_energy_mwh: band_stored_energy,
            pack_terminal_energy_mwh: band_pack_terminal_energy,
            connector_energy_mwh: band_connector_energy,
            evse_input_energy_mwh: band_evse_energy,
            pack_conversion_loss_mwh: band_pack_loss,
            connector_to_pack_conversion_loss_mwh: band_connector_to_pack_loss,
            evse_conversion_loss_mwh: band_evse_loss,
            bottlenecks,
        });
    }

    if total_stored_battery != requested_energy_mwh
        || total_pack_terminal
            != total_stored_battery.checked_add(total_pack_loss).ok_or(
                ChargeCurveError::ArithmeticOverflow("pack energy reconciliation"),
            )?
        || total_connector
            != total_pack_terminal
                .checked_add(total_connector_to_pack_loss)
                .ok_or(ChargeCurveError::ArithmeticOverflow(
                    "connector-to-pack energy reconciliation",
                ))?
        || total_evse
            != total_connector.checked_add(total_evse_loss).ok_or(
                ChargeCurveError::ArithmeticOverflow("EVSE energy reconciliation"),
            )?
    {
        return Err(ChargeCurveError::ArithmeticOverflow(
            "energy reconciliation",
        ));
    }

    Ok(ChargeCurveReport {
        schema_version: input.schema_version.clone(),
        scenario_id: input.scenario_id.clone(),
        disposition: ChargeCurveDisposition::Feasible,
        pack_temperature_millideg_c: input.pack_temperature_millideg_c,
        effective_battery_capacity_wh: effective_capacity_wh,
        initial_soc_bps: input.initial_soc_bps,
        target_soc_bps: input.target_soc_bps,
        initial_stored_energy_mwh: initial_energy_mwh,
        target_stored_energy_mwh: target_energy_mwh,
        requested_stored_energy_mwh: requested_energy_mwh,
        total_duration_ms,
        total_battery_stored_energy_mwh: total_stored_battery,
        total_pack_terminal_energy_mwh: total_pack_terminal,
        total_connector_energy_mwh: total_connector,
        total_evse_input_energy_mwh: total_evse,
        total_pack_conversion_loss_mwh: total_pack_loss,
        total_connector_to_pack_conversion_loss_mwh: total_connector_to_pack_loss,
        total_evse_conversion_loss_mwh: total_evse_loss,
        bands: report_bands,
        evidence_bindings: input.evidence_bindings.clone(),
        evidence_records,
        claim_ceiling: concat!(
            "Model result for the declared curve, derating factors, limits and evidence only; ",
            "not measured charging performance, battery life, safety or certification."
        )
        .to_owned(),
    })
}

pub fn evaluate(input: &ChargeCurveInput) -> Result<ChargeCurveReport, ChargeCurveError> {
    let effective_capacity_wh = validate_input(input)?;
    evaluate_validated(input, effective_capacity_wh)
}

pub fn evaluate_json(input: &str) -> Result<ChargeCurveReport, ChargeCurveError> {
    let parsed: ChargeCurveInput = serde_json::from_str(input)
        .map_err(|error| ChargeCurveError::InvalidJson(error.to_string()))?;
    evaluate(&parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_input() -> ChargeCurveInput {
        ChargeCurveInput {
            schema_version: "ev-charge-curve-scenario-v0.1".to_owned(),
            scenario_id: "synthetic-100kwh-warm-pack".to_owned(),
            nominal_battery_capacity_wh: 100_000,
            state_of_health_capacity_bps: 10_000,
            temperature_capacity_factor_bps: 10_000,
            temperature_acceptance_factor_bps: 10_000,
            pack_temperature_millideg_c: 25_000,
            initial_soc_bps: 2_000,
            target_soc_bps: 9_000,
            soc_acceptance_curve: vec![
                SocAcceptanceBand {
                    soc_start_bps: 0,
                    soc_end_bps: 5_000,
                    pack_terminal_acceptance_limit_w: 150_000,
                },
                SocAcceptanceBand {
                    soc_start_bps: 5_000,
                    soc_end_bps: 8_000,
                    pack_terminal_acceptance_limit_w: 100_000,
                },
                SocAcceptanceBand {
                    soc_start_bps: 8_000,
                    soc_end_bps: 10_000,
                    pack_terminal_acceptance_limit_w: 60_000,
                },
            ],
            evse_ac_input_limit_w: 120_000,
            site_input_cap_w: 120_000,
            connector_dc_output_limit_w: 150_000,
            ac_to_connector_efficiency_bps: 9_500,
            connector_to_pack_efficiency_bps: 9_900,
            pack_to_stored_efficiency_bps: 9_800,
            evidence_bindings: EvidenceBindings {
                battery_parameters_evidence_id: "battery-parameters".to_owned(),
                charge_curve_evidence_id: "charge-curve".to_owned(),
                temperature_derating_evidence_id: "temperature-derating".to_owned(),
                battery_energy_storage_evidence_id: "battery-energy-storage".to_owned(),
                charging_equipment_evidence_id: "charging-equipment".to_owned(),
            },
            evidence_records: vec![
                Evidence {
                    evidence_id: "battery-parameters".to_owned(),
                    evidence_class: EvidenceClass::Synthetic,
                    source_id: "SYNTHETIC-CAPACITY-001".to_owned(),
                    source_url: None,
                    source_sha256: None,
                    limitations: vec!["Synthetic nameplate capacity and SOH inputs.".to_owned()],
                },
                Evidence {
                    evidence_id: "charge-curve".to_owned(),
                    evidence_class: EvidenceClass::Synthetic,
                    source_id: "SYNTHETIC-CURVE-001".to_owned(),
                    source_url: None,
                    source_sha256: None,
                    limitations: vec![
                        "Synthetic SOC acceptance curve; not a manufacturer or measured ",
                        "battery curve.".to_owned(),
                    ],
                },
                Evidence {
                    evidence_id: "temperature-derating".to_owned(),
                    evidence_class: EvidenceClass::Synthetic,
                    source_id: "SYNTHETIC-TEMPERATURE-001".to_owned(),
                    source_url: None,
                    source_sha256: None,
                    limitations: vec![
                        "Synthetic pack temperature and static derating factors.".to_owned(),
                    ],
                },
                Evidence {
                    evidence_id: "battery-energy-storage".to_owned(),
                    evidence_class: EvidenceClass::Synthetic,
                    source_id: "SYNTHETIC-PACK-STORAGE-001".to_owned(),
                    source_url: None,
                    source_sha256: None,
                    limitations: vec![
                        "Synthetic pack-terminal-to-stored-energy efficiency.".to_owned(),
                    ],
                },
                Evidence {
                    evidence_id: "charging-equipment".to_owned(),
                    evidence_class: EvidenceClass::Synthetic,
                    source_id: "SYNTHETIC-EQUIPMENT-001".to_owned(),
                    source_url: None,
                    source_sha256: None,
                    limitations: vec![
                        "Synthetic EVSE, connector, site limits and conversion efficiencies."
                            .to_owned(),
                    ],
                },
            ],
        }
    }

    #[test]
    fn hand_calculable_curve_crosses_three_soc_bands() {
        let report = evaluate(&synthetic_input()).unwrap();
        assert_eq!(report.disposition, ChargeCurveDisposition::Feasible);
        assert_eq!(report.effective_battery_capacity_wh, 100_000);
        assert_eq!(report.requested_stored_energy_mwh, 70_000_000);
        assert_eq!(report.bands.len(), 3);
        assert_eq!(report.bands[0].soc_start_bps, 2_000);
        assert_eq!(report.bands[0].soc_end_bps, 5_000);
        assert_eq!(report.bands[0].battery_stored_power_w, 110_602);
        assert_eq!(report.bands[0].pack_terminal_input_power_w, 112_860);
        assert_eq!(report.bands[0].connector_dc_output_power_w, 114_000);
        assert_eq!(report.bands[0].evse_ac_input_power_w, 120_000);
        assert_eq!(
            report.bands[0].bottlenecks,
            vec![
                PowerBottleneck::EvseAcInputLimit,
                PowerBottleneck::SiteInputCap
            ]
        );
        assert_eq!(report.bands[1].battery_stored_power_w, 98_000);
        assert_eq!(
            report.bands[1].bottlenecks,
            vec![PowerBottleneck::PackTerminalAcceptance]
        );
        assert_eq!(report.bands[2].battery_stored_power_w, 58_800);
        assert_eq!(
            report.bands[2].bottlenecks,
            vec![PowerBottleneck::PackTerminalAcceptance]
        );
        assert_eq!(report.bands[0].duration_ms, 976_475);
        assert_eq!(report.bands[1].duration_ms, 1_102_041);
        assert_eq!(report.bands[2].duration_ms, 612_245);
        assert_eq!(report.total_duration_ms, 2_690_761);
        assert_eq!(report.total_battery_stored_energy_mwh, 70_000_000);
        assert_eq!(report.total_pack_terminal_energy_mwh, 71_428_572);
        assert_eq!(report.total_connector_energy_mwh, 72_150_074);
        assert_eq!(report.total_evse_input_energy_mwh, 75_947_448);
        assert_eq!(report.total_pack_conversion_loss_mwh, 1_428_572);
        assert_eq!(report.total_connector_to_pack_conversion_loss_mwh, 721_502);
        assert_eq!(report.total_evse_conversion_loss_mwh, 3_797_374);
        assert_eq!(
            report.total_pack_terminal_energy_mwh,
            report.total_battery_stored_energy_mwh + report.total_pack_conversion_loss_mwh
        );
        assert_eq!(
            report.total_connector_energy_mwh,
            report.total_pack_terminal_energy_mwh
                + report.total_connector_to_pack_conversion_loss_mwh
        );
        assert_eq!(
            report.total_evse_input_energy_mwh,
            report.total_connector_energy_mwh + report.total_evse_conversion_loss_mwh
        );
    }

    #[test]
    fn health_and_temperature_capacity_factors_reduce_effective_capacity() {
        let mut input = synthetic_input();
        input.state_of_health_capacity_bps = 9_000;
        input.temperature_capacity_factor_bps = 8_000;
        let report = evaluate(&input).unwrap();
        assert_eq!(report.effective_battery_capacity_wh, 72_000);
        assert_eq!(report.requested_stored_energy_mwh, 50_400_000);
    }

    #[test]
    fn temperature_acceptance_derating_cannot_make_charge_faster() {
        let base = evaluate(&synthetic_input()).unwrap();
        let mut derated = synthetic_input();
        derated.temperature_acceptance_factor_bps = 7_000;
        let derated_report = evaluate(&derated).unwrap();
        assert!(derated_report.total_duration_ms >= base.total_duration_ms);
        for (base_band, derated_band) in base.bands.iter().zip(&derated_report.bands) {
            assert!(derated_band.battery_stored_power_w <= base_band.battery_stored_power_w);
        }
    }

    #[test]
    fn tighter_site_input_cap_cannot_make_charge_faster() {
        let base = evaluate(&synthetic_input()).unwrap();
        let mut limited = synthetic_input();
        limited.site_input_cap_w = 60_000;
        let limited_report = evaluate(&limited).unwrap();
        assert!(limited_report.total_duration_ms >= base.total_duration_ms);
        assert!(
            limited_report
                .bands
                .iter()
                .all(|band| band.evse_ac_input_power_w <= 60_000)
        );
    }

    #[test]
    fn tighter_port_limit_cannot_make_charge_faster() {
        let base = evaluate(&synthetic_input()).unwrap();
        let mut limited = synthetic_input();
        limited.connector_dc_output_limit_w = 80_000;
        let report = evaluate(&limited).unwrap();
        assert!(report.total_duration_ms >= base.total_duration_ms);
        assert!(
            report
                .bands
                .iter()
                .all(|band| band.connector_dc_output_power_w <= 80_000)
        );
    }

    #[test]
    fn severe_curve_taper_cannot_make_charge_faster() {
        let base = evaluate(&synthetic_input()).unwrap();
        let mut tapered = synthetic_input();
        tapered.soc_acceptance_curve[2].pack_terminal_acceptance_limit_w = 30_000;
        let report = evaluate(&tapered).unwrap();
        assert!(report.total_duration_ms >= base.total_duration_ms);
    }

    #[test]
    fn curve_must_cover_full_soc_domain() {
        let mut input = synthetic_input();
        input.soc_acceptance_curve[0].soc_start_bps = 100;
        assert_eq!(
            evaluate(&input),
            Err(ChargeCurveError::CurveDoesNotStartAtZero)
        );
    }

    #[test]
    fn gaps_and_overlaps_are_rejected() {
        let mut gap = synthetic_input();
        gap.soc_acceptance_curve[1].soc_start_bps = 5_100;
        assert!(matches!(
            evaluate(&gap),
            Err(ChargeCurveError::CurveGapOrOverlap { band_index: 1, .. })
        ));

        let mut overlap = synthetic_input();
        overlap.soc_acceptance_curve[1].soc_start_bps = 4_900;
        assert!(matches!(
            evaluate(&overlap),
            Err(ChargeCurveError::CurveGapOrOverlap { band_index: 1, .. })
        ));
    }

    #[test]
    fn connector_limit_is_reported_as_the_binding_power_constraint() {
        let mut input = synthetic_input();
        input.connector_dc_output_limit_w = 40_000;
        let report = evaluate(&input).unwrap();
        assert!(report.bands.iter().all(|band| {
            band.bottlenecks
                .contains(&PowerBottleneck::ConnectorDcLimit)
                && band.connector_dc_output_power_w <= 40_000
        }));
    }

    #[test]
    fn site_and_evse_input_limits_are_separately_reported() {
        let mut input = synthetic_input();
        input.site_input_cap_w = 100_000;
        let report = evaluate(&input).unwrap();
        assert!(
            report
                .bands
                .iter()
                .any(|band| { band.bottlenecks.contains(&PowerBottleneck::SiteInputCap) })
        );

        let mut input = synthetic_input();
        input.evse_ac_input_limit_w = 100_000;
        let report = evaluate(&input).unwrap();
        assert!(report.bands.iter().any(|band| {
            band.bottlenecks
                .contains(&PowerBottleneck::EvseAcInputLimit)
        }));
    }

    #[test]
    fn zero_energy_target_returns_a_valid_empty_report() {
        let mut input = synthetic_input();
        input.target_soc_bps = input.initial_soc_bps;
        let report = evaluate(&input).unwrap();
        assert_eq!(report.disposition, ChargeCurveDisposition::NoEnergyRequired);
        assert_eq!(report.total_duration_ms, 0);
        assert!(report.bands.is_empty());
    }

    #[test]
    fn unknown_json_fields_are_rejected() {
        let mut value = serde_json::to_value(synthetic_input()).unwrap();
        value["surprise"] = serde_json::json!(true);
        let error = evaluate_json(&value.to_string()).unwrap_err();
        assert!(matches!(error, ChargeCurveError::InvalidJson(_)));
    }

    #[test]
    fn source_evidence_is_required_and_labelled() {
        let mut input = synthetic_input();
        input.evidence_records[0].source_id.clear();
        assert_eq!(evaluate(&input), Err(ChargeCurveError::EmptyEvidenceSource));
    }

    #[test]
    fn non_positive_derating_and_power_inputs_fail_closed() {
        let mut input = synthetic_input();
        input.temperature_acceptance_factor_bps = 0;
        assert!(matches!(
            evaluate(&input),
            Err(ChargeCurveError::InvalidDeratingFactor(_))
        ));

        let mut input = synthetic_input();
        input.site_input_cap_w = 0;
        assert!(matches!(
            evaluate(&input),
            Err(ChargeCurveError::InvalidPowerLimit("site_input_cap_w"))
        ));
    }

    #[test]
    fn invalid_efficiency_fails_closed() {
        let mut input = synthetic_input();
        input.ac_to_connector_efficiency_bps = 10_001;
        assert!(matches!(
            evaluate(&input),
            Err(ChargeCurveError::InvalidEfficiency(
                "ac_to_connector_efficiency_bps"
            ))
        ));
    }

    #[test]
    fn valid_json_fixture_deserializes_and_evaluates() {
        let input = synthetic_input();
        let serialized = serde_json::to_string(&input).unwrap();
        let report = evaluate_json(&serialized).unwrap();
        assert_eq!(report.requested_stored_energy_mwh, 70_000_000);
        assert_eq!(report.bands.len(), 3);
    }

    #[test]
    fn evidence_record_order_does_not_change_report() {
        let input = synthetic_input();
        let mut permuted = input.clone();
        permuted.evidence_records.reverse();
        assert_eq!(evaluate(&input).unwrap(), evaluate(&permuted).unwrap());
    }

    #[test]
    fn missing_evidence_binding_fails_closed() {
        let mut input = synthetic_input();
        input.evidence_bindings.charge_curve_evidence_id = "unbound-curve".to_owned();
        assert!(matches!(
            evaluate(&input),
            Err(ChargeCurveError::UnknownEvidenceBinding {
                binding: "charge_curve_evidence_id",
                ..
            })
        ));
    }

    #[test]
    fn input_evidence_and_curve_order_are_preserved_in_reports() {
        let input = synthetic_input();
        let report = evaluate(&input).unwrap();
        assert_eq!(report.evidence_records, ordered_evidence_records(&input));
        assert_eq!(report.evidence_bindings, input.evidence_bindings);
        assert_eq!(report.bands[0].curve_band_index, 0);
        assert_eq!(report.bands[1].curve_band_index, 1);
        assert_eq!(report.bands[2].curve_band_index, 2);
    }

    #[test]
    fn zero_acceptance_band_cannot_be_treated_as_free_infinite_time() {
        let mut input = synthetic_input();
        input.soc_acceptance_curve[1].pack_terminal_acceptance_limit_w = 0;
        assert_eq!(
            evaluate(&input),
            Err(ChargeCurveError::ZeroPackTerminalAcceptance(1))
        );
    }
}
