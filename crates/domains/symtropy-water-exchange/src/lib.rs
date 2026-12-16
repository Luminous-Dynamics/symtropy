// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Deterministic semantic checks for paired Symtropy water-domain exchanges.
//! This crate evaluates cross-field semantics after JSON Schema validation.

#![forbid(unsafe_code)]

use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const CLAIM_CEILING: &str = "Numeric exchange closure and record consistency only; this does not verify physical flux accuracy, source authenticity, regulatory quality, legal entitlement, or operational safety.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    AssessableSynthetic,
    AssessableObserved,
    AssessableModelled,
    NotAssessable,
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    Passed,
    Failed,
    NotAssessable,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Check {
    pub code: String,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExchangeEvaluation {
    pub exchange_id: Option<String>,
    pub evidence_class: Option<String>,
    pub outcome: Outcome,
    pub checks: Vec<Check>,
    pub claim_ceiling: &'static str,
}

impl ExchangeEvaluation {
    fn invalidate(&mut self, code: &str, detail: &str) {
        self.outcome = Outcome::Invalid;
        self.checks.push(Check {
            code: code.to_owned(),
            status: CheckStatus::Failed,
            detail: detail.to_owned(),
        });
    }
}

#[derive(Default)]
struct Audit {
    checks: Vec<Check>,
    invalid: bool,
    not_assessable: bool,
}

impl Audit {
    fn passed(&mut self, code: &str, detail: impl Into<String>) {
        self.checks.push(Check {
            code: code.to_owned(),
            status: CheckStatus::Passed,
            detail: detail.into(),
        });
    }
    fn failed(&mut self, code: &str, detail: impl Into<String>) {
        self.invalid = true;
        self.checks.push(Check {
            code: code.to_owned(),
            status: CheckStatus::Failed,
            detail: detail.into(),
        });
    }
    fn indeterminate(&mut self, code: &str, detail: impl Into<String>) {
        self.not_assessable = true;
        self.checks.push(Check {
            code: code.to_owned(),
            status: CheckStatus::NotAssessable,
            detail: detail.into(),
        });
    }
    fn warning(&mut self, code: &str, detail: impl Into<String>) {
        self.checks.push(Check {
            code: code.to_owned(),
            status: CheckStatus::Warning,
            detail: detail.into(),
        });
    }
}

fn at_path<'a>(root: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(root, |value, key| value.get(*key))
}

