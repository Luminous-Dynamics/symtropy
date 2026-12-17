//! Deterministic, read-only assurance for time-indexed EV depot charging schedules.
//!
//! This crate composes the balanced AC feasibility screen from
//! symtropy-ev-depot-ac-screen. It evaluates explicit interval setpoints; it
//! does not optimize, repair, dispatch or authorize a live charging schedule.

use std::collections::{BTreeMap, BTreeSet};

use symtropy_ev_depot_ac_screen::{
    Branch, ModelError, RadialNetwork, SolverOptions, solve,
};

const CONNECTOR_ENERGY_NUMERATOR_DENOMINATOR: u128 = 3_600 * 10_000;
const ENERGY_NUMERATOR_DENOMINATOR: u128 = 3_600 * 10_000 * 10_000;
const MAX_INTERVALS: usize = 100_000;
const MAX_SESSIONS: usize = 10_000;
const MAX_MISSIONS: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScheduleDisposition {
    Pass,
    Fail,
    Indeterminate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyScheduleId,
    EmptyIntervals,
    EmptyMissionSet,
    TooManyIntervals,
    TooManySessions,
    TooManyMissions,
    EmptyIdentifier(&'static str),
    DuplicateIdentifier(&'static str, String),
    MultipleMissionsForVehicle(String),
    InvalidInterval(String),
    NonContiguousTimeline { previous_end_s: u64, next_start_s: u64 },
    InconsistentNetworkIdentity(String),
    InvalidReservePolicy,
    InvalidSolverOptions,
    UnknownMission(String),
    MissionVehicleMismatch(String),
    InvalidMissionContract(String),
    DepartureNotOnIntervalBoundary(String),
    UnknownChargingBus { session_id: String, bus_id: String },
    ChargingAtSlackBus(String),
    InvalidSession(String),
    SessionOutsideTimeline(String),
    SessionNotAlignedToIntervals(String),
    SessionAfterMissionDeparture(String),
    ResourceConflict { first: String, second: String, resource: String },
    NetworkRejected { interval_id: String, detail: String },
    ArithmeticOverflow(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Interval {
    pub interval_id: String,
    pub start_s: u64,
    pub end_s: u64,
    /// Feeder model with non-EV/background loads for this exact interval.
    pub network: RadialNetwork,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissionEnergyContract {
    pub mission_id: String,
    pub vehicle_id: String,
    pub departure_s: u64,
    pub initial_battery_energy_wh: u64,
    pub battery_capacity_wh: u64,
    pub minimum_departure_energy_wh: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChargeSession {
    pub session_id: String,
    pub mission_id: String,
    pub vehicle_id: String,
    /// One physical EVSE. v0.1 conservatively permits at most one active
    /// session per EVSE; multi-output shared-power EVSEs need a later model.
    pub evse_id: String,
    pub connector_id: String,
    pub bus_id: String,
    /// Half-open schedule window [start_s, end_s), aligned to interval edges.
    pub start_s: u64,
    pub end_s: u64,
    /// Active power at the EVSE AC input/bus, before conversion losses.
    pub site_power_w: u64,
    /// EVSE AC-input ceiling at the same boundary, in watts.
    pub evse_ac_input_limit_w: u64,
    /// Lagging AC-side power factor in basis points: 9,500 means 0.95.
    pub power_factor_bps: u16,
    /// AC-inlet to DC-connector efficiency in basis points.
    pub site_to_connector_efficiency_bps: u16,
    /// DC-connector to stored-battery-energy efficiency in basis points.
    pub connector_to_battery_efficiency_bps: u16,
    /// DC output limit at the charging connector, in watts.
    pub connector_limit_w: u64,
    /// Vehicle's instantaneous DC acceptance ceiling at the connector, in watts.
    pub vehicle_acceptance_limit_w: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReservePolicy {
    pub max_site_import_w: u64,
    /// Maximum apparent power at the site point of connection, in MVA.
    pub max_site_apparent_power_mva: f64,
    /// Allowed reverse active-power flow at the site point of connection.
    /// Zero means that any net export is a hard violation.
    pub max_site_export_w: u64,
    pub max_branch_loading_percent: f64,
    pub max_transformer_loading_percent: f64,
    /// Minimum margin to both declared voltage-band edges, in per-unit.
    pub voltage_headroom_pu: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScheduleInput {
    pub schedule_id: String,
    pub intervals: Vec<Interval>,
    pub sessions: Vec<ChargeSession>,
    pub missions: Vec<MissionEnergyContract>,
    pub reserve_policy: ReservePolicy,
    pub solver_options: SolverOptions,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntervalNetworkAudit {
    pub converged: bool,
    pub iterations: usize,
    pub network_feasible: bool,
    pub source_p_mw: f64,
    pub source_q_mvar: f64,
    pub source_s_mva: f64,
    pub source_import_w: f64,
    pub source_export_w: f64,
    pub network_losses_mw: f64,
    pub bus_voltage_pu: BTreeMap<String, f64>,
    pub branch_loading_percent: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct IntervalReport {
    pub interval_id: String,
    pub start_s: u64,
    pub end_s: u64,
    pub active_session_ids: Vec<String>,
    pub evse_input_energy_wh: u64,
    pub connector_output_energy_wh: u64,
    pub battery_energy_delivered_wh: u64,
    pub evse_conversion_loss_wh: u64,
    pub battery_conversion_loss_wh: u64,
    pub conversion_loss_wh: u64,
    pub network: Option<IntervalNetworkAudit>,
    pub violations: Vec<String>,
    pub disposition: ScheduleDisposition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissionReport {
    pub mission_id: String,
    pub vehicle_id: String,
    pub departure_s: u64,
    pub initial_battery_energy_wh: u64,
    pub scheduled_battery_energy_delivered_wh: u64,
    pub predicted_departure_energy_wh: u64,
    pub minimum_departure_energy_wh: u64,
    pub battery_capacity_wh: u64,
    pub departure_feasible: bool,
    pub violations: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScheduleReport {
    pub schedule_id: String,
    pub disposition: ScheduleDisposition,
    pub intervals: Vec<IntervalReport>,
    pub missions: Vec<MissionReport>,
    pub total_evse_input_energy_wh: u64,
    pub total_connector_output_energy_wh: u64,
    pub total_battery_energy_delivered_wh: u64,
    pub total_evse_conversion_loss_wh: u64,
    pub total_battery_conversion_loss_wh: u64,
    pub total_conversion_loss_wh: u64,
    pub total_mission_contract_failures: usize,
    pub unresolved_interval_count: usize,
}

fn checked_add_u128(
    left: u128,
    right: u128,
    context: &'static str,
) -> Result<u128, ScheduleError> {
    left.checked_add(right)
        .ok_or(ScheduleError::ArithmeticOverflow(context))
}

fn checked_session_energy_numerator(
    session: &ChargeSession,
    duration_s: u64,
) -> Result<(u128, u128, u128), ScheduleError> {
    let site = u128::from(session.site_power_w)
        .checked_mul(u128::from(duration_s))
        .ok_or(ScheduleError::ArithmeticOverflow("site energy numerator"))?;
    let connector = site
        .checked_mul(u128::from(session.site_to_connector_efficiency_bps))
        .ok_or(ScheduleError::ArithmeticOverflow("connector energy numerator"))?;
    let battery = connector
        .checked_mul(u128::from(session.connector_to_battery_efficiency_bps))
        .ok_or(ScheduleError::ArithmeticOverflow("battery energy numerator"))?;
    Ok((site, connector, battery))
}

fn network_identity_matches(reference: &RadialNetwork, candidate: &RadialNetwork) -> bool {
    if reference.case_id != candidate.case_id
        || reference.base_mva != candidate.base_mva
        || reference.base_kv_ll != candidate.base_kv_ll
        || reference.slack_bus != candidate.slack_bus
        || reference.slack_voltage_pu != candidate.slack_voltage_pu
        || reference.transformer_rating_mva != candidate.transformer_rating_mva
        || reference.voltage_min_pu != candidate.voltage_min_pu
        || reference.voltage_max_pu != candidate.voltage_max_pu
    {
        return false;
    }

    let mut reference_bus_ids: Vec<&str> =
        reference.buses.iter().map(|bus| bus.id.as_str()).collect();
    let mut candidate_bus_ids: Vec<&str> =
        candidate.buses.iter().map(|bus| bus.id.as_str()).collect();
    reference_bus_ids.sort_unstable();
    candidate_bus_ids.sort_unstable();
    if reference_bus_ids != candidate_bus_ids {
        return false;
    }

    let mut reference_branches: Vec<&Branch> = reference.branches.iter().collect();
    let mut candidate_branches: Vec<&Branch> = candidate.branches.iter().collect();
    reference_branches.sort_by(|a, b| {
        (&a.from_bus, &a.to_bus).cmp(&(&b.from_bus, &b.to_bus))
    });
    candidate_branches.sort_by(|a, b| {
        (&a.from_bus, &a.to_bus).cmp(&(&b.from_bus, &b.to_bus))
    });
    reference_branches == candidate_branches
}

fn validate_input(input: &ScheduleInput) -> Result<(), ScheduleError> {
    if input.schedule_id.trim().is_empty() {
        return Err(ScheduleError::EmptyScheduleId);
    }
    if input.intervals.is_empty() {
        return Err(ScheduleError::EmptyIntervals);
    }
    if input.missions.is_empty() {
        return Err(ScheduleError::EmptyMissionSet);
    }
    if input.intervals.len() > MAX_INTERVALS {
        return Err(ScheduleError::TooManyIntervals);
    }
    if input.sessions.len() > MAX_SESSIONS {
        return Err(ScheduleError::TooManySessions);
    }
    if input.missions.len() > MAX_MISSIONS {
        return Err(ScheduleError::TooManyMissions);
    }
    if input.solver_options.max_iterations == 0
        || !input.solver_options.tolerance_pu.is_finite()
        || input.solver_options.tolerance_pu <= 0.0
    {
        return Err(ScheduleError::InvalidSolverOptions);
    }
    let policy = &input.reserve_policy;
    if policy.max_site_import_w == 0
        || !policy.max_site_apparent_power_mva.is_finite()
        || policy.max_site_apparent_power_mva <= 0.0
        || !policy.max_branch_loading_percent.is_finite()
        || policy.max_branch_loading_percent <= 0.0
        || policy.max_branch_loading_percent > 100.0
        || !policy.max_transformer_loading_percent.is_finite()
        || policy.max_transformer_loading_percent <= 0.0
        || policy.max_transformer_loading_percent > 100.0
        || !policy.voltage_headroom_pu.is_finite()
        || policy.voltage_headroom_pu < 0.0
    {
        return Err(ScheduleError::InvalidReservePolicy);
    }

    let mut interval_ids = BTreeSet::new();
    for (index, interval) in input.intervals.iter().enumerate() {
        if interval.interval_id.trim().is_empty() {
            return Err(ScheduleError::EmptyIdentifier("interval_id"));
        }
        if !interval_ids.insert(interval.interval_id.clone()) {
            return Err(ScheduleError::DuplicateIdentifier(
                "interval_id",
                interval.interval_id.clone(),
            ));
        }
        if interval.start_s >= interval.end_s {
            return Err(ScheduleError::InvalidInterval(interval.interval_id.clone()));
        }
        if index > 0 {
            let previous = &input.intervals[index - 1];
            if previous.end_s != interval.start_s {
                return Err(ScheduleError::NonContiguousTimeline {
                    previous_end_s: previous.end_s,
                    next_start_s: interval.start_s,
                });
            }
            if !network_identity_matches(&input.intervals[0].network, &interval.network) {
                return Err(ScheduleError::InconsistentNetworkIdentity(
                    interval.interval_id.clone(),
                ));
            }
        }
        let voltage_span =
            interval.network.voltage_max_pu - interval.network.voltage_min_pu;
        if !voltage_span.is_finite()
            || voltage_span <= 0.0
            || policy.voltage_headroom_pu * 2.0 >= voltage_span
        {
            return Err(ScheduleError::InvalidReservePolicy);
        }
    }

    let timeline_start = input.intervals[0].start_s;
    let timeline_end = input.intervals.last().expect("nonempty checked").end_s;
    let mut missions = BTreeMap::new();
    let mut mission_vehicle_ids = BTreeSet::new();
    for mission in &input.missions {
        for (kind, value) in [
            ("mission_id", mission.mission_id.as_str()),
            ("vehicle_id", mission.vehicle_id.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(ScheduleError::EmptyIdentifier(kind));
            }
        }
        if missions
            .insert(mission.mission_id.clone(), mission)
            .is_some()
        {
            return Err(ScheduleError::DuplicateIdentifier(
                "mission_id",
                mission.mission_id.clone(),
            ));
        }
        if !mission_vehicle_ids.insert(mission.vehicle_id.clone()) {
            return Err(ScheduleError::MultipleMissionsForVehicle(
                mission.vehicle_id.clone(),
            ));
        }
        if mission.departure_s < timeline_start
            || mission.departure_s > timeline_end
            || mission.battery_capacity_wh == 0
            || mission.initial_battery_energy_wh > mission.battery_capacity_wh
            || mission.minimum_departure_energy_wh > mission.battery_capacity_wh
        {
            return Err(ScheduleError::InvalidMissionContract(
                mission.mission_id.clone(),
            ));
        }
        if !input.intervals.iter().any(|interval| {
            interval.start_s == mission.departure_s || interval.end_s == mission.departure_s
        }) {
            return Err(ScheduleError::DepartureNotOnIntervalBoundary(
                mission.mission_id.clone(),
            ));
        }
    }

    for session in &input.sessions {
        for (kind, value) in [
            ("session_id", session.session_id.as_str()),
            ("mission_id", session.mission_id.as_str()),
            ("vehicle_id", session.vehicle_id.as_str()),
            ("evse_id", session.evse_id.as_str()),
            ("connector_id", session.connector_id.as_str()),
            ("bus_id", session.bus_id.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(ScheduleError::EmptyIdentifier(kind));
            }
        }
        let mission = missions
            .get(&session.mission_id)
            .ok_or_else(|| ScheduleError::UnknownMission(session.mission_id.clone()))?;
        if mission.vehicle_id != session.vehicle_id {
            return Err(ScheduleError::MissionVehicleMismatch(
                session.session_id.clone(),
            ));
        }
        if session.start_s >= session.end_s
            || session.site_power_w == 0
            || session.evse_ac_input_limit_w == 0
            || session.site_power_w > session.evse_ac_input_limit_w
            || session.connector_limit_w == 0
            || session.vehicle_acceptance_limit_w == 0
            || session.power_factor_bps == 0
            || session.power_factor_bps > 10_000
            || session.site_to_connector_efficiency_bps == 0
            || session.site_to_connector_efficiency_bps > 10_000
            || session.connector_to_battery_efficiency_bps == 0
            || session.connector_to_battery_efficiency_bps > 10_000
            || u128::from(session.site_power_w)
                * u128::from(session.site_to_connector_efficiency_bps)
                > u128::from(session.connector_limit_w) * 10_000
            || u128::from(session.site_power_w)
                * u128::from(session.site_to_connector_efficiency_bps)
                > u128::from(session.vehicle_acceptance_limit_w) * 10_000
        {
            return Err(ScheduleError::InvalidSession(session.session_id.clone()));
        }
        if session.start_s < timeline_start || session.end_s > timeline_end {
            return Err(ScheduleError::SessionOutsideTimeline(
                session.session_id.clone(),
            ));
        }
        if session.end_s > mission.departure_s {
            return Err(ScheduleError::SessionAfterMissionDeparture(
                session.session_id.clone(),
            ));
        }
        let start_aligned = session.start_s == timeline_start
            || input.intervals.iter().any(|interval| interval.end_s == session.start_s);
        let end_aligned = session.end_s == timeline_end
            || input.intervals.iter().any(|interval| interval.end_s == session.end_s);
        if !start_aligned || !end_aligned {
            return Err(ScheduleError::SessionNotAlignedToIntervals(
                session.session_id.clone(),
            ));
        }
        let first_network = &input.intervals[0].network;
        if session.bus_id == first_network.slack_bus {
            return Err(ScheduleError::ChargingAtSlackBus(
                session.session_id.clone(),
            ));
        }
        if !first_network.buses.iter().any(|bus| bus.id == session.bus_id) {
            return Err(ScheduleError::UnknownChargingBus {
                session_id: session.session_id.clone(),
                bus_id: session.bus_id.clone(),
            });
        }
    }

    let mut session_ids = BTreeSet::new();
    for session in &input.sessions {
        if !session_ids.insert(session.session_id.clone()) {
            return Err(ScheduleError::DuplicateIdentifier(
                "session_id",
                session.session_id.clone(),
            ));
        }
    }

    // Conservative v0.1 equipment model: one active session per EVSE,
    // connector and vehicle. This rejects unmodelled shared-output behavior.
    let mut ordered_sessions: Vec<&ChargeSession> = input.sessions.iter().collect();
    ordered_sessions.sort_by(|a, b| a.session_id.cmp(&b.session_id));
    for i in 0..ordered_sessions.len() {
        for j in (i + 1)..ordered_sessions.len() {
            let first = ordered_sessions[i];
            let second = ordered_sessions[j];
            let overlaps = first.start_s < second.end_s && second.start_s < first.end_s;
            if !overlaps {
                continue;
            }
            let resource = if first.evse_id == second.evse_id {
                Some("evse_id")
            } else if first.connector_id == second.connector_id {
                Some("connector_id")
            } else if first.vehicle_id == second.vehicle_id {
                Some("vehicle_id")
            } else {
                None
            };
            if let Some(resource) = resource {
                return Err(ScheduleError::ResourceConflict {
                    first: first.session_id.clone(),
                    second: second.session_id.clone(),
                    resource: resource.to_owned(),
                });
            }
        }
    }
    Ok(())
}

fn mission_energy_numerators(
    input: &ScheduleInput,
) -> Result<BTreeMap<String, u128>, ScheduleError> {
    let mut totals = BTreeMap::new();
    for mission in &input.missions {
        totals.insert(mission.mission_id.clone(), 0_u128);
    }
    let mut sessions: Vec<&ChargeSession> = input.sessions.iter().collect();
    sessions.sort_by(|a, b| a.session_id.cmp(&b.session_id));
    for session in sessions {
        let duration_s = session.end_s - session.start_s;
        let (_, _, battery_numerator) =
            checked_session_energy_numerator(session, duration_s)?;
        let current = *totals
            .get(&session.mission_id)
            .expect("mission/session identity validated");
        totals.insert(
            session.mission_id.clone(),
            checked_add_u128(
                current,
                battery_numerator,
                "mission battery energy numerator",
            )?,
        );
    }
    Ok(totals)
}

fn interval_energy_numerators(
    sessions: &[&ChargeSession],
    duration_s: u64,
) -> Result<(u128, u128, u128), ScheduleError> {
    let mut site_total = 0_u128;
    let mut connector_total = 0_u128;
    let mut battery_total = 0_u128;
    for session in sessions {
        let (site, connector, battery) =
            checked_session_energy_numerator(session, duration_s)?;
        site_total = checked_add_u128(site_total, site, "interval EVSE energy")?;
        connector_total = checked_add_u128(
            connector_total,
            connector,
            "interval connector energy",
        )?;
        battery_total = checked_add_u128(
            battery_total,
            battery,
            "interval battery energy",
        )?;
    }
    Ok((site_total, connector_total, battery_total))
}

fn rounded_energy_wh(numerator: u128) -> Result<u64, ScheduleError> {
    let wh = numerator / ENERGY_NUMERATOR_DENOMINATOR;
    u64::try_from(wh).map_err(|_| ScheduleError::ArithmeticOverflow("battery energy Wh output"))
}

fn rounded_site_energy_wh(numerator: u128) -> Result<u64, ScheduleError> {
    let wh = numerator / 3_600;
    u64::try_from(wh).map_err(|_| ScheduleError::ArithmeticOverflow("site energy Wh output"))
}

fn rounded_connector_energy_wh(numerator: u128) -> Result<u64, ScheduleError> {
    let wh = numerator / CONNECTOR_ENERGY_NUMERATOR_DENOMINATOR;
    u64::try_from(wh)
        .map_err(|_| ScheduleError::ArithmeticOverflow("connector energy Wh output"))
}

fn summarize_network(
    interval: &Interval,
    active_sessions: &[&ChargeSession],
    policy: &ReservePolicy,
    options: SolverOptions,
) -> Result<(IntervalNetworkAudit, Vec<String>), ScheduleError> {
    let mut network = interval.network.clone();
    // Canonicalize network collection order before any floating-point solve.
    network.buses.sort_by(|a, b| a.id.cmp(&b.id));
    network.branches.sort_by(|a, b| {
        (&a.from_bus, &a.to_bus).cmp(&(&b.from_bus, &b.to_bus))
    });
    let mut ordered: Vec<&ChargeSession> = active_sessions.to_vec();
    ordered.sort_by(|a, b| a.session_id.cmp(&b.session_id));

    for session in &ordered {
        let bus = network
            .buses
            .iter_mut()
            .find(|bus| bus.id == session.bus_id)
            .ok_or_else(|| ScheduleError::UnknownChargingBus {
                session_id: session.session_id.clone(),
                bus_id: session.bus_id.clone(),
            })?;
        let p_mw = session.site_power_w as f64 / 1_000_000.0;
        let pf = f64::from(session.power_factor_bps) / 10_000.0;
        let q_mvar = p_mw * (1.0 - pf * pf).sqrt() / pf;
        bus.p_mw += p_mw;
        bus.q_mvar += q_mvar;
    }

    let result = match solve(&network, options) {
        Ok(result) => result,
        Err(ModelError::NumericalFailure) => {
            return Ok((
                IntervalNetworkAudit {
                    converged: false,
                    iterations: 0,
                    network_feasible: false,
                    source_p_mw: 0.0,
                    source_q_mvar: 0.0,
                    source_s_mva: 0.0,
                    source_import_w: 0.0,
                    source_export_w: 0.0,
                    network_losses_mw: 0.0,
                    bus_voltage_pu: BTreeMap::new(),
                    branch_loading_percent: BTreeMap::new(),
                },
                vec!["network solver returned a numerical failure".to_owned()],
            ));
        }
        Err(error) => {
            return Err(ScheduleError::NetworkRejected {
                interval_id: interval.interval_id.clone(),
                detail: format!("{error:?}"),
            });
        }
    };

    let source_import_w = result.source_p_mw.max(0.0) * 1_000_000.0;
    let source_export_w = (-result.source_p_mw).max(0.0) * 1_000_000.0;
    let mut violations = Vec::new();
    if !result.converged {
        violations.push("network power flow did not converge".to_owned());
    }
    for violation in &result.voltage_violations {
        violations.push(format!("network voltage limit: {violation}"));
    }
    for violation in &result.branch_thermal_violations {
        violations.push(format!("branch thermal limit: {violation}"));
    }
    if result.transformer_violated {
        violations.push("network transformer apparent-power limit exceeded".to_owned());
    }
    if source_import_w > policy.max_site_import_w as f64 + 1.0e-6 {
        violations.push(format!(
            "site import {:.3} W exceeds {} W",
            source_import_w, policy.max_site_import_w
        ));
    }
    if source_export_w > policy.max_site_export_w as f64 + 1.0e-6 {
        violations.push(format!(
            "site export {:.3} W exceeds {} W",
            source_export_w, policy.max_site_export_w
        ));
    }
    if result.source_s_mva > policy.max_site_apparent_power_mva + 1.0e-9 {
        violations.push(format!(
            "site apparent power {:.6} MVA exceeds {:.6} MVA",
            result.source_s_mva, policy.max_site_apparent_power_mva
        ));
    }
    if result.transformer_loading_percent > policy.max_transformer_loading_percent + 1.0e-9 {
        violations.push(format!(
            "transformer reserve ceiling {:.6}% exceeds {:.6}%",
            result.transformer_loading_percent,
            policy.max_transformer_loading_percent
        ));
    }
    for (branch_id, loading) in &result.branch_loading_percent {
        if *loading > policy.max_branch_loading_percent + 1.0e-9 {
            violations.push(format!(
                "branch {branch_id} reserve ceiling {:.6}% exceeds {:.6}%",
                loading, policy.max_branch_loading_percent
            ));
        }
    }
    for (bus_id, voltage) in &result.bus_voltage_pu {
        let minimum = interval.network.voltage_min_pu + policy.voltage_headroom_pu;
        let maximum = interval.network.voltage_max_pu - policy.voltage_headroom_pu;
        if *voltage < minimum - 1.0e-9 || *voltage > maximum + 1.0e-9 {
            violations.push(format!(
                "bus {bus_id} voltage {:.8} p.u. violates reserve band [{:.8}, {:.8}]",
                voltage, minimum, maximum
            ));
        }
    }
    violations.sort();

    let mut bus_voltage_pu = BTreeMap::new();
    for (bus_id, value) in &result.bus_voltage_pu {
        bus_voltage_pu.insert(bus_id.clone(), *value);
    }
    let mut branch_loading_percent = BTreeMap::new();
    for (branch_id, value) in &result.branch_loading_percent {
        branch_loading_percent.insert(branch_id.clone(), *value);
    }
    Ok((
        IntervalNetworkAudit {
            converged: result.converged,
            iterations: result.iterations,
            network_feasible: result.feasible,
            source_p_mw: result.source_p_mw,
            source_q_mvar: result.source_q_mvar,
            source_s_mva: result.source_s_mva,
            source_import_w,
            source_export_w,
            network_losses_mw: result.network_losses_mw,
            bus_voltage_pu,
            branch_loading_percent,
        },
        violations,
    ))
}

/// Evaluate a complete, aligned time-series schedule against mission energy,
/// EVSE/vehicle limits, a site import cap, and the balanced AC screen.
///
/// All power/energy inputs are integer SI units. AC network calculations use
/// the balanced feeder model's floating-point per-unit solver. This function
/// is deterministic and read-only; it never schedules or controls equipment.
pub fn evaluate_schedule(input: &ScheduleInput) -> Result<ScheduleReport, ScheduleError> {
    validate_input(input)?;

    let mut interval_reports = Vec::with_capacity(input.intervals.len());
    let mut overall_failed = false;
    let mut overall_indeterminate = false;
    let mut total_site_numerator = 0_u128;
    let mut total_connector_numerator = 0_u128;
    let mut total_battery_numerator = 0_u128;
    let total_mission_energy = mission_energy_numerators(input)?;
    let mut unresolved_interval_count = 0_usize;

    let mut ordered_sessions: Vec<&ChargeSession> = input.sessions.iter().collect();
    ordered_sessions.sort_by(|a, b| a.session_id.cmp(&b.session_id));

    for interval in &input.intervals {
        let duration_s = interval.end_s - interval.start_s;
        let active: Vec<&ChargeSession> = ordered_sessions
            .iter()
            .copied()
            .filter(|session| {
                session.start_s <= interval.start_s && session.end_s >= interval.end_s
            })
            .collect();

        let (site_numerator, connector_numerator, battery_numerator) =
            interval_energy_numerators(&active, duration_s)?;
        total_site_numerator = checked_add_u128(
            total_site_numerator,
            site_numerator,
            "schedule EVSE energy",
        )?;
        total_connector_numerator = checked_add_u128(
            total_connector_numerator,
            connector_numerator,
            "schedule connector energy",
        )?;
        total_battery_numerator = checked_add_u128(
            total_battery_numerator,
            battery_numerator,
            "schedule battery energy",
        )?;

        let (network, mut violations) = summarize_network(
            interval,
            &active,
            &input.reserve_policy,
            input.solver_options,
        )?;
        if !network.converged {
            unresolved_interval_count += 1;
        }
        let known_hard_violation = violations.iter().any(|violation| {
            violation != "network power flow did not converge"
                && violation != "network solver returned a numerical failure"
        }) || (network.converged && !network.network_feasible);
        let disposition = if known_hard_violation {
            overall_failed = true;
            ScheduleDisposition::Fail
        } else if !network.converged {
            overall_indeterminate = true;
            ScheduleDisposition::Indeterminate
        } else if !violations.is_empty() || !network.network_feasible {
            overall_failed = true;
            ScheduleDisposition::Fail
        } else {
            ScheduleDisposition::Pass
        };

        // Keep this vector explicitly sorted for reproducible output.
        violations.sort();
        let site_wh = rounded_site_energy_wh(site_numerator)?;
        let connector_wh = rounded_connector_energy_wh(connector_numerator)?;
        let battery_wh = rounded_energy_wh(battery_numerator)?;
        interval_reports.push(IntervalReport {
            interval_id: interval.interval_id.clone(),
            start_s: interval.start_s,
            end_s: interval.end_s,
            active_session_ids: active
                .iter()
                .map(|session| session.session_id.clone())
                .collect(),
            evse_input_energy_wh: site_wh,
            connector_output_energy_wh: connector_wh,
            battery_energy_delivered_wh: battery_wh,
            evse_conversion_loss_wh: site_wh.saturating_sub(connector_wh),
            battery_conversion_loss_wh: connector_wh.saturating_sub(battery_wh),
            conversion_loss_wh: site_wh.saturating_sub(battery_wh),
            network: Some(network),
            violations,
            disposition,
        });
    }

    let mut mission_reports = Vec::with_capacity(input.missions.len());
    let mut mission_contract_failures = 0_usize;
    let mut missions: Vec<&MissionEnergyContract> = input.missions.iter().collect();
    missions.sort_by(|a, b| a.mission_id.cmp(&b.mission_id));
    for mission in missions {
        let numerator = *total_mission_energy
            .get(&mission.mission_id)
            .expect("mission identity validated");
        let delivered_wh = rounded_energy_wh(numerator)?;
        let departure_energy_wh = mission
            .initial_battery_energy_wh
            .checked_add(delivered_wh)
            .ok_or(ScheduleError::ArithmeticOverflow("mission departure energy"))?;
        let mut violations = Vec::new();
        if departure_energy_wh > mission.battery_capacity_wh {
            violations.push(format!(
                "scheduled departure energy {} Wh exceeds capacity {} Wh",
                departure_energy_wh, mission.battery_capacity_wh
            ));
        }
        if departure_energy_wh < mission.minimum_departure_energy_wh {
            violations.push(format!(
                "departure energy {} Wh is below required {} Wh",
                departure_energy_wh, mission.minimum_departure_energy_wh
            ));
        }
        let departure_feasible = violations.is_empty();
        if !departure_feasible {
            mission_contract_failures += 1;
            overall_failed = true;
        }
        mission_reports.push(MissionReport {
            mission_id: mission.mission_id.clone(),
            vehicle_id: mission.vehicle_id.clone(),
            departure_s: mission.departure_s,
            initial_battery_energy_wh: mission.initial_battery_energy_wh,
            scheduled_battery_energy_delivered_wh: delivered_wh,
            predicted_departure_energy_wh: departure_energy_wh,
            minimum_departure_energy_wh: mission.minimum_departure_energy_wh,
            battery_capacity_wh: mission.battery_capacity_wh,
            departure_feasible,
            violations,
        });
    }

    let total_site_wh = rounded_site_energy_wh(total_site_numerator)?;
    let total_connector_wh = rounded_connector_energy_wh(total_connector_numerator)?;
    let total_battery_wh = rounded_energy_wh(total_battery_numerator)?;
    let total_evse_loss_wh = total_site_wh.saturating_sub(total_connector_wh);
    let total_battery_loss_wh = total_connector_wh.saturating_sub(total_battery_wh);
    let total_loss_wh = total_site_wh.saturating_sub(total_battery_wh);
    let disposition = if overall_failed {
        ScheduleDisposition::Fail
    } else if overall_indeterminate {
        ScheduleDisposition::Indeterminate
    } else {
        ScheduleDisposition::Pass
    };

    Ok(ScheduleReport {
        schedule_id: input.schedule_id.clone(),
        disposition,
        intervals: interval_reports,
        missions: mission_reports,
        total_evse_input_energy_wh: total_site_wh,
        total_connector_output_energy_wh: total_connector_wh,
        total_battery_energy_delivered_wh: total_battery_wh,
        total_evse_conversion_loss_wh: total_evse_loss_wh,
        total_battery_conversion_loss_wh: total_battery_loss_wh,
        total_conversion_loss_wh: total_loss_wh,
        total_mission_contract_failures: mission_contract_failures,
        unresolved_interval_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn network(case_id: &str) -> RadialNetwork {
        RadialNetwork {
            case_id: case_id.to_owned(),
            base_mva: 1.0,
            base_kv_ll: 11.0,
            slack_bus: "source".to_owned(),
            slack_voltage_pu: 1.0,
            buses: vec![
                symtropy_ev_depot_ac_screen::Bus {
                    id: "source".to_owned(),
                    p_mw: 0.0,
                    q_mvar: 0.0,
                },
                symtropy_ev_depot_ac_screen::Bus {
                    id: "depot".to_owned(),
                    p_mw: 0.02,
                    q_mvar: 0.005,
                },
            ],
            branches: vec![Branch {
                from_bus: "source".to_owned(),
                to_bus: "depot".to_owned(),
                r_ohm: 0.1,
                x_ohm: 0.2,
                ampacity_a: 100.0,
            }],
            transformer_rating_mva: 1.0,
            voltage_min_pu: 0.9,
            voltage_max_pu: 1.1,
        }
    }

    fn valid_input() -> ScheduleInput {
        ScheduleInput {
            schedule_id: "synthetic-one-hour".to_owned(),
            intervals: vec![Interval {
                interval_id: "interval-000".to_owned(),
                start_s: 0,
                end_s: 3_600,
                network: network("synthetic-feeder"),
            }],
            sessions: vec![ChargeSession {
                session_id: "session-000".to_owned(),
                mission_id: "mission-000".to_owned(),
                vehicle_id: "vehicle-000".to_owned(),
                evse_id: "evse-000".to_owned(),
                connector_id: "connector-000".to_owned(),
                bus_id: "depot".to_owned(),
                start_s: 0,
                end_s: 3_600,
                site_power_w: 20_000,
                power_factor_bps: 9_500,
                evse_ac_input_limit_w: 22_000,
                site_to_connector_efficiency_bps: 9_500,
                connector_to_battery_efficiency_bps: 9_900,
                connector_limit_w: 22_000,
                vehicle_acceptance_limit_w: 25_000,
            }],
            missions: vec![MissionEnergyContract {
                mission_id: "mission-000".to_owned(),
                vehicle_id: "vehicle-000".to_owned(),
                departure_s: 3_600,
                initial_battery_energy_wh: 20_000,
                battery_capacity_wh: 100_000,
                minimum_departure_energy_wh: 38_000,
            }],
            reserve_policy: ReservePolicy {
                max_site_import_w: 100_000,
                max_site_apparent_power_mva: 0.5,
                max_site_export_w: 0,
                max_branch_loading_percent: 90.0,
                max_transformer_loading_percent: 90.0,
                voltage_headroom_pu: 0.01,
            },
            solver_options: SolverOptions {
                max_iterations: 100,
                tolerance_pu: 1.0e-10,
            },
        }
    }

    #[test]
    fn complete_schedule_passes_and_energy_reconciles() {
        let report = evaluate_schedule(&valid_input()).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Pass);
        assert_eq!(report.total_evse_input_energy_wh, 20_000);
        assert_eq!(report.total_connector_output_energy_wh, 19_000);
        assert_eq!(report.total_battery_energy_delivered_wh, 18_810);
        assert_eq!(report.total_evse_conversion_loss_wh, 1_000);
        assert_eq!(report.total_battery_conversion_loss_wh, 190);
        assert_eq!(report.total_conversion_loss_wh, 1_190);
        assert_eq!(report.total_mission_contract_failures, 0);
        assert_eq!(
            report.missions[0].predicted_departure_energy_wh,
            38_810
        );
        assert_eq!(report.unresolved_interval_count, 0);
    }

    #[test]
    fn empty_mission_set_cannot_pass() {
        let mut input = valid_input();
        input.missions.clear();
        assert_eq!(
            evaluate_schedule(&input),
            Err(ScheduleError::EmptyMissionSet)
        );
    }

    #[test]
    fn nonconverged_interval_is_indeterminate_and_counted() {
        let mut input = valid_input();
        input.solver_options.max_iterations = 1;
        input.solver_options.tolerance_pu = 1.0e-12;
        let report = evaluate_schedule(&input).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Indeterminate);
        assert_eq!(report.intervals[0].disposition, ScheduleDisposition::Indeterminate);
        assert_eq!(report.unresolved_interval_count, 1);
    }

    #[test]
    fn missed_departure_energy_is_a_hard_failure() {
        let mut input = valid_input();
        input.missions[0].initial_battery_energy_wh = 0;
        input.missions[0].minimum_departure_energy_wh = 20_000;
        let report = evaluate_schedule(&input).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Fail);
        assert_eq!(report.total_mission_contract_failures, 1);
        assert!(!report.missions[0].departure_feasible);
    }

    #[test]
    fn connector_or_evse_cannot_be_double_booked() {
        let mut input = valid_input();
        input.sessions.push(ChargeSession {
            session_id: "session-001".to_owned(),
            mission_id: "mission-001".to_owned(),
            vehicle_id: "vehicle-001".to_owned(),
            evse_id: "evse-000".to_owned(),
            connector_id: "connector-001".to_owned(),
            bus_id: "depot".to_owned(),
            start_s: 0,
            end_s: 3_600,
            site_power_w: 10_000,
            power_factor_bps: 10_000,
            evse_ac_input_limit_w: 22_000,
            site_to_connector_efficiency_bps: 10_000,
            connector_to_battery_efficiency_bps: 10_000,
            connector_limit_w: 22_000,
            vehicle_acceptance_limit_w: 22_000,
        });
        input.missions.push(MissionEnergyContract {
            mission_id: "mission-001".to_owned(),
            vehicle_id: "vehicle-001".to_owned(),
            departure_s: 3_600,
            initial_battery_energy_wh: 0,
            battery_capacity_wh: 50_000,
            minimum_departure_energy_wh: 0,
        });
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::ResourceConflict { resource, .. }) if resource == "evse_id"
        ));
    }

    #[test]
    fn timeline_gaps_are_rejected() {
        let mut input = valid_input();
        input.intervals = vec![
            Interval {
                interval_id: "a".to_owned(),
                start_s: 0,
                end_s: 1_800,
                network: network("synthetic-feeder"),
            },
            Interval {
                interval_id: "b".to_owned(),
                start_s: 1_801,
                end_s: 3_600,
                network: network("synthetic-feeder"),
            },
        ];
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::NonContiguousTimeline { .. })
        ));
    }

    #[test]
    fn every_interval_is_screened_and_network_violations_fail() {
        let mut input = valid_input();
        input.intervals[0].network.branches[0].ampacity_a = 1.0;
        let report = evaluate_schedule(&input).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Fail);
        assert_eq!(report.intervals[0].disposition, ScheduleDisposition::Fail);
        assert!(!report.intervals[0].violations.is_empty());
    }

    #[test]
    fn session_power_must_respect_connector_and_vehicle_limits() {
        let mut input = valid_input();
        input.sessions[0].connector_limit_w = 18_999;
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::InvalidSession(_))
        ));

        let mut input = valid_input();
        input.sessions[0].vehicle_acceptance_limit_w = 18_999;
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::InvalidSession(_))
        ));
    }

    #[test]
    fn ac_input_power_must_respect_the_evse_input_limit() {
        let mut input = valid_input();
        input.sessions[0].evse_ac_input_limit_w = 19_999;
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::InvalidSession(_))
        ));
    }

    #[test]
    fn sessions_must_end_before_departure_and_on_interval_boundaries() {
        let mut input = valid_input();
        input.sessions[0].end_s = 3_600;
        input.missions[0].departure_s = 1_800;
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::SessionAfterMissionDeparture(_))
        ));

        let mut input = valid_input();
        input.sessions[0].start_s = 1;
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::SessionNotAlignedToIntervals(_))
        ));
    }

    #[test]
    fn input_session_order_does_not_change_report() {
        let mut input = valid_input();
        input.sessions.push(ChargeSession {
            session_id: "session-001".to_owned(),
            mission_id: "mission-001".to_owned(),
            vehicle_id: "vehicle-001".to_owned(),
            evse_id: "evse-001".to_owned(),
            connector_id: "connector-001".to_owned(),
            bus_id: "depot".to_owned(),
            start_s: 0,
            end_s: 3_600,
            site_power_w: 10_000,
            power_factor_bps: 10_000,
            evse_ac_input_limit_w: 22_000,
            site_to_connector_efficiency_bps: 10_000,
            connector_to_battery_efficiency_bps: 10_000,
            connector_limit_w: 22_000,
            vehicle_acceptance_limit_w: 22_000,
        });
        input.missions.push(MissionEnergyContract {
            mission_id: "mission-001".to_owned(),
            vehicle_id: "vehicle-001".to_owned(),
            departure_s: 3_600,
            initial_battery_energy_wh: 0,
            battery_capacity_wh: 50_000,
            minimum_departure_energy_wh: 0,
        });
        let mut other = input.clone();
        other.sessions.reverse();
        let first = evaluate_schedule(&input).unwrap();
        let second = evaluate_schedule(&other).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.intervals[0].active_session_ids.len(), 2);
    }

    #[test]
    fn every_interval_is_screened_and_wh_rounding_is_consistent() {
        let mut input = valid_input();
        let mut second_network = network("synthetic-feeder");
        second_network.buses[1].p_mw = 0.03;
        input.intervals = vec![
            Interval {
                interval_id: "interval-000".to_owned(),
                start_s: 0,
                end_s: 1_800,
                network: network("synthetic-feeder"),
            },
            Interval {
                interval_id: "interval-001".to_owned(),
                start_s: 1_800,
                end_s: 3_600,
                network: second_network,
            },
        ];
        let report = evaluate_schedule(&input).unwrap();
        let mut shuffled = input.clone();
        shuffled.intervals[1].network.buses.reverse();
        shuffled.intervals[1].network.branches.reverse();
        let shuffled_report = evaluate_schedule(&shuffled).unwrap();
        assert_eq!(report, shuffled_report);
        assert_eq!(report.disposition, ScheduleDisposition::Pass);
        assert_eq!(report.intervals.len(), 2);
        assert_eq!(report.intervals[0].evse_input_energy_wh, 10_000);
        assert_eq!(report.intervals[1].evse_input_energy_wh, 10_000);
        assert_eq!(report.intervals[0].connector_output_energy_wh, 9_500);
        assert_eq!(report.intervals[1].connector_output_energy_wh, 9_500);
        assert_eq!(report.intervals[0].battery_energy_delivered_wh, 9_405);
        assert_eq!(report.intervals[1].battery_energy_delivered_wh, 9_405);
        assert_eq!(report.total_evse_input_energy_wh, 20_000);
        assert_eq!(report.total_connector_output_energy_wh, 19_000);
        assert_eq!(report.total_battery_energy_delivered_wh, 18_810);
        assert_eq!(report.total_evse_conversion_loss_wh, 1_000);
        assert_eq!(report.total_battery_conversion_loss_wh, 190);
        assert_eq!(report.total_conversion_loss_wh, 1_190);
    }

    #[test]
    fn site_import_limit_is_a_hard_gate() {
        let mut input = valid_input();
        input.reserve_policy.max_site_import_w = 30_000;
        let report = evaluate_schedule(&input).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Fail);
        assert!(report.intervals[0]
            .violations
            .iter()
            .any(|violation| violation.contains("site import")));
    }

    #[test]
    fn site_apparent_power_limit_is_a_hard_gate() {
        let mut input = valid_input();
        input.reserve_policy.max_site_apparent_power_mva = 0.03;
        let report = evaluate_schedule(&input).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Fail);
        assert!(report.intervals[0]
            .violations
            .iter()
            .any(|violation| violation.contains("site apparent power")));
    }

    #[test]
    fn reverse_power_flow_obeys_an_explicit_export_limit() {
        let mut input = valid_input();
        input.intervals[0].network.buses[1].p_mw = -0.05;
        input.intervals[0].network.buses[1].q_mvar = 0.0;
        let report = evaluate_schedule(&input).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Fail);
        assert!(report.intervals[0]
            .network
            .as_ref()
            .unwrap()
            .source_export_w
            > 0.0);
        assert!(report.intervals[0]
            .violations
            .iter()
            .any(|violation| violation.contains("site export")));
    }

    #[test]
    fn charging_past_battery_capacity_is_a_mission_failure() {
        let mut input = valid_input();
        input.missions[0].initial_battery_energy_wh = 95_000;
        let report = evaluate_schedule(&input).unwrap();
        assert_eq!(report.disposition, ScheduleDisposition::Fail);
        assert!(!report.missions[0].departure_feasible);
        assert!(report.missions[0]
            .violations
            .iter()
            .any(|violation| violation.contains("exceeds capacity")));
    }

    #[test]
    fn mission_departure_must_be_an_exact_interval_boundary() {
        let mut input = valid_input();
        input.missions[0].departure_s = 3_599;
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::DepartureNotOnIntervalBoundary(_))
        ));
    }

    #[test]
    fn sequential_missions_for_one_vehicle_are_rejected_without_soc_carryover() {
        let mut input = valid_input();
        input.missions.push(MissionEnergyContract {
            mission_id: "mission-001".to_owned(),
            vehicle_id: "vehicle-000".to_owned(),
            departure_s: 3_600,
            initial_battery_energy_wh: 20_000,
            battery_capacity_wh: 100_000,
            minimum_departure_energy_wh: 20_000,
        });
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::MultipleMissionsForVehicle(vehicle))
                if vehicle == "vehicle-000"
        ));
    }

    #[test]
    fn missing_or_inconsistent_feeder_identity_is_rejected() {
        let mut input = valid_input();
        let mut next = network("other-feeder");
        next.buses[1].p_mw = 0.03;
        input.intervals.push(Interval {
            interval_id: "interval-001".to_owned(),
            start_s: 3_600,
            end_s: 7_200,
            network: next,
        });
        assert!(matches!(
            evaluate_schedule(&input),
            Err(ScheduleError::InconsistentNetworkIdentity(_))
        ));
    }
}
