//! Evidence-bound sodium-ion cell measurement admission and accounting.
//!
//! This crate does not model electrochemistry, infer degradation mechanisms,
//! qualify safety, or control a cell. It validates one measured time-series run,
//! computes cell-terminal throughput with checked integer arithmetic, and binds
//! the result to source, calibration, timing and protocol evidence.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

const RUN_SCHEMA_VERSION: &str = "sodium-ion-cell-run/v0.1";
const REPORT_SCHEMA_VERSION: &str = "sodium-ion-cell-report/v0.1";
const MAX_SAMPLES: usize = 200_000;
const MAX_RUN_DURATION_MS: u64 = 315_576_000_000;
const CAPACITY_DENOMINATOR: u128 = 7_200;
const ENERGY_DENOMINATOR: u128 = 21_600_000;
const EFFICIENCY_SCALE: u128 = 1_000_000;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceClass {
    SyntheticFixture,
    ResearchPublished,
    ManufacturerPublished,
    LaboratoryMeasured,
    FieldMeasured,
    Derived,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CathodeFamily {
    LayeredOxide,
    PrussianBlueAnalogue,
    Polyanionic,
    Other,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnodeFamily {
    HardCarbon,
    Other,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CellFormFactor {
    Cylindrical,
    Pouch,
    Prismatic,
    Coin,
    Other,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunType {
    InitialCharacterization,
    CycleAgingCheckup,
    CalendarAgingCheckup,
    PairedChargeDischargeCheckup,
    Hppc,
    ChargeAcceptance,
    ColdCharge,
    Other,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PositiveCurrentIs {
    Charge,
    Discharge,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InterpolationMethod {
    PiecewiseLinearVoltageCurrent,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CalibrationChannel {
    CellVoltage,
    CellCurrent,
    CellTemperature,
    Timebase,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PhaseKind {
    Charge,
    Discharge,
    Rest,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SourceArtifact {
    pub source_id: String,
    pub source_record_id: String,
    pub raw_source_sha256: String,
    pub evidence_class: EvidenceClass,
    pub source_uri: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CellIdentity {
    pub cell_id: String,
    pub manufacturer: Option<String>,
    pub product_model: Option<String>,
    pub lot_id: Option<String>,
    pub form_factor: CellFormFactor,
    pub cathode_family: CathodeFamily,
    pub cathode_description: String,
    pub anode_family: AnodeFamily,
    pub anode_description: String,
    pub nominal_capacity_m_ah: u64,
    pub nominal_voltage_m_v: u64,
    pub cell_mass_mg: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TestProtocol {
    pub run_type: RunType,
    pub protocol_id: String,
    pub protocol_revision: String,
    pub run_start_unix_ms: u64,
    pub run_end_unix_ms: u64,
    pub max_sample_gap_ms: u64,
    pub interpolation_method: InterpolationMethod,
    pub positive_current_is: PositiveCurrentIs,
    pub rest_current_limit_m_a: u64,
    pub ambient_temperature_m_c: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CalibrationEvidence {
    pub channel: CalibrationChannel,
    pub evidence_id: String,
    pub evidence_sha256: String,
    pub valid_from_unix_ms: u64,
    pub valid_until_unix_ms: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClockAlignmentEvidence {
    pub evidence_id: String,
    pub evidence_sha256: String,
    pub max_relative_error_ppm: u64,
    pub uncertainty_applied_to_sample_times: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub elapsed_ms: u64,
    pub cell_voltage_m_v: u64,
    pub cell_current_m_a: i64,
    pub cell_temperature_m_c: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PhaseSegment {
    pub phase: PhaseKind,
    /// Inclusive index of the first sample in this phase.
    pub start_sample_index: usize,
    /// Inclusive index of the last sample in this phase.
    pub end_sample_index: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceCapacity {
    pub reference_run_id: String,
    pub reference_cell_id: String,
    pub reference_report_sha256: String,
    pub reference_discharge_capacity_u_ah: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RunManifest {
    pub schema_version: String,
    pub run_id: String,
    pub source: SourceArtifact,
    pub cell: CellIdentity,
    pub protocol: TestProtocol,
    pub clock_alignment: ClockAlignmentEvidence,
    pub calibrations: Vec<CalibrationEvidence>,
    pub samples: Vec<Sample>,
    pub phase_segments: Vec<PhaseSegment>,
    pub reference_capacity: Option<ReferenceCapacity>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RunReport {
    pub report_schema_version: String,
    pub run_id: String,
    pub source: SourceArtifact,
    pub canonical_input_sha256: String,
    pub cell: CellIdentity,
    pub protocol: TestProtocol,
    pub clock_alignment: ClockAlignmentEvidence,
    pub calibrations: Vec<CalibrationEvidence>,
    pub sample_count: u64,
    pub max_observed_gap_ms: u64,
    pub charge_capacity_u_ah: u64,
    pub charge_capacity_remainder_numerator: u64,
    pub discharge_capacity_u_ah: u64,
    pub discharge_capacity_remainder_numerator: u64,
    pub charge_energy_u_wh: u64,
    pub charge_energy_remainder_numerator: u64,
    pub discharge_energy_u_wh: u64,
    pub discharge_energy_remainder_numerator: u64,
    pub coulombic_efficiency_ppm: Option<u64>,
    pub energy_efficiency_ppm: Option<u64>,
    pub capacity_retention_ppm: Option<u64>,
    pub reference_run_id: Option<String>,
    pub reference_report_sha256: Option<String>,
    pub reference_discharge_capacity_u_ah: Option<u64>,
    pub max_sampled_endpoint_charge_power_u_w: u64,
    pub max_sampled_endpoint_discharge_power_u_w: u64,
    pub minimum_sampled_cell_temperature_m_c: i32,
    pub maximum_sampled_cell_temperature_m_c: i32,
    pub calibration_evidence_ids: Vec<String>,
    pub clock_alignment_evidence_id: String,
    pub claim_ceiling: String,
    pub report_sha256: String,
}

fn digest_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn checked_add(left: u128, right: u128, label: &str) -> Result<u128, String> {
    left.checked_add(right)
        .ok_or_else(|| format!("arithmetic_overflow:{label}"))
}

fn checked_mul(left: u128, right: u128, label: &str) -> Result<u128, String> {
    left.checked_mul(right)
        .ok_or_else(|| format!("arithmetic_overflow:{label}"))
}

fn to_u64(value: u128, label: &str) -> Result<u64, String> {
    u64::try_from(value).map_err(|_| format!("arithmetic_overflow:{label}"))
}

fn positive_current_matches(
    current_m_a: i64,
    positive_current_is: &PositiveCurrentIs,
    phase: &PhaseKind,
) -> bool {
    if current_m_a == 0 || phase == &PhaseKind::Rest {
        return true;
    }
    let raw_positive_means_charge = positive_current_is == &PositiveCurrentIs::Charge;
    let raw_current_is_positive = current_m_a > 0;
    let current_is_charge = raw_positive_means_charge == raw_current_is_positive;
    match phase {
        PhaseKind::Charge => current_is_charge,
        PhaseKind::Discharge => !current_is_charge,
        PhaseKind::Rest => true,
    }
}

fn validate_run(run: &RunManifest) -> Result<u64, String> {
    if run.schema_version != RUN_SCHEMA_VERSION {
        return Err("unsupported_schema_version".to_owned());
    }
    if run.run_id.trim().is_empty() {
        return Err("empty_run_id".to_owned());
    }
    if run.source.source_id.trim().is_empty() || run.source.source_record_id.trim().is_empty() {
        return Err("source_identity_required".to_owned());
    }
    if !valid_sha256(&run.source.raw_source_sha256) {
        return Err("invalid_raw_source_sha256".to_owned());
    }
    if run.cell.cell_id.trim().is_empty()
        || run.cell.cathode_description.trim().is_empty()
        || run.cell.anode_description.trim().is_empty()
    {
        return Err("cell_identity_and_electrode_descriptions_required".to_owned());
    }
    if run.cell.nominal_capacity_m_ah == 0 || run.cell.nominal_voltage_m_v == 0 {
        return Err("nominal_cell_values_must_be_positive".to_owned());
    }
    if run.protocol.protocol_id.trim().is_empty() || run.protocol.protocol_revision.trim().is_empty() {
        return Err("test_protocol_identity_required".to_owned());
    }
    if run.protocol.max_sample_gap_ms == 0 {
        return Err("max_sample_gap_must_be_positive".to_owned());
    }
    if run.protocol.run_end_unix_ms <= run.protocol.run_start_unix_ms {
        return Err("invalid_run_time_window".to_owned());
    }
    let duration_ms = run.protocol.run_end_unix_ms - run.protocol.run_start_unix_ms;
    if duration_ms > MAX_RUN_DURATION_MS {
        return Err("run_duration_exceeds_reference_limit".to_owned());
    }

    if run.clock_alignment.evidence_id.trim().is_empty()
        || !valid_sha256(&run.clock_alignment.evidence_sha256)
        || !run.clock_alignment.uncertainty_applied_to_sample_times
    {
        return Err("clock_alignment_evidence_incomplete_or_uncertainty_not_applied".to_owned());
    }
    if run.calibrations.len() != 4 {
        return Err("exactly_four_calibration_channels_required".to_owned());
    }
    let mut calibration_channels = BTreeSet::new();
    let mut calibration_ids = BTreeSet::new();
    for calibration in &run.calibrations {
        if calibration.evidence_id.trim().is_empty() || !valid_sha256(&calibration.evidence_sha256) {
            return Err("calibration_evidence_identity_or_sha256_invalid".to_owned());
        }
        if !calibration_channels.insert(format!("{:?}", calibration.channel)) {
            return Err("duplicate_calibration_channel".to_owned());
        }
        if !calibration_ids.insert(calibration.evidence_id.clone()) {
            return Err("duplicate_calibration_evidence_id".to_owned());
        }
        if calibration.valid_from_unix_ms > run.protocol.run_start_unix_ms
            || calibration.valid_until_unix_ms < run.protocol.run_end_unix_ms
            || calibration.valid_until_unix_ms < calibration.valid_from_unix_ms
        {
            return Err("calibration_validity_does_not_cover_run".to_owned());
        }
    }
    if run.samples.len() < 2 || run.samples.len() > MAX_SAMPLES {
        return Err("sample_count_out_of_bounds".to_owned());
    }
    if run.samples[0].elapsed_ms != 0 || run.samples.last().map(|sample| sample.elapsed_ms) != Some(duration_ms) {
        return Err("sample_timeline_must_cover_exact_run_boundaries".to_owned());
    }
    let mut max_observed_gap_ms = 0_u64;
    for (index, sample) in run.samples.iter().enumerate() {
        if sample.cell_voltage_m_v == 0 || sample.cell_voltage_m_v > 100_000 {
            return Err(format!("cell_voltage_out_of_bounds:{index}"));
        }
        if sample.cell_current_m_a.unsigned_abs() > 5_000_000 {
            return Err(format!("cell_current_out_of_bounds:{index}"));
        }
        if !(-100_000..=250_000).contains(&sample.cell_temperature_m_c) {
            return Err(format!("cell_temperature_out_of_bounds:{index}"));
        }
        if let Some(previous) = index.checked_sub(1).and_then(|previous_index| run.samples.get(previous_index)) {
            if sample.elapsed_ms <= previous.elapsed_ms {
                return Err(format!("sample_time_not_strictly_increasing:{index}"));
            }
            let gap = sample.elapsed_ms - previous.elapsed_ms;
            max_observed_gap_ms = max_observed_gap_ms.max(gap);
            if gap > run.protocol.max_sample_gap_ms {
                return Err(format!("sample_gap_exceeds_declared_limit:{index}"));
            }
        }
    }

    if run.phase_segments.is_empty() {
        return Err("phase_segments_required".to_owned());
    }
    let last_index = run.samples.len() - 1;
    let mut expected_start = 0_usize;
    for (segment_index, segment) in run.phase_segments.iter().enumerate() {
        if segment.start_sample_index != expected_start
            || segment.end_sample_index <= segment.start_sample_index
            || segment.end_sample_index > last_index
        {
            return Err(format!("phase_segments_must_cover_intervals_without_gaps_or_overlap:{segment_index}"));
        }
        for sample_index in segment.start_sample_index..=segment.end_sample_index {
            let current = run.samples[sample_index].cell_current_m_a;
            if !positive_current_matches(current, &run.protocol.positive_current_is, &segment.phase) {
                return Err(format!("current_polarity_conflicts_with_phase:{segment_index}:{sample_index}"));
            }
            if segment.phase == PhaseKind::Rest
                && current.unsigned_abs() > run.protocol.rest_current_limit_m_a
            {
                return Err(format!("rest_current_exceeds_declared_limit:{segment_index}:{sample_index}"));
            }
        }
        expected_start = segment.end_sample_index;
    }
    if expected_start != last_index {
        return Err("phase_segments_do_not_cover_final_sample_interval".to_owned());
    }

    if let Some(reference) = &run.reference_capacity {
        if reference.reference_run_id.trim().is_empty()
            || reference.reference_cell_id != run.cell.cell_id
            || reference.reference_discharge_capacity_u_ah == 0
            || !valid_sha256(&reference.reference_report_sha256)
            || reference.reference_run_id == run.run_id
        {
            return Err("reference_capacity_binding_invalid".to_owned());
        }
    }
    Ok(max_observed_gap_ms)
}

fn abs_current(current_m_a: i64) -> u128 {
    u128::from(current_m_a.unsigned_abs())
}

fn integrate_run(run: &RunManifest) -> Result<RunReport, String> {
    let max_observed_gap_ms = validate_run(run)?;
    let mut charge_capacity_numerator = 0_u128;
    let mut discharge_capacity_numerator = 0_u128;
    let mut charge_energy_numerator = 0_u128;
    let mut discharge_energy_numerator = 0_u128;
    let mut max_sampled_endpoint_charge_power_u_w = 0_u64;
    let mut max_sampled_endpoint_discharge_power_u_w = 0_u64;

    for segment in &run.phase_segments {
        if segment.phase == PhaseKind::Rest {
            continue;
        }
        for interval_index in segment.start_sample_index..segment.end_sample_index {
            let left = &run.samples[interval_index];
            let right = &run.samples[interval_index + 1];
            let duration = u128::from(right.elapsed_ms - left.elapsed_ms);
            let left_current = abs_current(left.cell_current_m_a);
            let right_current = abs_current(right.cell_current_m_a);
            let current_sum = checked_add(left_current, right_current, "current_trapezoid")?;
            let capacity_area = checked_mul(current_sum, duration, "capacity_area")?;
            let left_power = checked_mul(u128::from(left.cell_voltage_m_v), left_current, "left_power")?;
            let right_power = checked_mul(u128::from(right.cell_voltage_m_v), right_current, "right_power")?;
            // Under piecewise-linear V(t) and I(t), P(t)=V(t)I(t) is quadratic.
            // Integrate that quadratic exactly over the segment (denominator 6),
            // rather than trapezoiding endpoint power and silently adding a model error.
            let twice_left_power = checked_mul(left_power, 2, "twice_left_power")?;
            let left_voltage_right_current = checked_mul(
                u128::from(left.cell_voltage_m_v), right_current, "left_voltage_right_current"
            )?;
            let right_voltage_left_current = checked_mul(
                u128::from(right.cell_voltage_m_v), left_current, "right_voltage_left_current"
            )?;
            let twice_right_power = checked_mul(right_power, 2, "twice_right_power")?;
            let energy_shape = [
                twice_left_power,
                left_voltage_right_current,
                right_voltage_left_current,
                twice_right_power,
            ].into_iter().try_fold(0_u128, |sum, term| checked_add(sum, term, "quadratic_power_integral"))?;
            let energy_area = checked_mul(energy_shape, duration, "energy_area")?;
            // This is only the maximum at sampled endpoints, not a certified
            // inter-sample peak; the quadratic power can have an interior extremum.
            let max_sampled_endpoint_power = to_u64(left_power.max(right_power), "sampled_endpoint_power")?;

            match segment.phase {
                PhaseKind::Charge => {
                    charge_capacity_numerator = checked_add(charge_capacity_numerator, capacity_area, "charge_capacity")?;
                    charge_energy_numerator = checked_add(charge_energy_numerator, energy_area, "charge_energy")?;
                    max_sampled_endpoint_charge_power_u_w = max_sampled_endpoint_charge_power_u_w.max(max_sampled_endpoint_power);
                }
                PhaseKind::Discharge => {
                    discharge_capacity_numerator = checked_add(discharge_capacity_numerator, capacity_area, "discharge_capacity")?;
                    discharge_energy_numerator = checked_add(discharge_energy_numerator, energy_area, "discharge_energy")?;
                    max_sampled_endpoint_discharge_power_u_w = max_sampled_endpoint_discharge_power_u_w.max(max_sampled_endpoint_power);
                }
                PhaseKind::Rest => {}
            }
        }
    }

    let charge_capacity_u_ah = to_u64(charge_capacity_numerator / CAPACITY_DENOMINATOR, "charge_capacity_uah")?;
    let discharge_capacity_u_ah = to_u64(discharge_capacity_numerator / CAPACITY_DENOMINATOR, "discharge_capacity_uah")?;
    let charge_energy_u_wh = to_u64(charge_energy_numerator / ENERGY_DENOMINATOR, "charge_energy_uwh")?;
    let discharge_energy_u_wh = to_u64(discharge_energy_numerator / ENERGY_DENOMINATOR, "discharge_energy_uwh")?;
    // Ratios are calculated from the unrounded accumulators, not from the
    // displayed integer µAh/µWh values. This avoids truncating twice.
    let coulombic_efficiency_ppm = if charge_capacity_numerator > 0 && discharge_capacity_numerator > 0 {
        Some(to_u64(
            checked_mul(discharge_capacity_numerator, EFFICIENCY_SCALE, "coulombic_efficiency")?
                / charge_capacity_numerator,
            "coulombic_efficiency_ppm",
        )?)
    } else {
        None
    };
    let energy_efficiency_ppm = if charge_energy_numerator > 0 && discharge_energy_numerator > 0 {
        Some(to_u64(
            checked_mul(discharge_energy_numerator, EFFICIENCY_SCALE, "energy_efficiency")?
                / charge_energy_numerator,
            "energy_efficiency_ppm",
        )?)
    } else {
        None
    };
    let capacity_retention_ppm = if let Some(reference) = &run.reference_capacity {
        let reference_numerator = checked_mul(
            u128::from(reference.reference_discharge_capacity_u_ah),
            CAPACITY_DENOMINATOR,
            "reference_capacity_numerator",
        )?;
        Some(to_u64(
            checked_mul(discharge_capacity_numerator, EFFICIENCY_SCALE, "capacity_retention")?
                / reference_numerator,
            "capacity_retention_ppm",
        )?)
    } else {
        None
    };

    let mut report = RunReport {
        report_schema_version: REPORT_SCHEMA_VERSION.to_owned(),
        run_id: run.run_id.clone(),
        source: run.source.clone(),
        canonical_input_sha256: String::new(),
        cell: run.cell.clone(),
        protocol: run.protocol.clone(),
        clock_alignment: run.clock_alignment.clone(),
        calibrations: run.calibrations.clone(),
        sample_count: run.samples.len() as u64,
        max_observed_gap_ms,
        charge_capacity_u_ah,
        charge_capacity_remainder_numerator: to_u64(charge_capacity_numerator % CAPACITY_DENOMINATOR, "charge_capacity_remainder")?,
        discharge_capacity_u_ah,
        discharge_capacity_remainder_numerator: to_u64(discharge_capacity_numerator % CAPACITY_DENOMINATOR, "discharge_capacity_remainder")?,
        charge_energy_u_wh,
        charge_energy_remainder_numerator: to_u64(charge_energy_numerator % ENERGY_DENOMINATOR, "charge_energy_remainder")?,
        discharge_energy_u_wh,
        discharge_energy_remainder_numerator: to_u64(discharge_energy_numerator % ENERGY_DENOMINATOR, "discharge_energy_remainder")?,
        coulombic_efficiency_ppm,
        energy_efficiency_ppm,
        capacity_retention_ppm,
        reference_run_id: run.reference_capacity.as_ref().map(|reference| reference.reference_run_id.clone()),
        reference_report_sha256: run.reference_capacity.as_ref().map(|reference| reference.reference_report_sha256.to_ascii_lowercase()),
        reference_discharge_capacity_u_ah: run.reference_capacity.as_ref().map(|reference| reference.reference_discharge_capacity_u_ah),
        max_sampled_endpoint_charge_power_u_w,
        max_sampled_endpoint_discharge_power_u_w,
        minimum_sampled_cell_temperature_m_c: run.samples.iter().map(|sample| sample.cell_temperature_m_c).min().unwrap_or_default(),
        maximum_sampled_cell_temperature_m_c: run.samples.iter().map(|sample| sample.cell_temperature_m_c).max().unwrap_or_default(),
        calibration_evidence_ids: run.calibrations.iter().map(|calibration| calibration.evidence_id.clone()).collect(),
        clock_alignment_evidence_id: run.clock_alignment.evidence_id.clone(),
        claim_ceiling: "cell_terminal_accounting_under_declared_samples_and_protocol; not_electrochemical_truth_or_safety_qualification".to_owned(),
        report_sha256: String::new(),
    };
    report.report_sha256 = digest_hex(&serde_json::to_vec(&report).map_err(|error| format!("report_serialization:{error}"))?);
    Ok(report)
}

pub fn evaluate_run_json(input_bytes: &[u8]) -> Result<RunReport, String> {
    let input_value: Value = serde_json::from_slice(input_bytes).map_err(|error| format!("invalid_json:{error}"))?;
    let canonical_input = serde_json::to_vec(&input_value).map_err(|error| format!("canonical_input:{error}"))?;
    let run: RunManifest = serde_json::from_value(input_value).map_err(|error| format!("run_schema_decode:{error}"))?;
    let mut report = integrate_run(&run)?;
    report.canonical_input_sha256 = digest_hex(&canonical_input);
    report.report_sha256.clear();
    report.report_sha256 = digest_hex(&serde_json::to_vec(&report).map_err(|error| format!("report_serialization:{error}"))?);
    Ok(report)
}

pub fn verify_report_digest(report: &RunReport) -> bool {
    let mut copy = report.clone();
    let expected = copy.report_sha256.clone();
    copy.report_sha256.clear();
    serde_json::to_vec(&copy)
        .map(|bytes| digest_hex(&bytes) == expected)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FIXTURE: &[u8] = include_bytes!("../../../fixtures/sodium-ion-cell-run-synthetic-v0.1.json");

    fn fixture_value() -> Value {
        serde_json::from_slice(FIXTURE).expect("synthetic run fixture")
    }

    #[test]
    fn synthetic_known_answer_integrates_cell_terminal_charge_and_discharge() {
        let report = evaluate_run_json(FIXTURE).expect("known-answer run");
        assert_eq!(report.charge_capacity_u_ah, 750_000);
        assert_eq!(report.discharge_capacity_u_ah, 750_000);
        assert_eq!(report.charge_energy_u_wh, 2_666_666);
        assert_eq!(report.charge_energy_remainder_numerator, 14_400_000);
        assert_eq!(report.discharge_energy_u_wh, 2_241_666);
        assert_eq!(report.discharge_energy_remainder_numerator, 14_400_000);
        assert_eq!(report.coulombic_efficiency_ppm, Some(1_000_000));
        assert_eq!(report.energy_efficiency_ppm, Some(840_625));
        assert_eq!(report.max_sampled_endpoint_charge_power_u_w, 3_600_000);
        assert_eq!(report.max_sampled_endpoint_discharge_power_u_w, 3_000_000);
        assert_eq!(report.minimum_sampled_cell_temperature_m_c, 25_000);
        assert_eq!(report.maximum_sampled_cell_temperature_m_c, 28_000);
        assert!(verify_report_digest(&report));
    }

    #[test]
    fn quadratic_energy_integral_captures_product_curvature_and_labels_endpoint_peak() {
        let mut value = fixture_value();
        value["protocol"]["run_end_unix_ms"] = json!(1_800_003_600_000);
        value["protocol"]["max_sample_gap_ms"] = json!(3_600_000);
        value["samples"] = json!([
            {"elapsed_ms":0,"cell_voltage_m_v":3000,"cell_current_m_a":1000,"cell_temperature_m_c":25000},
            {"elapsed_ms":3600000,"cell_voltage_m_v":4000,"cell_current_m_a":750,"cell_temperature_m_c":25000}
        ]);
        value["phase_segments"] = json!([
            {"phase":"charge","start_sample_index":0,"end_sample_index":1}
        ]);
        let bytes = serde_json::to_vec(&value).expect("quadratic-power run");
        let report = evaluate_run_json(&bytes).expect("quadratic-power run accepted");
        // Exact integral of linearly varying V and I: 3.041666... Wh.
        assert_eq!(report.charge_energy_u_wh, 3_041_666);
        assert_eq!(report.charge_energy_remainder_numerator, 14_400_000);
        // The quadratic has an inter-sample maximum of 3.0625 W, but this
        // report deliberately states only the measured endpoint maximum.
        assert_eq!(report.max_sampled_endpoint_charge_power_u_w, 3_000_000);
    }

    #[test]
    fn reference_run_cannot_point_to_itself() {
        let mut value = fixture_value();
        value["reference_capacity"] = json!({
            "reference_run_id":"synthetic-known-answer-001",
            "reference_cell_id":"SYNTH-CELL-001",
            "reference_report_sha256":"a".repeat(64),
            "reference_discharge_capacity_u_ah":1_000_000
        });
        let bytes = serde_json::to_vec(&value).expect("self-referencing run");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("reference_capacity_binding_invalid"));
    }

    #[test]
    fn malformed_raw_source_digest_is_rejected() {
        let mut value = fixture_value();
        value["source"]["raw_source_sha256"] = json!("bad");
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("invalid_raw_source_sha256"));
    }

    #[test]
    fn calibration_must_cover_the_entire_run() {
        let mut value = fixture_value();
        value["calibrations"][0]["valid_until_unix_ms"] = json!(1_800_000_010_000);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("calibration_validity_does_not_cover_run"));
    }

    #[test]
    fn all_four_calibration_channels_are_mandatory_and_unique() {
        let mut value = fixture_value();
        value["calibrations"].pop();
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("exactly_four_calibration_channels_required"));
    }

    #[test]
    fn clock_alignment_requires_evidence_hash_and_preapplied_uncertainty() {
        let mut value = fixture_value();
        value["clock_alignment"]["uncertainty_applied_to_sample_times"] = json!(false);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("clock_alignment_evidence_incomplete"));
    }

    #[test]
    fn sample_timeline_requires_exact_window_endpoints() {
        let mut value = fixture_value();
        value["samples"][4]["elapsed_ms"] = json!(7_199_999);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("sample_timeline_must_cover_exact_run_boundaries"));
    }

    #[test]
    fn duplicate_or_reversed_sample_timestamps_are_rejected() {
        let mut value = fixture_value();
        value["samples"][2]["elapsed_ms"] = json!(1_800_000);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("sample_time_not_strictly_increasing"));
    }

    #[test]
    fn excessive_sampling_gap_is_rejected() {
        let mut value = fixture_value();
        value["protocol"]["max_sample_gap_ms"] = json!(1_000_000);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("sample_gap_exceeds_declared_limit"));
    }

    #[test]
    fn phase_segments_must_cover_every_interval_once() {
        let mut value = fixture_value();
        value["phase_segments"][1]["start_sample_index"] = json!(3);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("phase_segments_must_cover_intervals"));
    }

    #[test]
    fn current_polarity_must_match_declared_phase() {
        let mut value = fixture_value();
        value["samples"][0]["cell_current_m_a"] = json!(-1_000);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("current_polarity_conflicts_with_phase"));
    }

    #[test]
    fn rest_phase_current_is_bounded_separately() {
        let mut value = fixture_value();
        value["phase_segments"][0]["phase"] = json!("rest");
        value["protocol"]["rest_current_limit_m_a"] = json!(10);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("rest_current_exceeds_declared_limit"));
    }

    #[test]
    fn reference_capacity_must_be_bound_to_same_cell_and_report() {
        let mut value = fixture_value();
        value["reference_capacity"] = json!({
            "reference_run_id":"baseline-001",
            "reference_cell_id":"different-cell",
            "reference_report_sha256":"a".repeat(64),
            "reference_discharge_capacity_u_ah":800_000
        });
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("reference_capacity_binding_invalid"));
    }

    #[test]
    fn valid_reference_capacity_produces_retention_ratio() {
        let mut value = fixture_value();
        value["reference_capacity"] = json!({
            "reference_run_id":"baseline-001",
            "reference_cell_id":"SYNTH-CELL-001",
            "reference_report_sha256":"a".repeat(64),
            "reference_discharge_capacity_u_ah":1_000_000
        });
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        let report = evaluate_run_json(&bytes).expect("reference-linked run");
        assert_eq!(report.capacity_retention_ppm, Some(750_000));
        assert_eq!(report.reference_run_id.as_deref(), Some("baseline-001"));
        assert_eq!(report.reference_report_sha256.as_deref(), Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
        assert_eq!(report.reference_discharge_capacity_u_ah, Some(1_000_000));
    }

    #[test]
    fn unknown_input_properties_are_rejected() {
        let mut value = fixture_value();
        value["unrecognized_authority_field"] = json!(true);
        let bytes = serde_json::to_vec(&value).expect("mutated JSON");
        assert!(evaluate_run_json(&bytes).unwrap_err().contains("run_schema_decode"));
    }

    #[test]
    fn cell_cathode_and_anode_families_remain_explicit_in_report() {
        let report = evaluate_run_json(FIXTURE).expect("known-answer run");
        assert_eq!(report.cell.cathode_family, CathodeFamily::LayeredOxide);
        assert_eq!(report.cell.anode_family, AnodeFamily::HardCarbon);
    }

    #[test]
    fn piecewise_linear_interval_subdivision_preserves_exact_energy_numerator() {
        let mut value = fixture_value();
        value["samples"] = json!([
            {"elapsed_ms":0,"cell_voltage_m_v":3500,"cell_current_m_a":1000,"cell_temperature_m_c":25000},
            {"elapsed_ms":900000,"cell_voltage_m_v":3500,"cell_current_m_a":1000,"cell_temperature_m_c":25500},
            {"elapsed_ms":1800000,"cell_voltage_m_v":3500,"cell_current_m_a":1000,"cell_temperature_m_c":26000},
            {"elapsed_ms":2700000,"cell_voltage_m_v":3500,"cell_current_m_a":500,"cell_temperature_m_c":26000},
            {"elapsed_ms":3600000,"cell_voltage_m_v":3500,"cell_current_m_a":0,"cell_temperature_m_c":26000}
        ]);
        value["protocol"]["run_end_unix_ms"] = json!(1_800_003_600_000);
        value["protocol"]["max_sample_gap_ms"] = json!(900_000);
        value["phase_segments"] = json!([
            {"phase":"charge","start_sample_index":0,"end_sample_index":4}
        ]);
        for calibration in value["calibrations"].as_array_mut().expect("calibration array") {
            calibration["valid_until_unix_ms"] = json!(1_800_004_000_000);
        }
        let bytes = serde_json::to_vec(&value).expect("subdivided run");
        let report = evaluate_run_json(&bytes).expect("subdivided run accepted");
        // 3,500 mV × linearly declining current integrates to 2.625 Wh.
        assert_eq!(report.charge_energy_u_wh, 2_625_000);
        assert_eq!(report.charge_capacity_u_ah, 750_000);
    }
}