fn string_at(root: &Value, path: &[&str]) -> Option<String> {
    at_path(root, path)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn number_at(root: &Value, path: &[&str]) -> Option<f64> {
    at_path(root, path).and_then(Value::as_f64)
}

fn required_string(root: &Value, path: &[&str], code: &str, audit: &mut Audit) -> Option<String> {
    match string_at(root, path) {
        Some(value) => Some(value),
        None => {
            audit.failed(
                code,
                format!("required non-empty string is missing at {}", path.join(".")),
            );
            None
        }
    }
}

fn required_number(root: &Value, path: &[&str], code: &str, audit: &mut Audit) -> Option<f64> {
    match number_at(root, path) {
        Some(value) if value.is_finite() => Some(value),
        _ => {
            audit.failed(
                code,
                format!("required finite number is missing at {}", path.join(".")),
            );
            None
        }
    }
}

fn check_nonnegative(value: f64, code: &str, label: &str, audit: &mut Audit) {
    if value < 0.0 {
        audit.failed(code, format!("{label} must be non-negative"));
    } else {
        audit.passed(code, format!("{label} is non-negative"));
    }
}

fn close_enough(actual: f64, expected: f64, absolute_tolerance: f64) -> bool {
    let roundoff = 32.0 * f64::EPSILON * actual.abs().max(expected.abs()).max(1.0);
    (actual - expected).abs() <= absolute_tolerance + roundoff
}

fn is_hex_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Recognized units for the declared conserved-quantity family. Unknown or
/// domain-specific units must use quantity_kind="other_declared" until a
/// versioned unit registry is introduced.
fn unit_matches_quantity_kind(kind: &str, unit: &str) -> bool {
    match kind {
        "mass" => ["kg", "g", "mg", "ug", "t"].contains(&unit),
        "moles" => ["mol", "kmol", "mmol", "umol"].contains(&unit),
        "energy" => ["J", "kJ", "MJ", "GJ", "Wh", "kWh", "MWh"].contains(&unit),
        "volume" => ["m3", "L", "mL"].contains(&unit),
        "other_declared" => true,
        _ => false,
    }
}

fn parse_rfc3339(value: &str) -> Option<f64> {
    let (date, clock_and_zone) = value.split_once('T')?;
    if date.len() != 10 {
        return None;
    }
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next()?.parse().ok()?;
    let day: i64 = date_parts.next()?.parse().ok()?;
    if date_parts.next().is_some() || !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if day < 1 || day > month_days {
        return None;
    }

    let (clock, offset_seconds) = if let Some(clock) = clock_and_zone.strip_suffix('Z') {
        (clock, 0_i64)
    } else {
        let zone_start = clock_and_zone
            .char_indices()
            .find(|(index, character)| *index >= 8 && (*character == '+' || *character == '-'))
            .map(|(index, _)| index)?;
        let zone = &clock_and_zone[zone_start..];
        let sign = if zone.starts_with('+') { 1_i64 } else { -1_i64 };
        let mut parts = zone[1..].split(':');
        let hours: i64 = parts.next()?.parse().ok()?;
        let minutes: i64 = parts.next()?.parse().ok()?;
        if parts.next().is_some() || hours > 23 || minutes > 59 {
            return None;
        }
        (
            &clock_and_zone[..zone_start],
            sign * (hours * 3600 + minutes * 60),
        )
    };

    let mut time_parts = clock.split(':');
    let hour: i64 = time_parts.next()?.parse().ok()?;
    let minute: i64 = time_parts.next()?.parse().ok()?;
    let second: f64 = time_parts.next()?.parse().ok()?;
    if time_parts.next().is_some()
        || hour > 23
        || minute > 59
        || !second.is_finite()
        || !(0.0..61.0).contains(&second)
    {
        return None;
    }

    let adjusted_year = year - (month <= 2) as i64;
    let era = adjusted_year.div_euclid(400);
    let year_of_era = adjusted_year - era * 400;
    let adjusted_month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * adjusted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days_since_epoch = era * 146_097 + day_of_era - 719_468;
    Some(
        days_since_epoch as f64 * 86_400.0 + (hour * 3600 + minute * 60) as f64 + second
            - offset_seconds as f64,
    )
}

fn check_allowed_string(
    root: &Value,
    path: &[&str],
    allowed: &[&str],
    code: &str,
    audit: &mut Audit,
) -> Option<String> {
    let value = required_string(root, path, code, audit)?;
    if allowed.contains(&value.as_str()) {
        audit.passed(code, format!("{} is an allowed value", path.join(".")));
    } else {
        audit.failed(
            code,
            format!("{} has unsupported value {value:?}", path.join(".")),
        );
    }
    Some(value)
}

/// Evaluate one receipt. Run Draft 2020-12 JSON Schema validation first.
pub fn evaluate_receipt(receipt: &Value) -> ExchangeEvaluation {
    let mut audit = Audit::default();
    if !receipt.is_object() {
        audit.failed("ROOT_OBJECT", "receipt must be a JSON object");
        return finish_evaluation(receipt, audit, None, None);
    }

    let exchange_id = required_string(receipt, &["exchange_id"], "EXCHANGE_ID", &mut audit);
    if let Some(id) = &exchange_id {
        let valid = (3..=128).contains(&id.len())
            && id.bytes().all(|byte| {
                byte.is_ascii_uppercase() || byte.is_ascii_digit() || b"._:-".contains(&byte)
            });
        if valid {
            audit.passed(
                "EXCHANGE_ID_FORMAT",
                "exchange_id matches the v0.1 identifier grammar",
            );
        } else {
            audit.failed(
                "EXCHANGE_ID_FORMAT",
                "exchange_id must be 3-128 uppercase ASCII letters, digits, or . _ : -",
            );
        }
    }

    match string_at(receipt, &["schema_version"]).as_deref() {
        Some("0.1.0") => audit.passed("SCHEMA_VERSION", "schema version 0.1.0 is supported"),
        Some(version) => audit.failed(
            "SCHEMA_VERSION",
            format!("unsupported schema version {version:?}"),
        ),
        None => audit.failed("SCHEMA_VERSION", "schema_version is missing or empty"),
    }

    for role in ["producer", "consumer"] {
        for field in ["domain", "model_id", "model_revision", "run_id"] {
            required_string(receipt, &[role, field], "MODEL_IDENTITY", &mut audit);
        }
    }

    for (field, code) in [
        ("interface_id", "INTERFACE_ID"),
        ("coordinate_reference", "COORDINATE_REFERENCE"),
        ("support_kind", "SUPPORT_KIND"),
        ("topology_or_mesh_revision", "TOPOLOGY_REVISION"),
    ] {
        required_string(receipt, &["interface", field], code, &mut audit);
    }
    match string_at(receipt, &["interface", "orientation"]).as_deref() {
        Some("positive_from_producer_to_consumer") => audit.passed(
            "INTERFACE_ORIENTATION",
            "producer-to-consumer orientation is explicit",
        ),
        _ => audit.failed(
            "INTERFACE_ORIENTATION",
            "orientation must be positive_from_producer_to_consumer",
        ),
    }
    match string_at(receipt, &["interface", "geometry_digest"]) {
        Some(digest) if is_hex_digest(&digest) => audit.passed(
            "GEOMETRY_DIGEST",
            "interface geometry has a 64-character hexadecimal digest",
        ),
        _ => audit.failed(
            "GEOMETRY_DIGEST",
            "interface geometry digest must be 64 hexadecimal characters",
        ),
    }

    let wet_dry = check_allowed_string(
        receipt,
        &["interface", "wet_dry_state"],
        &["wet", "dry", "partially_wet", "not_applicable", "unknown"],
        "WET_DRY_STATE",
        &mut audit,
    );
    if wet_dry.as_deref() == Some("unknown") {
        audit.indeterminate(
            "BOUNDARY_STATE_KNOWN",
            "wet/dry boundary state is unknown; no zero-flow assumption is made",
        );
    }

    let start_text = required_string(receipt, &["time_window", "start"], "TIME_START", &mut audit);
    let end_text = required_string(receipt, &["time_window", "end"], "TIME_END", &mut audit);
    let start = start_text.as_deref().and_then(parse_rfc3339);
    let end = end_text.as_deref().and_then(parse_rfc3339);
    if start.is_some() && end.is_some() {
        audit.passed(
            "TIME_FORMAT",
            "time bounds are valid offset-aware RFC3339 timestamps",
        );
    } else {
        audit.failed(
            "TIME_FORMAT",
            "time bounds must be valid offset-aware RFC3339 timestamps",
        );
    }
    let duration = match (start, end) {
        (Some(start), Some(end)) if end > start => {
            audit.passed("TIME_WINDOW_POSITIVE", "time window has positive duration");
            Some(end - start)
        }
        (Some(_), Some(_)) => {
            audit.failed(
                "TIME_WINDOW_POSITIVE",
                "time window must have end strictly after start",
            );
            None
        }
        _ => None,
    };

    let producer_support_start = required_string(
        receipt,
        &["time_window", "producer_support", "start"],
        "PRODUCER_SUPPORT_START",
        &mut audit,
    )
    .as_deref()
    .and_then(parse_rfc3339);
    let producer_support_end = required_string(
        receipt,
        &["time_window", "producer_support", "end"],
        "PRODUCER_SUPPORT_END",
        &mut audit,
    )
    .as_deref()
    .and_then(parse_rfc3339);
    let consumer_support_start = required_string(
        receipt,
        &["time_window", "consumer_support", "start"],
        "CONSUMER_SUPPORT_START",
        &mut audit,
    )
    .as_deref()
    .and_then(parse_rfc3339);
    let consumer_support_end = required_string(
        receipt,
        &["time_window", "consumer_support", "end"],
        "CONSUMER_SUPPORT_END",
        &mut audit,
    )
    .as_deref()
    .and_then(parse_rfc3339);

    let support_windows = match (
        producer_support_start,
        producer_support_end,
        consumer_support_start,
        consumer_support_end,
    ) {
        (Some(ps), Some(pe), Some(cs), Some(ce)) if pe > ps && ce > cs => {
            audit.passed(
                "MODEL_SUPPORT_WINDOWS_POSITIVE",
                "producer and consumer support windows each have positive duration",
            );
            Some((ps, pe, cs, ce))
        }
        (Some(_), Some(_), Some(_), Some(_)) => {
            audit.failed(
                "MODEL_SUPPORT_WINDOWS_POSITIVE",
                "producer and consumer support windows must each have end strictly after start",
            );
            None
        }
        _ => {
            audit.failed(
                "MODEL_SUPPORT_WINDOWS_FORMAT",
                "producer and consumer support bounds must be valid offset-aware RFC3339 timestamps",
            );
            None
        }
    };

    if let (Some(exchange_start), Some(exchange_end), Some((ps, pe, cs, ce))) =
        (start, end, support_windows)
    {
        let common_start = ps.max(cs);
        let common_end = pe.min(ce);
        if common_start >= common_end {
            audit.failed(
                "MODEL_SUPPORT_OVERLAP",
                "producer and consumer have no overlapping temporal support",
            );
        } else if exchange_start >= common_start && exchange_end <= common_end {
            audit.passed(
                "EXCHANGE_WITHIN_COMMON_SUPPORT",
                "exchange interval lies inside the producer/consumer support intersection",
            );
        } else {
            audit.failed(
                "EXCHANGE_WITHIN_COMMON_SUPPORT",
                "exchange interval extends outside the producer/consumer support intersection",
            );
        }
    }
    let time_standard = check_allowed_string(
        receipt,
        &["time_window", "time_standard"],
        &["UTC", "TAI", "GPS", "model_time", "other"],
        "TIME_STANDARD",
        &mut audit,
    );
    if time_standard.as_deref() != Some("UTC") && time_standard.is_some() {
        audit.indeterminate(
            "TIME_SCALE_UNSUPPORTED",
            "v0.1 parses RFC3339 UTC instants only; TAI, GPS, model_time and other time scales require an explicit, versioned conversion mapping",
        );
    }
    match string_at(receipt, &["time_window", "interval_convention"]).as_deref() {
        Some("start_inclusive_end_exclusive") => {
            audit.passed("INTERVAL_CONVENTION", "interval convention is explicit")
        }
        _ => audit.failed(
            "INTERVAL_CONVENTION",
            "interval convention must be start_inclusive_end_exclusive",
        ),
    }
    check_allowed_string(
        receipt,
        &["time_window", "integration_operator"],
        &[
            "direct_time_integral",
            "piecewise_constant_flux",
            "piecewise_linear_flux",
            "model_native_conservative_accumulation",
            "other_declared",
        ],
        "INTEGRATION_OPERATOR",
        &mut audit,
    );
    for step in ["producer_step_seconds", "consumer_step_seconds"] {
        if let Some(value) =
            at_path(receipt, &["time_window", step]).filter(|value| !value.is_null())
        {
            match value.as_f64() {
                Some(seconds) if seconds.is_finite() && seconds > 0.0 => {
                    audit.passed("MODEL_STEP_POSITIVE", format!("{step} is positive"))
                }
                _ => audit.failed(
                    "MODEL_STEP_POSITIVE",
                    format!("{step} must be a positive finite number when supplied"),
                ),
            }
        }
    }

    let water_classes = [
        "seawater",
        "brackish_water",
        "freshwater",
        "stormwater",
        "wastewater",
        "process_water",
        "reclaimed_water",
        "potable_water",
        "unknown",
    ];
    let producer_class = check_allowed_string(
        receipt,
        &["medium", "producer_class"],
        &water_classes,
        "PRODUCER_MEDIUM",
        &mut audit,
    );
    let consumer_class = check_allowed_string(
        receipt,
        &["medium", "consumer_class"],
        &water_classes,
        "CONSUMER_MEDIUM",
        &mut audit,
    );
    if producer_class.as_deref() == Some("unknown") || consumer_class.as_deref() == Some("unknown")
    {
        audit.indeterminate(
            "MEDIUM_KNOWN",
            "water medium is unknown; the evaluator will not infer medium identity",
        );
    }
    match string_at(receipt, &["medium", "phase"]).as_deref() {
        Some("liquid" | "ice" | "mixed") => audit.passed("MEDIUM_PHASE", "water phase is declared"),
        Some("unknown") => audit.indeterminate("MEDIUM_PHASE", "water phase is unknown"),
        _ => audit.failed("MEDIUM_PHASE", "medium phase is missing or unsupported"),
    }
    let transformation = required_string(
        receipt,
        &["medium", "transformation"],
        "MEDIUM_TRANSFORMATION",
        &mut audit,
    );
    if producer_class.is_some() && consumer_class.is_some() && producer_class != consumer_class {
        if transformation.as_deref().is_some_and(|value| {
            let normalized = value.to_ascii_lowercase();
            normalized == "none"
                || normalized == "no transformation"
                || normalized == "not applicable"
        }) {
            audit.failed("MEDIUM_TRANSFORMATION_REQUIRED", "different producer/consumer water classes require an explicit transformation description");
        } else if transformation.is_some() {
            audit.passed(
                "MEDIUM_TRANSFORMATION_REQUIRED",
                "water-class change has an explicit transformation description",
            );
        }
    }
    if producer_class.as_deref() == Some("potable_water")
        || consumer_class.as_deref() == Some("potable_water")
    {
        required_string(
            receipt,
            &["medium", "quality_profile_id"],
            "POTABLE_PROFILE",
            &mut audit,
        );
        required_string(
            receipt,
            &["medium", "quality_release_ref"],
            "POTABLE_RELEASE",
            &mut audit,
        );
    }

    let volume = required_number(
        receipt,
        &["water_transfer", "integrated_volume_m3"],
        "INTEGRATED_VOLUME",
        &mut audit,
    );
    let producer = required_number(
        receipt,
        &["water_transfer", "producer_inventory_delta_m3"],
        "PRODUCER_WATER_DELTA",
        &mut audit,
    );
    let consumer = required_number(
        receipt,
        &["water_transfer", "consumer_inventory_delta_m3"],
        "CONSUMER_WATER_DELTA",
        &mut audit,
    );
    let flux = required_number(
        receipt,
        &["water_transfer", "mean_volume_flux_m3_per_s"],
        "MEAN_VOLUME_FLUX",
        &mut audit,
    );
    let tolerance = required_number(
        receipt,
        &["closure_contract", "volume_absolute_tolerance_m3"],
        "VOLUME_TOLERANCE",
        &mut audit,
    );
    if let Some(value) = volume {
        check_nonnegative(
            value,
            "INTEGRATED_VOLUME_NONNEGATIVE",
            "integrated volume",
            &mut audit,
        );
    }
    if let Some(value) = tolerance {
        check_nonnegative(
            value,
            "VOLUME_TOLERANCE_NONNEGATIVE",
            "volume tolerance",
            &mut audit,
        );
    }
    if let Some(value) = producer {
        if value <= 0.0 {
            audit.passed(
                "PRODUCER_WATER_SIGN",
                "producer inventory change is non-positive",
            );
        } else {
            audit.failed(
                "PRODUCER_WATER_SIGN",
                "producer inventory change must be non-positive under the declared orientation",
            );
        }
    }
    if let Some(value) = consumer {
        if value >= 0.0 {
            audit.passed(
                "CONSUMER_WATER_SIGN",
                "consumer inventory change is non-negative",
            );
        } else {
            audit.failed(
                "CONSUMER_WATER_SIGN",
                "consumer inventory change must be non-negative under the declared orientation",
            );
        }
    }
    if let (Some(volume), Some(producer), Some(consumer), Some(tolerance)) =
        (volume, producer, consumer, tolerance)
    {
        let producer_residual = producer + volume;
        let consumer_residual = consumer - volume;
        let paired_residual = producer + consumer;
        if close_enough(producer, -volume, tolerance) {
            audit.passed(
                "PRODUCER_WATER_CLOSURE",
                format!("producer residual is {producer_residual:.12e} m3"),
            );
        } else {
            audit.failed("PRODUCER_WATER_CLOSURE", format!("producer delta does not equal -integrated volume; residual is {producer_residual:.12e} m3"));
        }
        if close_enough(consumer, volume, tolerance) {
            audit.passed(
                "CONSUMER_WATER_CLOSURE",
                format!("consumer residual is {consumer_residual:.12e} m3"),
            );
        } else {
            audit.failed("CONSUMER_WATER_CLOSURE", format!("consumer delta does not equal +integrated volume; residual is {consumer_residual:.12e} m3"));
        }
        if close_enough(producer + consumer, 0.0, tolerance) {
            audit.passed(
                "PAIRED_WATER_CLOSURE",
                format!("paired residual is {paired_residual:.12e} m3"),
            );
        } else {
            audit.failed(
                "PAIRED_WATER_CLOSURE",
                format!(
                    "paired water inventories do not close; residual is {paired_residual:.12e} m3"
                ),
            );
        }
        if wet_dry.as_deref() == Some("dry") && volume > tolerance {
            audit.failed(
                "DRY_BOUNDARY_TRANSFER",
                "a dry boundary cannot report a positive transfer above its closure tolerance",
            );
        }
    }
    if let (Some(volume), Some(flux), Some(duration)) = (volume, flux, duration) {
        if flux < 0.0 {
            audit.failed(
                "MEAN_FLUX_SIGN",
                "mean volume flux must be non-negative under producer-to-consumer orientation",
            );
        } else if (flux * duration).is_finite()
            && close_enough(flux * duration, volume, tolerance.unwrap_or(0.0))
        {
            audit.passed(
                "MEAN_FLUX_INTEGRAL",
                "mean volume flux integrates to the declared volume within the volume closure tolerance",
            );
        } else {
            audit.failed(
                "MEAN_FLUX_INTEGRAL",
                format!(
                    "integrated mean flux residual is {} m3, exceeding the declared volume tolerance",
                    flux * duration - volume
                ),
            );
        }
    }

    let mass = at_path(receipt, &["water_transfer", "integrated_mass_kg"]).and_then(Value::as_f64);
    let density =
        at_path(receipt, &["water_transfer", "density_kg_per_m3"]).and_then(Value::as_f64);
    let mass_basis = string_at(receipt, &["water_transfer", "mass_conversion_basis"]);
    match mass {
        Some(mass) => match (density, volume, tolerance) {
            (Some(rho), Some(volume), Some(volume_tolerance))
                if rho > 0.0 && mass > 0.0 && volume_tolerance >= 0.0 =>
            {
                let expected_mass = rho * volume;
                let mass_tolerance = rho * volume_tolerance;
                if expected_mass.is_finite()
                    && mass_tolerance.is_finite()
                    && close_enough(mass, expected_mass, mass_tolerance)
                {
                    audit.passed(
                        "WATER_MASS_CONVERSION",
                        "integrated water mass is consistent with density and volume within the density-scaled volume tolerance",
                    );
                } else {
                    audit.failed(
                        "WATER_MASS_CONVERSION",
                        "integrated water mass is inconsistent with density multiplied by integrated volume within the declared volume tolerance",
                    );
                }
                if mass_basis.is_none() {
                    audit.failed(
                        "WATER_MASS_BASIS",
                        "mass conversion requires a non-empty declared basis",
                    );
                } else {
                    audit.passed("WATER_MASS_BASIS", "mass conversion basis is declared");
                }
            }
            _ => audit.failed(
                "WATER_MASS_CONVERSION_INPUTS",
                "integrated mass requires positive density, positive mass, a valid volume and a valid volume tolerance",
            ),
        },
        None => match at_path(receipt, &["water_transfer", "integrated_mass_kg"]) {
            None | Some(Value::Null) => {
                audit.passed(
                    "WATER_MASS_OPTIONAL",
                    "water mass is not asserted; volume remains a separate quantity",
                );
            }
            Some(_) => {
                audit.failed(
                    "WATER_MASS_VALUE",
                    "integrated_mass_kg must be a number or explicit null",
                );
            }
        }
    }

    let constituents = at_path(receipt, &["constituent_transfers"]).and_then(Value::as_array);
    let tolerances =
        at_path(receipt, &["closure_contract", "constituent_tolerances"]).and_then(Value::as_array);
    match (constituents, tolerances) {
        (Some(items), Some(declared_tolerances)) => {
            let mut tolerance_map = BTreeMap::<String, (f64, String)>::new();
            for entry in declared_tolerances {
                let name = entry
                    .get("constituent")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty());
                let unit = entry
                    .get("unit")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty());
                let declared = entry.get("tolerance").and_then(Value::as_f64);
                match (name, unit, declared) {
                    (Some(name), Some(unit), Some(value)) if value.is_finite() && value >= 0.0 => {
                        if tolerance_map.insert(name.to_owned(), (value, unit.to_owned())).is_some() {
                            audit.failed("CONSTITUENT_TOLERANCE_UNIQUE", format!("duplicate tolerance declaration for {name}"));
                        }
                    }
                    _ => audit.failed("CONSTITUENT_TOLERANCE_SHAPE", "each constituent tolerance needs a non-empty name/unit and non-negative finite value"),
                }
            }
            let mut seen = BTreeSet::new();
            for item in items {
                let name = item
                    .get("constituent")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty());
                let unit = item
                    .get("unit")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty());
                let kind = item.get("quantity_kind").and_then(Value::as_str);
                let basis = item
                    .get("basis")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty());
                let producer = item.get("producer_inventory_delta").and_then(Value::as_f64);
                let consumer = item.get("consumer_inventory_delta").and_then(Value::as_f64);
                let (
                    Some(name),
                    Some(unit),
                    Some(kind),
                    Some(basis),
                    Some(producer),
                    Some(consumer),
                ) = (name, unit, kind, basis, producer, consumer)
                else {
                    audit.failed("CONSTITUENT_RECORD_SHAPE", "constituent record is missing a name, unit, quantity kind, basis or finite inventory delta");
                    continue;
                };
                if !["mass", "moles", "energy", "volume", "other_declared"].contains(&kind) {
                    audit.failed(
                        "CONSTITUENT_QUANTITY_KIND",
                        format!("unsupported quantity kind {kind:?} for {name}"),
                    );
                }
                if !unit_matches_quantity_kind(kind, unit) {
                    audit.failed(
                        "CONSTITUENT_UNIT_DIMENSION",
                        format!(
                            "unit {unit:?} is not in the recognized unit family for quantity kind {kind:?}"
                        ),
                    );
                }
                if !seen.insert(name.to_owned()) {
                    audit.failed("CONSTITUENT_UNIQUE", format!("constituent {name:?} appears more than once; use one unambiguous record per constituent"));
                }
                if producer > 0.0 || consumer < 0.0 {
                    audit.failed(
                        "CONSTITUENT_SIGN",
                        format!("{name} violates producer-loss / consumer-gain sign convention"),
                    );
                } else {
                    audit.passed(
                        "CONSTITUENT_SIGN",
                        format!("{name} has producer-loss / consumer-gain signs"),
                    );
                }
                match tolerance_map.get(name) {
                    Some((limit, tolerance_unit)) if tolerance_unit == unit => {
                        if close_enough(producer, -consumer, *limit) {
                            audit.passed(
                                "CONSTITUENT_CLOSURE",
                                format!("{name} paired residual is within {limit} {unit}"),
                            );
                        } else {
                            audit.failed(
                                "CONSTITUENT_CLOSURE",
                                format!(
                                    "{name} paired residual {} exceeds {limit} {unit}",
                                    producer + consumer
                                ),
                            );
                        }
                    }
                    Some((_, tolerance_unit)) => audit.failed(
                        "CONSTITUENT_TOLERANCE_UNIT",
                        format!("{name} uses {unit} but its tolerance uses {tolerance_unit}"),
                    ),
                    None => audit.failed(
                        "CONSTITUENT_TOLERANCE_MISSING",
                        format!("no closure tolerance is declared for constituent {name}"),
                    ),
                }
                if basis.is_empty() {
                    audit.failed(
                        "CONSTITUENT_BASIS",
                        format!("{name} requires a non-empty quantity basis"),
                    );
                }
            }
            for name in tolerance_map.keys() {
                if !seen.contains(name) {
                    audit.failed(
                        "CONSTITUENT_TOLERANCE_UNUSED",
                        format!("a tolerance is declared for absent constituent {name}"),
                    );
                }
            }
        }
        _ => audit.failed(
            "CONSTITUENT_ARRAYS",
            "constituent_transfers and constituent_tolerances must both be arrays",
        ),
    }

    let evidence_class = check_allowed_string(
        receipt,
        &["evidence", "class"],
        &[
            "direct_observation",
            "derived_observation",
            "modelled_exchange",
            "reanalysis",
            "synthetic_fixture",
        ],
        "EVIDENCE_CLASS",
        &mut audit,
    );
    let lineage = check_allowed_string(
        receipt,
        &["evidence", "lineage_state"],
        &["known", "partial", "unknown"],
        "LINEAGE_STATE",
        &mut audit,
    );
    if lineage.as_deref() == Some("known") {
        audit.passed("LINEAGE_COMPLETE", "evidence lineage is declared known");
    } else if lineage.is_some() {
        audit.indeterminate(
            "LINEAGE_COMPLETE",
            "partial or unknown lineage cannot qualify as complete evidence",
        );
    }

    match at_path(receipt, &["evidence", "source_references"]).and_then(Value::as_array) {
        Some(refs) if !refs.is_empty() => {
            for reference in refs {
                let source_id = reference
                    .get("source_id")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty());
                let uri = reference
                    .get("uri_or_record_ref")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty());
                if source_id.is_none() || uri.is_none() {
                    audit.failed("SOURCE_REFERENCE_SHAPE", "each source reference requires a non-empty source_id and uri_or_record_ref");
                }
                if let Some(digest) = reference.get("digest").and_then(Value::as_str)
                    && !is_hex_digest(digest)
                {
                    audit.failed(
                        "SOURCE_DIGEST",
                        "source digest must be 64 hexadecimal characters",
                    );
                }
            }
            audit.passed(
                "SOURCE_REFERENCES_PRESENT",
                format!("{} source reference(s) supplied", refs.len()),
            );
        }
        Some(_) => audit.indeterminate(
            "SOURCE_REFERENCES_PRESENT",
            "no source references are available to trace this exchange",
        ),
        None => audit.failed(
            "SOURCE_REFERENCES_SHAPE",
            "source_references must be an array",
        ),
    }

    let assimilation = check_allowed_string(
        receipt,
        &["evidence", "assimilation_status"],
        &[
            "known_assimilated",
            "known_not_assimilated",
            "unknown",
            "not_applicable",
        ],
        "ASSIMILATION_STATUS",
        &mut audit,
    );
    if assimilation.as_deref() == Some("unknown") {
        audit.warning("ASSIMILATION_UNRESOLVED", "observation/model assimilation overlap is unknown; do not claim an independent holdout");
    }

    match at_path(receipt, &["uncertainty", "volume_standard_uncertainty_m3"]) {
        Some(value) if value.is_null() => audit.indeterminate(
            "VOLUME_UNCERTAINTY",
            "volume standard uncertainty is explicitly unknown",
        ),
        Some(value) => match value.as_f64() {
            Some(number) if number.is_finite() && number >= 0.0 => audit.passed(
                "VOLUME_UNCERTAINTY",
                "volume standard uncertainty is non-negative and declared",
            ),
            _ => audit.failed(
                "VOLUME_UNCERTAINTY",
                "volume standard uncertainty must be non-negative or explicit null",
            ),
        },
        None => audit.failed(
            "VOLUME_UNCERTAINTY",
            "volume standard uncertainty field is missing",
        ),
    }
    match at_path(receipt, &["uncertainty", "representativeness_error"]) {
        Some(Value::String(value)) if !value.trim().is_empty() => audit.passed(
            "REPRESENTATIVENESS_ERROR",
            "representativeness error is described",
        ),
        Some(Value::Null) => audit.indeterminate(
            "REPRESENTATIVENESS_ERROR",
            "representativeness error is unknown",
        ),
        _ => audit.failed(
            "REPRESENTATIVENESS_ERROR",
            "representativeness_error must be a non-empty string or null",
        ),
    }
    let correlation = check_allowed_string(
        receipt,
        &["uncertainty", "correlation_state"],
        &[
            "independent_claim_supported",
            "known_correlated",
            "unknown",
            "not_applicable",
        ],
        "CORRELATION_STATE",
        &mut audit,
    );
    if correlation.as_deref() == Some("known_correlated")
        && string_at(receipt, &["uncertainty", "covariance_reference"]).is_none()
    {
        audit.indeterminate(
            "COVARIANCE_REFERENCE",
            "known-correlated uncertainty requires a covariance reference",
        );
    }
    if correlation.as_deref() == Some("unknown") {
        audit.warning(
            "CORRELATION_UNRESOLVED",
            "correlation is unknown; this evaluator does not assume independence",
        );
    }
    if correlation.as_deref() == Some("independent_claim_supported") {
        audit.warning("INDEPENDENCE_NOT_VERIFIED", "independence support is carried as a claim; source independence is not independently verified here");
    }

    match string_at(receipt, &["closure_contract", "expected_relation"]).as_deref() {
        Some("equal_and_opposite_inventory_change") => audit.passed(
            "EXPECTED_RELATION",
            "equal-and-opposite paired inventory closure is the declared relation",
        ),
        _ => audit.failed(
            "EXPECTED_RELATION",
            "closure relation must be equal_and_opposite_inventory_change",
        ),
    }

    let completeness = check_allowed_string(
        receipt,
        &["completeness"],
        &["complete", "partial", "unknown"],
        "COMPLETENESS",
        &mut audit,
    );
    if completeness.as_deref() != Some("complete") && completeness.is_some() {
        audit.indeterminate(
            "EVIDENCE_COMPLETENESS",
            "partial or unknown receipt completeness is not assessable",
        );
    }
    let declared_disposition = check_allowed_string(
        receipt,
        &["disposition"],
        &[
            "assessable_synthetic",
            "assessable_observed",
            "assessable_modelled",
            "not_assessable",
            "invalid",
        ],
        "DECLARED_DISPOSITION",
        &mut audit,
    );
    if declared_disposition.as_deref() == Some("invalid") {
        audit.failed(
            "DECLARED_INVALID",
            "producer declares this exchange invalid",
        );
    } else if declared_disposition.as_deref() == Some("not_assessable") {
        audit.indeterminate(
            "DECLARED_NOT_ASSESSABLE",
            "producer declares this exchange not assessable; consumer must not upgrade it",
        );
    } else if completeness.as_deref() == Some("complete") && lineage.as_deref() == Some("known") {
        let expected = match evidence_class.as_deref() {
            Some("synthetic_fixture") => Some("assessable_synthetic"),
            Some("direct_observation" | "derived_observation") => Some("assessable_observed"),
            Some("modelled_exchange" | "reanalysis") => Some("assessable_modelled"),
            _ => None,
        };
        if let Some(expected) = expected {
            if declared_disposition.as_deref() == Some(expected) {
                audit.passed(
                    "DECLARED_DISPOSITION_MATCHES_EVIDENCE",
                    "declared disposition matches evidence class",
                );
            } else {
                audit.failed(
                    "DECLARED_DISPOSITION_MATCHES_EVIDENCE",
                    format!("evidence class requires disposition {expected:?}"),
                );
            }
        }
    }

    let outcome = if audit.invalid {
        Outcome::Invalid
    } else if audit.not_assessable {
        Outcome::NotAssessable
    } else {
        match evidence_class.as_deref() {
            Some("synthetic_fixture") => Outcome::AssessableSynthetic,
            Some("direct_observation" | "derived_observation") => Outcome::AssessableObserved,
            Some("modelled_exchange" | "reanalysis") => Outcome::AssessableModelled,
            _ => Outcome::NotAssessable,
        }
    };
    audit.warning("CLAIM_CEILING", CLAIM_CEILING);

    ExchangeEvaluation {
        exchange_id,
        evidence_class,
        outcome,
        checks: audit.checks,
        claim_ceiling: CLAIM_CEILING,
    }
}

