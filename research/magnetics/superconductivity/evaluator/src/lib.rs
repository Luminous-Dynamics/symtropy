// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

#![forbid(unsafe_code)]

//! Evidence-bound transport comparison primitives.
//! This is not a superconducting electrodynamics solver.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceClass {
    PhysicalMeasurement,
    ProductionRecord,
    Simulation,
    LiteratureExtraction,
    SyntheticFixture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DensityMetric {
    Jc,
    Je,
    Jet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DensityBasis {
    SuperconductingCrossSection,
    EngineeringCrossSection,
    SourceDefinedThresholdEngineering,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityReport<'a> {
    pub metric: DensityMetric,
    pub basis: DensityBasis,
    pub current_a: f64,
    pub area_mm2: f64,
    pub reported_a_per_mm2: f64,
    pub source_definition_ref: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Provenance {
    pub method: bool,
    pub instrument: bool,
    pub calibration: bool,
    pub raw_data_digest: bool,
    pub uncertainty_record: bool,
}

impl Provenance {
    pub fn complete_for_physical_measurement(self) -> bool {
        self.method
            && self.instrument
            && self.calibration
            && self.raw_data_digest
            && self.uncertainty_record
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransportRecord<'a> {
    pub evidence: EvidenceClass,
    pub route_id: &'a str,
    pub geometry_class: &'a str,
    pub method_id: &'a str,
    pub batch_id: &'a str,
    pub wire_lot_id: &'a str,
    pub temperature_k: f64,
    pub field_t: f64,
    pub field_angle_deg: f64,
    pub field_angle_reference: &'a str,
    pub axial_strain_percent: f64,
    pub electric_field_criterion_microvolt_per_cm: f64,
    pub voltage_tap_length_cm: f64,
    pub critical_current_a: f64,
    pub critical_current_standard_uncertainty_a: f64,
    pub density: DensityReport<'a>,
    pub provenance: Provenance,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatchTolerance {
    pub temperature_k: f64,
    pub field_t: f64,
    pub field_angle_deg: f64,
    pub axial_strain_percent: f64,
    pub electric_criterion_relative: f64,
    pub voltage_tap_length_cm: f64,
}

impl MatchTolerance {
    pub fn is_valid(self) -> bool {
        [
            self.temperature_k,
            self.field_t,
            self.field_angle_deg,
            self.axial_strain_percent,
            self.electric_criterion_relative,
            self.voltage_tap_length_cm,
        ]
        .into_iter()
        .all(|value| value.is_finite() && value >= 0.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Blocker {
    InvalidRecord,
    InvalidTolerance,
    EvidenceClassMismatch,
    EvidenceClassNotRankable,
    IncompleteMeasurementProvenance,
    RouteMismatch,
    GeometryClassMismatch,
    MethodMismatch,
    MissingBatchIdentity,
    MissingWireLotIdentity,
    FieldAngleReferenceMismatch,
    DensityMetricMismatch,
    TemperatureMismatch,
    FieldMismatch,
    FieldAngleMismatch,
    AxialStrainMismatch,
    ElectricFieldCriterionMismatch,
    VoltageTapLengthMismatch,
    DensityArithmeticMismatch,
    DensityMetricBasisMismatch,
    MissingJetDefinition,
    JetDefinitionMismatch,
    CriticalCurrentMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonDisposition {
    Comparable,
    NotComparable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonResult {
    pub disposition: ComparisonDisposition,
    pub blockers: Vec<Blocker>,
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn relative_within(a: f64, b: f64, tolerance: f64) -> bool {
    let scale = a.abs().max(b.abs()).max(f64::MIN_POSITIVE);
    (a - b).abs() / scale <= tolerance
}

fn within(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

fn angle_delta(a: f64, b: f64) -> f64 {
    let delta = (a - b).rem_euclid(360.0);
    delta.min(360.0 - delta)
}

fn valid_record(record: TransportRecord<'_>) -> bool {
    positive(record.temperature_k)
        && record.field_t.is_finite()
        && record.field_t >= 0.0
        && record.field_angle_deg.is_finite()
        && record.axial_strain_percent.is_finite()
        && positive(record.electric_field_criterion_microvolt_per_cm)
        && positive(record.voltage_tap_length_cm)
        && positive(record.critical_current_a)
        && record.critical_current_standard_uncertainty_a.is_finite()
        && record.critical_current_standard_uncertainty_a >= 0.0
        && !record.route_id.is_empty()
        && !record.geometry_class.is_empty()
        && !record.method_id.is_empty()
        && !record.field_angle_reference.is_empty()
}

pub fn validate_density(report: DensityReport<'_>, tolerance: f64) -> Result<(), Blocker> {
    if !tolerance.is_finite() || tolerance < 0.0 {
        return Err(Blocker::InvalidTolerance);
    }
    if !positive(report.current_a)
        || !positive(report.area_mm2)
        || !positive(report.reported_a_per_mm2)
    {
        return Err(Blocker::InvalidRecord);
    }
    let expected_basis = match report.metric {
        DensityMetric::Jc => DensityBasis::SuperconductingCrossSection,
        DensityMetric::Je => DensityBasis::EngineeringCrossSection,
        DensityMetric::Jet => DensityBasis::SourceDefinedThresholdEngineering,
    };
    if expected_basis != report.basis {
        return Err(Blocker::DensityMetricBasisMismatch);
    }
    if report.metric == DensityMetric::Jet && report.source_definition_ref.is_none_or(str::is_empty)
    {
        return Err(Blocker::MissingJetDefinition);
    }
    if !relative_within(
        report.current_a / report.area_mm2,
        report.reported_a_per_mm2,
        tolerance,
    ) {
        return Err(Blocker::DensityArithmeticMismatch);
    }
    Ok(())
}

pub fn compare_matched_transport(
    a: TransportRecord<'_>,
    b: TransportRecord<'_>,
    tolerance: MatchTolerance,
) -> ComparisonResult {
    let mut blockers = Vec::new();
    if !tolerance.is_valid() {
        blockers.push(Blocker::InvalidTolerance);
    }
    if !valid_record(a) || !valid_record(b) {
        blockers.push(Blocker::InvalidRecord);
    }
    if a.evidence != b.evidence {
        blockers.push(Blocker::EvidenceClassMismatch);
    }
    if matches!(
        a.evidence,
        EvidenceClass::Simulation | EvidenceClass::SyntheticFixture
    ) {
        blockers.push(Blocker::EvidenceClassNotRankable);
    }
    if matches!(
        a.evidence,
        EvidenceClass::PhysicalMeasurement | EvidenceClass::ProductionRecord
    ) && (!a.provenance.complete_for_physical_measurement()
        || !b.provenance.complete_for_physical_measurement())
    {
        blockers.push(Blocker::IncompleteMeasurementProvenance);
    }
    if a.route_id != b.route_id {
        blockers.push(Blocker::RouteMismatch);
    }
    if a.geometry_class != b.geometry_class {
        blockers.push(Blocker::GeometryClassMismatch);
    }
    if a.method_id != b.method_id {
        blockers.push(Blocker::MethodMismatch);
    }
    if a.batch_id.is_empty() || b.batch_id.is_empty() {
        blockers.push(Blocker::MissingBatchIdentity);
    }
    if a.wire_lot_id.is_empty() || b.wire_lot_id.is_empty() {
        blockers.push(Blocker::MissingWireLotIdentity);
    }
    if a.field_angle_reference != b.field_angle_reference {
        blockers.push(Blocker::FieldAngleReferenceMismatch);
    }
    if a.density.metric != b.density.metric || a.density.basis != b.density.basis {
        blockers.push(Blocker::DensityMetricMismatch);
    }
    if a.density.metric == DensityMetric::Jet
        && a.density.source_definition_ref != b.density.source_definition_ref
    {
        blockers.push(Blocker::JetDefinitionMismatch);
    }
    if !within(a.temperature_k, b.temperature_k, tolerance.temperature_k) {
        blockers.push(Blocker::TemperatureMismatch);
    }
    if !within(a.field_t, b.field_t, tolerance.field_t) {
        blockers.push(Blocker::FieldMismatch);
    }
    if angle_delta(a.field_angle_deg, b.field_angle_deg) > tolerance.field_angle_deg {
        blockers.push(Blocker::FieldAngleMismatch);
    }
    if !within(
        a.axial_strain_percent,
        b.axial_strain_percent,
        tolerance.axial_strain_percent,
    ) {
        blockers.push(Blocker::AxialStrainMismatch);
    }
    if !relative_within(
        a.electric_field_criterion_microvolt_per_cm,
        b.electric_field_criterion_microvolt_per_cm,
        tolerance.electric_criterion_relative,
    ) {
        blockers.push(Blocker::ElectricFieldCriterionMismatch);
    }
    if !within(
        a.voltage_tap_length_cm,
        b.voltage_tap_length_cm,
        tolerance.voltage_tap_length_cm,
    ) {
        blockers.push(Blocker::VoltageTapLengthMismatch);
    }
    for record in [a, b] {
        if matches!(record.density.metric, DensityMetric::Jc | DensityMetric::Je)
            && !relative_within(record.critical_current_a, record.density.current_a, 1e-6)
        {
            blockers.push(Blocker::CriticalCurrentMismatch);
        }
        if let Err(blocker) = validate_density(record.density, 1e-3) {
            blockers.push(blocker);
        }
    }
    blockers.sort_unstable();
    blockers.dedup();
    ComparisonResult {
        disposition: if blockers.is_empty() {
            ComparisonDisposition::Comparable
        } else {
            ComparisonDisposition::NotComparable
        },
        blockers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MATCH: MatchTolerance = MatchTolerance {
        temperature_k: 0.05,
        field_t: 0.01,
        field_angle_deg: 0.5,
        axial_strain_percent: 0.02,
        electric_criterion_relative: 0.01,
        voltage_tap_length_cm: 0.1,
    };

    fn record() -> TransportRecord<'static> {
        TransportRecord {
            evidence: EvidenceClass::PhysicalMeasurement,
            route_id: "MgB2_IMD",
            geometry_class: "19-filament-square",
            method_id: "four-probe-1uVcm",
            batch_id: "batch-1",
            wire_lot_id: "wire-1",
            temperature_k: 4.2,
            field_t: 6.5,
            field_angle_deg: 0.0,
            field_angle_reference: "parallel_to_wire_axis",
            axial_strain_percent: 0.0,
            electric_field_criterion_microvolt_per_cm: 1.0,
            voltage_tap_length_cm: 5.0,
            critical_current_a: 100.0,
            critical_current_standard_uncertainty_a: 1.0,
            density: DensityReport {
                metric: DensityMetric::Je,
                basis: DensityBasis::EngineeringCrossSection,
                current_a: 100.0,
                area_mm2: 0.95,
                reported_a_per_mm2: 100.0 / 0.95,
                source_definition_ref: None,
            },
            provenance: Provenance {
                method: true,
                instrument: true,
                calibration: true,
                raw_data_digest: true,
                uncertainty_record: true,
            },
        }
    }

    #[test]
    fn matched_records_are_comparable() {
        assert_eq!(
            compare_matched_transport(record(), record(), MATCH).disposition,
            ComparisonDisposition::Comparable
        );
    }

    #[test]
    fn field_mismatch_is_not_comparable() {
        let mut other = record();
        other.field_t = 6.0;
        assert!(
            compare_matched_transport(record(), other, MATCH)
                .blockers
                .contains(&Blocker::FieldMismatch)
        );
    }

    #[test]
    fn temperature_mismatch_is_not_comparable() {
        let mut other = record();
        other.temperature_k = 20.0;
        assert!(
            compare_matched_transport(record(), other, MATCH)
                .blockers
                .contains(&Blocker::TemperatureMismatch)
        );
    }

    #[test]
    fn route_mismatch_is_not_comparable() {
        let mut other = record();
        other.route_id = "MgB2_PIT_in_situ";
        assert!(
            compare_matched_transport(record(), other, MATCH)
                .blockers
                .contains(&Blocker::RouteMismatch)
        );
    }

    #[test]
    fn angle_wraparound_uses_shortest_distance() {
        let mut a = record();
        let mut b = record();
        a.field_angle_deg = 359.9;
        b.field_angle_deg = 0.1;
        assert_eq!(
            compare_matched_transport(a, b, MATCH).disposition,
            ComparisonDisposition::Comparable
        );
    }

    #[test]
    fn wrong_density_basis_fails() {
        let mut bad = record();
        bad.density.metric = DensityMetric::Jc;
        assert_eq!(
            validate_density(bad.density, 1e-3),
            Err(Blocker::DensityMetricBasisMismatch)
        );
    }

    #[test]
    fn current_density_must_match_current_criterion() {
        let mut bad = record();
        bad.density.current_a = 95.0;
        bad.density.reported_a_per_mm2 = 95.0 / bad.density.area_mm2;
        assert!(
            compare_matched_transport(bad, record(), MATCH)
                .blockers
                .contains(&Blocker::CriticalCurrentMismatch)
        );
    }

    #[test]
    fn jet_requires_source_definition() {
        let mut bad = record();
        bad.density.metric = DensityMetric::Jet;
        bad.density.basis = DensityBasis::SourceDefinedThresholdEngineering;
        assert_eq!(
            validate_density(bad.density, 1e-3),
            Err(Blocker::MissingJetDefinition)
        );
    }

    #[test]
    fn different_jet_definitions_are_not_comparable() {
        let mut a = record();
        let mut b = record();
        a.density.metric = DensityMetric::Jet;
        a.density.basis = DensityBasis::SourceDefinedThresholdEngineering;
        a.density.source_definition_ref = Some("paper-A:section-3");
        b.density.metric = DensityMetric::Jet;
        b.density.basis = DensityBasis::SourceDefinedThresholdEngineering;
        b.density.source_definition_ref = Some("paper-B:section-2");
        let result = compare_matched_transport(a, b, MATCH);
        assert!(
            result
                .blockers
                .contains(&Blocker::JetDefinitionMismatch)
        );
    }

    #[test]
    fn simulation_cannot_enter_measurement_leaderboard() {
        let mut a = record();
        let mut b = record();
        a.evidence = EvidenceClass::Simulation;
        b.evidence = EvidenceClass::Simulation;
        assert!(
            compare_matched_transport(a, b, MATCH)
                .blockers
                .contains(&Blocker::EvidenceClassNotRankable)
        );
    }

    #[test]
    fn missing_calibration_blocks_physical_comparison() {
        let mut a = record();
        a.provenance.calibration = false;
        assert!(
            compare_matched_transport(a, record(), MATCH)
                .blockers
                .contains(&Blocker::IncompleteMeasurementProvenance)
        );
    }
}