fn finish_evaluation(
    receipt: &Value,
    audit: Audit,
    exchange_id: Option<String>,
    evidence_class: Option<String>,
) -> ExchangeEvaluation {
    let outcome = if audit.invalid {
        Outcome::Invalid
    } else {
        Outcome::NotAssessable
    };
    ExchangeEvaluation {
        exchange_id: exchange_id.or_else(|| string_at(receipt, &["exchange_id"])),
        evidence_class,
        outcome,
        checks: audit.checks,
        claim_ceiling: CLAIM_CEILING,
    }
}

/// Aggregate disposition for a bundle of paired exchange receipts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BundleDisposition {
    Assessable,
    NotAssessable,
    Invalid,
}

/// Evaluation result for a submitted receipt bundle.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BundleEvaluation {
    pub disposition: BundleDisposition,
    pub receipt_count: usize,
    pub reports: Vec<ExchangeEvaluation>,
}

/// Evaluate a receipt bundle and reject duplicate IDs within that bundle.
/// An empty bundle is not evidence of a successful exchange and is therefore
/// explicitly not assessable. Persistent replay protection remains the
/// evidence store's responsibility.
pub fn evaluate_bundle(receipts: &[Value]) -> BundleEvaluation {
    if receipts.is_empty() {
        return BundleEvaluation {
            disposition: BundleDisposition::NotAssessable,
            receipt_count: 0,
            reports: Vec::new(),
        };
    }

    let mut reports: Vec<_> = receipts.iter().map(evaluate_receipt).collect();
    for index in 0..reports.len() {
        let Some(id) = reports[index].exchange_id.clone() else {
            continue;
        };
        let duplicate = reports.iter().enumerate().any(|(other_index, report)| {
            other_index != index && report.exchange_id.as_deref() == Some(&id)
        });
        if duplicate {
            reports[index].invalidate(
                "EXCHANGE_ID_UNIQUE",
                "duplicate exchange_id appears in this bundle; every duplicate is invalidated",
            );
        }
    }

    let disposition = if reports
        .iter()
        .any(|report| report.outcome == Outcome::Invalid)
    {
        BundleDisposition::Invalid
    } else if reports
        .iter()
        .any(|report| report.outcome == Outcome::NotAssessable)
    {
        BundleDisposition::NotAssessable
    } else {
        BundleDisposition::Assessable
    };

    BundleEvaluation {
        disposition,
        receipt_count: reports.len(),
        reports,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture() -> Value {
        serde_json::from_str(include_str!(
            "../../../../docs/research/oceans/WATER_DOMAIN_EXCHANGE_TEMPLATE_V0_1.json"
        ))
        .expect("checked-in water exchange template must be valid JSON")
    }
    fn outcome(value: &Value) -> Outcome {
        evaluate_receipt(value).outcome
    }

    #[test]
    fn synthetic_known_answer_is_assessable_only_as_synthetic() {
        let report = evaluate_receipt(&fixture());
        assert_eq!(report.outcome, Outcome::AssessableSynthetic);
        assert!(
            report
                .checks
                .iter()
                .any(|c| c.code == "PAIRED_WATER_CLOSURE" && c.status == CheckStatus::Passed)
        );
        assert!(
            report
                .checks
                .iter()
                .any(|c| c.code == "CONSTITUENT_CLOSURE" && c.status == CheckStatus::Passed)
        );
    }
    #[test]
    fn producer_sign_reversal_is_invalid() {
        let mut v = fixture();
        v["water_transfer"]["producer_inventory_delta_m3"] = json!(100.0);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn producer_inventory_mismatch_is_invalid() {
        let mut v = fixture();
        v["water_transfer"]["producer_inventory_delta_m3"] = json!(-99.0);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn consumer_inventory_mismatch_is_invalid() {
        let mut v = fixture();
        v["water_transfer"]["consumer_inventory_delta_m3"] = json!(99.0);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn exact_declared_volume_tolerance_is_respected() {
        let mut v = fixture();
        v["closure_contract"]["volume_absolute_tolerance_m3"] = json!(0.1);
        v["water_transfer"]["producer_inventory_delta_m3"] = json!(-99.9);
        assert_eq!(outcome(&v), Outcome::AssessableSynthetic);
    }
    #[test]
    fn out_of_tolerance_volume_is_invalid() {
        let mut v = fixture();
        v["water_transfer"]["consumer_inventory_delta_m3"] = json!(99.0);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn rounded_mean_flux_is_accepted_within_volume_tolerance() {
        let mut v = fixture();
        v["water_transfer"]["mean_volume_flux_m3_per_s"] = json!(0.0277778);
        assert_eq!(outcome(&v), Outcome::AssessableSynthetic);
    }

    #[test]
    fn mean_flux_outside_volume_tolerance_is_invalid() {
        let mut v = fixture();
        v["water_transfer"]["mean_volume_flux_m3_per_s"] = json!(0.0278);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }

    #[test]
    fn unequal_model_steps_are_accepted_when_common_interval_integrates() {
        let v = fixture();
        assert_eq!(v["time_window"]["producer_step_seconds"], json!(300));
        assert_eq!(v["time_window"]["consumer_step_seconds"], json!(600));
        assert_eq!(outcome(&v), Outcome::AssessableSynthetic);
    }

    #[test]
    fn producer_and_consumer_support_without_overlap_are_invalid() {
        let mut v = fixture();
        v["time_window"]["consumer_support"]["start"] = json!("2026-01-01T02:00:00Z");
        v["time_window"]["consumer_support"]["end"] = json!("2026-01-01T03:00:00Z");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }

    #[test]
    fn exchange_interval_must_fit_both_model_supports() {
        let mut v = fixture();
        v["time_window"]["consumer_support"]["end"] = json!("2026-01-01T00:30:00Z");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }

    #[test]
    fn partial_common_support_window_is_accepted() {
        let mut v = fixture();
        v["time_window"]["producer_support"]["end"] = json!("2026-01-01T02:00:00Z");
        v["time_window"]["consumer_support"]["start"] = json!("2026-01-01T01:00:00Z");
        v["time_window"]["consumer_support"]["end"] = json!("2026-01-01T03:00:00Z");
        v["time_window"]["start"] = json!("2026-01-01T01:00:00Z");
        v["time_window"]["end"] = json!("2026-01-01T02:00:00Z");
        assert_eq!(outcome(&v), Outcome::AssessableSynthetic);
    }

    #[test]
    fn swapping_pair_roles_preserves_equal_opposite_closure() {
        let mut v = fixture();
        let producer = v["producer"].clone();
        v["producer"] = v["consumer"].clone();
        v["consumer"] = producer;

        let producer_class = v["medium"]["producer_class"].clone();
        v["medium"]["producer_class"] = v["medium"]["consumer_class"].clone();
        v["medium"]["consumer_class"] = producer_class;
        v["medium"]["transformation"] =
            json!("brackish-to-freshwater transformation under swapped model roles");

        // Inventory deltas remain negative for the newly named producer and
        // positive for the newly named consumer. v0.1 has no separate global
        // face-normal orientation, so this only tests role-label symmetry.

        assert_eq!(outcome(&v), Outcome::AssessableSynthetic);
    }

    #[test]
    fn quantity_kind_rejects_incompatible_recognized_unit() {
        let mut v = fixture();
        v["constituent_transfers"][0]["unit"] = json!("m3");
        v["closure_contract"]["constituent_tolerances"][0]["unit"] = json!("m3");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }

    #[test]
    fn mean_flux_must_integrate_to_declared_volume() {
        let mut v = fixture();
        v["water_transfer"]["mean_volume_flux_m3_per_s"] = json!(1.0);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn reversed_time_window_is_invalid() {
        let mut v = fixture();
        v["time_window"]["end"] = json!("2025-12-31T23:00:00Z");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn timezone_offsets_are_converted_before_duration_comparison() {
        let mut v = fixture();
        v["time_window"]["start"] = json!("2026-01-01T02:00:00+02:00");
        v["time_window"]["end"] = json!("2026-01-01T00:00:00Z");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn malformed_time_is_invalid() {
        let mut v = fixture();
        v["time_window"]["start"] = json!("not-a-time");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn constituent_imbalance_is_invalid_independently_of_water_closure() {
        let mut v = fixture();
        v["constituent_transfers"][0]["consumer_inventory_delta"] = json!(2.0);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn missing_constituent_tolerance_is_invalid() {
        let mut v = fixture();
        v["closure_contract"]["constituent_tolerances"] = json!([]);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn duplicate_constituent_rows_are_invalid() {
        let mut v = fixture();
        let duplicate = v["constituent_transfers"][0].clone();
        v["constituent_transfers"]
            .as_array_mut()
            .unwrap()
            .push(duplicate);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn omitted_optional_mass_is_not_a_failure() {
        let mut v = fixture();
        v["water_transfer"]
            .as_object_mut()
            .expect("water_transfer is an object")
            .remove("integrated_mass_kg");
        assert_eq!(outcome(&v), Outcome::AssessableSynthetic);
    }

    #[test]
    fn rounded_mass_is_accepted_with_density_scaled_volume_tolerance() {
        let mut v = fixture();
        v["water_transfer"]["integrated_mass_kg"] = json!(100000.5);
        assert_eq!(outcome(&v), Outcome::AssessableSynthetic);
    }

    #[test]
    fn mass_density_volume_inconsistency_is_invalid() {
        let mut v = fixture();
        v["water_transfer"]["integrated_mass_kg"] = json!(99998.0);
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn potable_class_requires_profile_and_release() {
        let mut v = fixture();
        v["medium"]["consumer_class"] = json!("potable_water");
        v["medium"]["quality_profile_id"] = Value::Null;
        v["medium"]["quality_release_ref"] = Value::Null;
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn changed_medium_requires_a_real_transformation_description() {
        let mut v = fixture();
        v["medium"]["transformation"] = json!("none");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn unknown_boundary_state_is_not_assessable() {
        let mut v = fixture();
        v["interface"]["wet_dry_state"] = json!("unknown");
        assert_eq!(outcome(&v), Outcome::NotAssessable);
    }
    #[test]
    fn partial_lineage_is_not_assessable() {
        let mut v = fixture();
        v["evidence"]["lineage_state"] = json!("partial");
        v["disposition"] = json!("not_assessable");
        assert_eq!(outcome(&v), Outcome::NotAssessable);
    }
    #[test]
    fn partial_completeness_is_not_assessable() {
        let mut v = fixture();
        v["completeness"] = json!("partial");
        v["disposition"] = json!("not_assessable");
        assert_eq!(outcome(&v), Outcome::NotAssessable);
    }
    #[test]
    fn unknown_volume_uncertainty_is_not_assessable() {
        let mut v = fixture();
        v["uncertainty"]["volume_standard_uncertainty_m3"] = Value::Null;
        assert_eq!(outcome(&v), Outcome::NotAssessable);
    }
    #[test]
    fn dry_boundary_cannot_carry_positive_transfer() {
        let mut v = fixture();
        v["interface"]["wet_dry_state"] = json!("dry");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn unknown_correlation_is_preserved_as_warning_not_independence() {
        let mut v = fixture();
        v["uncertainty"]["correlation_state"] = json!("unknown");
        let report = evaluate_receipt(&v);
        assert_eq!(report.outcome, Outcome::AssessableSynthetic);
        assert!(
            report
                .checks
                .iter()
                .any(|c| c.code == "CORRELATION_UNRESOLVED" && c.status == CheckStatus::Warning)
        );
    }
    #[test]
    fn non_utc_time_standard_is_not_assessable_without_conversion() {
        let mut v = fixture();
        v["time_window"]["time_standard"] = json!("TAI");
        let report = evaluate_receipt(&v);
        assert_eq!(report.outcome, Outcome::NotAssessable);
        assert!(report.checks.iter().any(|check| {
            check.code == "TIME_SCALE_UNSUPPORTED" && check.status == CheckStatus::NotAssessable
        }));
    }

    #[test]
    fn empty_bundle_is_not_assessable() {
        let report = evaluate_bundle(&[]);
        assert_eq!(report.disposition, BundleDisposition::NotAssessable);
        assert_eq!(report.receipt_count, 0);
        assert!(report.reports.is_empty());
    }

    #[test]
    fn duplicate_exchange_ids_in_bundle_invalidate_both_receipts() {
        let v = fixture();
        let report = evaluate_bundle(&[v.clone(), v]);
        assert_eq!(report.receipt_count, 2);
        assert_eq!(report.disposition, BundleDisposition::Invalid);
        assert!(report.reports.iter().all(|r| r.outcome == Outcome::Invalid));
        assert!(
            report
                .reports
                .iter()
                .all(|r| { r.checks.iter().any(|c| c.code == "EXCHANGE_ID_UNIQUE") })
        );
    }
    #[test]
    fn an_assessable_disposition_cannot_be_relabelled_as_observed() {
        let mut v = fixture();
        v["disposition"] = json!("assessable_observed");
        assert_eq!(outcome(&v), Outcome::Invalid);
    }
    #[test]
    fn frozen_challenge_catalog_executes_all_v01_cases_or_marks_them_deferred() {
        let catalog: Value = serde_json::from_str(include_str!(
            "../../../../docs/research/oceans/WATER_DOMAIN_EXCHANGE_CHALLENGES_V0_1.json"
        ))
        .expect("challenge catalog is valid JSON");
        let cases = catalog["cases"].as_array().expect("cases is an array");

        for case in cases {
            let case_id = case["case_id"].as_str().expect("case ID is a string");
            let stage = case["validation_stage"]
                .as_str()
                .expect("validation stage is declared");
            let expected = case["expected_outcome"]
                .as_str()
                .expect("expected outcome is declared");

            if stage == "deferred" {
                assert_eq!(case_id, "WEX-012");
                assert_eq!(expected, "deferred_v0_2");
                assert_eq!(
                    case["owner_issue"].as_str(),
                    Some("Luminous-Dynamics/symtropy#8048")
                );
                assert!(
                    case["defer_reason"]
                        .as_str()
                        .is_some_and(|reason| !reason.trim().is_empty())
                );
                continue;
            }

            let mut receipt = fixture();
            let actual = match case_id {
                "WEX-001" | "WEX-011" => {
                    if case_id == "WEX-011" {
                        receipt["time_window"]["producer_step_seconds"] = json!(300);
                        receipt["time_window"]["consumer_step_seconds"] = json!(600);
                    }
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-002" => {
                    receipt["water_transfer"]["producer_inventory_delta_m3"] = json!(100.0);
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-003" => {
                    receipt["water_transfer"]["producer_inventory_delta_m3"] = json!(-99.0);
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-004" => {
                    receipt["constituent_transfers"][0]["consumer_inventory_delta"] = json!(2.0);
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-005" => {
                    receipt["interface"]["wet_dry_state"] = json!("unknown");
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-006" => {
                    receipt["evidence"]["lineage_state"] = json!("partial");
                    receipt["disposition"] = json!("not_assessable");
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-007" => {
                    receipt["medium"]["transformation"] = json!("none");
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-008" => {
                    receipt["medium"]["consumer_class"] = json!("potable_water");
                    receipt["medium"]["quality_profile_id"] = Value::Null;
                    receipt["medium"]["quality_release_ref"] = Value::Null;
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                "WEX-009" => {
                    let bundle = evaluate_bundle(&[receipt.clone(), receipt]);
                    match bundle.disposition {
                        BundleDisposition::Assessable => "assessable",
                        BundleDisposition::NotAssessable => "not_assessable",
                        BundleDisposition::Invalid => "invalid",
                    }
                }
                "WEX-010" => {
                    receipt["time_window"]["consumer_support"]["start"] =
                        json!("2026-01-01T02:00:00Z");
                    receipt["time_window"]["consumer_support"]["end"] =
                        json!("2026-01-01T03:00:00Z");
                    match evaluate_receipt(&receipt).outcome {
                        Outcome::AssessableSynthetic => "assessable_synthetic",
                        Outcome::AssessableObserved => "assessable_observed",
                        Outcome::AssessableModelled => "assessable_modelled",
                        Outcome::NotAssessable => "not_assessable",
                        Outcome::Invalid => "invalid",
                    }
                }
                _ => panic!("unmapped challenge case {case_id}"),
            };

            assert_eq!(
                actual,
                expected,
                "{case_id} ({}) produced unexpected oracle disposition",
                case["name"].as_str().unwrap_or("unnamed case")
            );
        }
    }

    #[test]
    fn frozen_challenge_catalog_has_twelve_unique_cases() {
        let catalog: Value = serde_json::from_str(include_str!(
            "../../../../docs/research/oceans/WATER_DOMAIN_EXCHANGE_CHALLENGES_V0_1.json"
        ))
        .expect("challenge catalog is valid JSON");
        let cases = catalog["cases"].as_array().expect("cases is an array");
        assert_eq!(cases.len(), 12);
        let ids: BTreeSet<_> = cases
            .iter()
            .filter_map(|case| case["case_id"].as_str())
            .collect();
        assert_eq!(ids.len(), 12);
    }

    #[test]
    fn timestamp_parser_handles_leap_day() {
        assert!(parse_rfc3339("2024-02-29T00:00:00Z").is_some());
        assert!(parse_rfc3339("2025-02-29T00:00:00Z").is_none());
    }
}
