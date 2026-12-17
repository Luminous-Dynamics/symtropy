//! Balanced positive-sequence radial AC power-flow feasibility screen.
//!
//! This dependency-free reference covers balanced, positive-sequence,
//! constant-PQ injections on a rooted radial network. It is not an unbalanced
//! feeder solver, AC-OPF, protection study, interconnection approval, or
//! live dispatch controller.

use std::collections::{HashMap, HashSet, VecDeque};

const NUMERIC_EPS: f64 = 1.0e-10;
const FEASIBILITY_EPS: f64 = 1.0e-9;
const MAX_CHARGING_CANDIDATES: usize = 100_001;

#[derive(Clone, Copy, Debug, Default)]
struct Complex {
    re: f64,
    im: f64,
}

impl Complex {
    const ZERO: Self = Self { re: 0.0, im: 0.0 };

    const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    fn conjugate(self) -> Self {
        Self::new(self.re, -self.im)
    }

    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    fn arg_degrees(self) -> f64 {
        self.im.atan2(self.re).to_degrees()
    }

    fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }

    fn div(self, rhs: Self) -> Self {
        let denominator = rhs.re.mul_add(rhs.re, rhs.im * rhs.im);
        Self::new(
            (self.re * rhs.re + self.im * rhs.im) / denominator,
            (self.im * rhs.re - self.re * rhs.im) / denominator,
        )
    }
}

impl std::ops::Add for Complex {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.re + rhs.re, self.im + rhs.im)
    }
}

impl std::ops::Sub for Complex {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.re - rhs.re, self.im - rhs.im)
    }
}

impl std::ops::Mul for Complex {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(
            self.re * rhs.re - self.im * rhs.im,
            self.re * rhs.im + self.im * rhs.re,
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bus {
    pub id: String,
    /// Positive is consumption; negative is generation/injection (MW).
    pub p_mw: f64,
    /// Positive is reactive consumption; negative is reactive injection (MVAr).
    pub q_mvar: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    pub from_bus: String,
    pub to_bus: String,
    /// Positive-sequence series resistance (ohm/phase).
    pub r_ohm: f64,
    /// Positive-sequence series reactance (ohm/phase).
    pub x_ohm: f64,
    /// Three-phase line-current magnitude limit (A).
    pub ampacity_a: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RadialNetwork {
    pub case_id: String,
    /// Three-phase power base (MVA).
    pub base_mva: f64,
    /// Line-to-line voltage base (kV).
    pub base_kv_ll: f64,
    pub slack_bus: String,
    pub slack_voltage_pu: f64,
    pub buses: Vec<Bus>,
    /// Branches are directed outward from the slack bus.
    pub branches: Vec<Branch>,
    pub transformer_rating_mva: f64,
    pub voltage_min_pu: f64,
    pub voltage_max_pu: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelError {
    EmptyCaseId,
    InvalidBaseMva,
    InvalidBaseVoltage,
    InvalidSlackVoltage,
    InvalidTransformerRating,
    InvalidVoltageBand,
    EmptyBusSet,
    EmptyBusId,
    DuplicateBusId(String),
    SlackBusInjectionNotZero,
    UnknownSlackBus(String),
    WrongBranchCount { expected: usize, actual: usize },
    UnknownBranchBus { from: String, to: String },
    SelfLoop(String),
    DuplicateBranch { from: String, to: String },
    MultipleParents(String),
    SlackHasParent,
    InvalidBranch(String),
    InvalidBusInjection(String),
    DisconnectedOrNonRadial,
    InvalidSolverControls,
    NumericalFailure,
    InvalidChargingRequest,
    UnknownChargingBus(String),
    InvalidPowerFactor,
    InvalidReservePolicy,
    ChargingCandidateGridTooLarge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    PassBalancedAcScreen,
    FailNetworkLimit,
    IndeterminateNonConvergence,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PowerFlowResult {
    pub case_id: String,
    pub converged: bool,
    pub iterations: usize,
    pub max_voltage_update_pu: f64,
    pub bus_voltage_pu: HashMap<String, f64>,
    pub bus_voltage_angle_degrees: HashMap<String, f64>,
    pub branch_current_a: HashMap<String, f64>,
    pub branch_loading_percent: HashMap<String, f64>,
    pub source_p_mw: f64,
    pub source_q_mvar: f64,
    pub source_s_mva: f64,
    pub transformer_loading_percent: f64,
    pub total_consumption_mw: f64,
    pub total_generation_mw: f64,
    pub network_losses_mw: f64,
    pub voltage_violations: Vec<String>,
    pub branch_thermal_violations: Vec<String>,
    pub transformer_violated: bool,
    pub feasible: bool,
}

impl PowerFlowResult {
    pub fn disposition(&self) -> Disposition {
        if !self.converged {
            Disposition::IndeterminateNonConvergence
        } else if self.feasible {
            Disposition::PassBalancedAcScreen
        } else {
            Disposition::FailNetworkLimit
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolverOptions {
    pub max_iterations: usize,
    pub tolerance_pu: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChargingRequest {
    pub bus_id: String,
    pub requested_p_mw: f64,
    pub step_mw: f64,
    pub power_factor: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReservePolicy {
    /// Maximum allowed branch loading as a percentage of nameplate ampacity.
    pub max_branch_loading_percent: f64,
    /// Maximum allowed transformer loading as a percentage of nameplate MVA.
    pub max_transformer_loading_percent: f64,
    /// Required distance from both declared voltage-band boundaries (p.u.).
    pub voltage_headroom_pu: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChargingScreenResult {
    pub requested_charge_mw: f64,
    pub selected_charge_mw: Option<f64>,
    pub curtailed_charge_mw: Option<f64>,
    pub candidate_count: usize,
    pub accepted_count: usize,
    pub disposition: &'static str,
    pub reserve_policy: ReservePolicy,
    pub selected_network_result: Option<PowerFlowResult>,
}

#[derive(Clone, Debug)]
struct Topology {
    parent: HashMap<String, String>,
    children: HashMap<String, Vec<String>>,
    order: Vec<String>,
}

fn finite(value: f64) -> bool {
    value.is_finite()
}

fn validate_network(network: &RadialNetwork) -> Result<Topology, ModelError> {
    if network.case_id.trim().is_empty() {
        return Err(ModelError::EmptyCaseId);
    }
    if !finite(network.base_mva) || network.base_mva <= 0.0 {
        return Err(ModelError::InvalidBaseMva);
    }
    if !finite(network.base_kv_ll) || network.base_kv_ll <= 0.0 {
        return Err(ModelError::InvalidBaseVoltage);
    }
    if !finite(network.slack_voltage_pu) || network.slack_voltage_pu <= 0.0 {
        return Err(ModelError::InvalidSlackVoltage);
    }
    if !finite(network.transformer_rating_mva) || network.transformer_rating_mva <= 0.0 {
        return Err(ModelError::InvalidTransformerRating);
    }
    if !finite(network.voltage_min_pu)
        || !finite(network.voltage_max_pu)
        || network.voltage_min_pu <= 0.0
        || network.voltage_min_pu >= network.voltage_max_pu
    {
        return Err(ModelError::InvalidVoltageBand);
    }
    if network.buses.is_empty() {
        return Err(ModelError::EmptyBusSet);
    }

    let mut bus_ids = HashSet::new();
    for bus in &network.buses {
        if bus.id.trim().is_empty() {
            return Err(ModelError::EmptyBusId);
        }
        if !bus_ids.insert(bus.id.clone()) {
            return Err(ModelError::DuplicateBusId(bus.id.clone()));
        }
        if !finite(bus.p_mw) || !finite(bus.q_mvar) {
            return Err(ModelError::InvalidBusInjection(bus.id.clone()));
        }
        if bus.id == network.slack_bus
            && (bus.p_mw.abs() > NUMERIC_EPS || bus.q_mvar.abs() > NUMERIC_EPS)
        {
            return Err(ModelError::SlackBusInjectionNotZero);
        }
    }
    if !bus_ids.contains(&network.slack_bus) {
        return Err(ModelError::UnknownSlackBus(network.slack_bus.clone()));
    }
    if network.branches.len() != network.buses.len() - 1 {
        return Err(ModelError::WrongBranchCount {
            expected: network.buses.len() - 1,
            actual: network.branches.len(),
        });
    }

    let mut parent = HashMap::new();
    let mut children: HashMap<String, Vec<String>> = HashMap::new();
    let mut directed_edges = HashSet::new();

    for branch in &network.branches {
        if !bus_ids.contains(&branch.from_bus) || !bus_ids.contains(&branch.to_bus) {
            return Err(ModelError::UnknownBranchBus {
                from: branch.from_bus.clone(),
                to: branch.to_bus.clone(),
            });
        }
        if branch.from_bus == branch.to_bus {
            return Err(ModelError::SelfLoop(branch.from_bus.clone()));
        }
        if !directed_edges.insert((branch.from_bus.clone(), branch.to_bus.clone())) {
            return Err(ModelError::DuplicateBranch {
                from: branch.from_bus.clone(),
                to: branch.to_bus.clone(),
            });
        }
        if !finite(branch.r_ohm)
            || !finite(branch.x_ohm)
            || !finite(branch.ampacity_a)
            || branch.r_ohm < 0.0
            || branch.x_ohm < 0.0
            || branch.r_ohm + branch.x_ohm <= 0.0
            || branch.ampacity_a <= 0.0
        {
            return Err(ModelError::InvalidBranch(branch.to_bus.clone()));
        }
        if parent
            .insert(branch.to_bus.clone(), branch.from_bus.clone())
            .is_some()
        {
            return Err(ModelError::MultipleParents(branch.to_bus.clone()));
        }
        children
            .entry(branch.from_bus.clone())
            .or_default()
            .push(branch.to_bus.clone());
    }
    if parent.contains_key(&network.slack_bus) {
        return Err(ModelError::SlackHasParent);
    }

    for child_list in children.values_mut() {
        child_list.sort();
    }
    let mut order = vec![network.slack_bus.clone()];
    let mut queue = VecDeque::from([network.slack_bus.clone()]);
    let mut reached = HashSet::from([network.slack_bus.clone()]);
    while let Some(bus_id) = queue.pop_front() {
        if let Some(child_list) = children.get(&bus_id) {
            for child in child_list {
                if !reached.insert(child.clone()) {
                    return Err(ModelError::DisconnectedOrNonRadial);
                }
                order.push(child.clone());
                queue.push_back(child.clone());
            }
        }
    }
    if reached != bus_ids {
        return Err(ModelError::DisconnectedOrNonRadial);
    }
    Ok(Topology {
        parent,
        children,
        order,
    })
}

/// Solve balanced positive-sequence radial constant-PQ power flow.
///
/// P and Q are positive for consumption and negative for injection. Branch
/// impedance is positive-sequence ohm/phase. The base voltage is line-to-line
/// kV and the power base is three-phase MVA.
pub fn solve(
    network: &RadialNetwork,
    options: SolverOptions,
) -> Result<PowerFlowResult, ModelError> {
    let topology = validate_network(network)?;
    if options.max_iterations == 0 || !finite(options.tolerance_pu) || options.tolerance_pu <= 0.0 {
        return Err(ModelError::InvalidSolverControls);
    }

    let buses: HashMap<&str, &Bus> = network
        .buses
        .iter()
        .map(|bus| (bus.id.as_str(), bus))
        .collect();
    let branches: HashMap<&str, &Branch> = network
        .branches
        .iter()
        .map(|branch| (branch.to_bus.as_str(), branch))
        .collect();

    let z_base_ohm = network.base_kv_ll * network.base_kv_ll / network.base_mva;
    let i_base_a = network.base_mva * 1_000.0 / (3.0_f64.sqrt() * network.base_kv_ll);
    let z_pu: HashMap<&str, Complex> = branches
        .iter()
        .map(|(bus_id, branch)| {
            (
                *bus_id,
                Complex::new(branch.r_ohm / z_base_ohm, branch.x_ohm / z_base_ohm),
            )
        })
        .collect();
    let s_pu: HashMap<&str, Complex> = buses
        .iter()
        .map(|(bus_id, bus)| {
            (
                *bus_id,
                Complex::new(bus.p_mw / network.base_mva, bus.q_mvar / network.base_mva),
            )
        })
        .collect();

    let mut voltage: HashMap<&str, Complex> = buses
        .keys()
        .map(|bus_id| (*bus_id, Complex::new(network.slack_voltage_pu, 0.0)))
        .collect();
    let mut branch_current: HashMap<&str, Complex> = branches
        .keys()
        .map(|bus_id| (*bus_id, Complex::ZERO))
        .collect();

    let mut converged = false;
    let mut iterations = 0;
    let mut max_update = f64::INFINITY;
    let reverse_order: Vec<&str> = topology
        .order
        .iter()
        .skip(1)
        .rev()
        .map(String::as_str)
        .collect();
    let forward_order: Vec<&str> = topology
        .order
        .iter()
        .skip(1)
        .map(String::as_str)
        .collect();
    let slack = network.slack_bus.as_str();

    for iteration in 1..=options.max_iterations {
        let mut bus_current = HashMap::new();
        for bus_id in &topology.order {
            if bus_id == &network.slack_bus {
                continue;
            }
            let v = voltage[bus_id.as_str()];
            if v.abs() < NUMERIC_EPS {
                return Err(ModelError::InvalidSolverControls);
            }
            let current = s_pu[bus_id.as_str()].div(v).conjugate();
            if !current.is_finite() {
                return Err(ModelError::NumericalFailure);
            }
            bus_current.insert(bus_id.as_str(), current);
        }
        for bus_id in &reverse_order {
            let mut current = bus_current[*bus_id];
            if let Some(child_list) = topology.children.get(*bus_id) {
                for child in child_list {
                    current = current + branch_current[child.as_str()];
                }
            }
            if !current.is_finite() {
                return Err(ModelError::NumericalFailure);
            }
            branch_current.insert(*bus_id, current);
        }

        let mut next_voltage = voltage.clone();
        next_voltage.insert(slack, Complex::new(network.slack_voltage_pu, 0.0));
        for bus_id in &forward_order {
            let Some(parent_id) = topology.parent.get(*bus_id) else {
                return Err(ModelError::DisconnectedOrNonRadial);
            };
            let parent_voltage = next_voltage[parent_id.as_str()];
            let branch_impedance = z_pu[*bus_id];
            let downstream_current = branch_current[*bus_id];
            let child_voltage = parent_voltage - branch_impedance * downstream_current;
            if !child_voltage.is_finite() {
                return Err(ModelError::NumericalFailure);
            }
            next_voltage.insert(*bus_id, child_voltage);
        }
        max_update = topology
            .order
            .iter()
            .map(|bus_id| (next_voltage[bus_id.as_str()] - voltage[bus_id.as_str()]).abs())
            .fold(0.0_f64, f64::max);
        if !finite(max_update) {
            return Err(ModelError::NumericalFailure);
        }
        voltage = next_voltage;
        iterations = iteration;
        if max_update <= options.tolerance_pu {
            converged = true;
            break;
        }
    }

    // Recompute branch currents from the final voltage vector.
    let mut bus_current: HashMap<&str, Complex> = HashMap::new();
    for bus_id in &topology.order {
        if bus_id == &network.slack_bus {
            continue;
        }
        let v = voltage[bus_id.as_str()];
        if v.abs() < NUMERIC_EPS {
            return Err(ModelError::InvalidSolverControls);
        }
        let current = s_pu[bus_id.as_str()].div(v).conjugate();
        if !current.is_finite() {
            return Err(ModelError::NumericalFailure);
        }
        bus_current.insert(bus_id.as_str(), current);
    }
    for bus_id in &reverse_order {
        let mut current = bus_current[*bus_id];
        if let Some(child_list) = topology.children.get(*bus_id) {
            for child in child_list {
                current = current + branch_current[child.as_str()];
            }
        }
        if !current.is_finite() {
            return Err(ModelError::NumericalFailure);
        }
        branch_current.insert(*bus_id, current);
    }

    let mut source_current = Complex::ZERO;
    if let Some(child_list) = topology.children.get(slack) {
        for child in child_list {
            source_current = source_current + branch_current[child.as_str()];
        }
    }
    let source_power_pu = Complex::new(network.slack_voltage_pu, 0.0) * source_current.conjugate();
    let source_p_mw = source_power_pu.re * network.base_mva;
    let source_q_mvar = source_power_pu.im * network.base_mva;
    let source_s_mva = source_power_pu.abs() * network.base_mva;
    if !source_power_pu.is_finite()
        || !finite(source_p_mw)
        || !finite(source_q_mvar)
        || !finite(source_s_mva)
    {
        return Err(ModelError::NumericalFailure);
    }

    let mut bus_voltage_pu = HashMap::new();
    let mut bus_voltage_angle_degrees = HashMap::new();
    for bus_id in &topology.order {
        let v = voltage[bus_id.as_str()];
        bus_voltage_pu.insert(bus_id.clone(), v.abs());
        bus_voltage_angle_degrees.insert(bus_id.clone(), v.arg_degrees());
    }

    let mut branch_current_a = HashMap::new();
    let mut branch_loading_percent = HashMap::new();
    let mut branch_thermal_violations = Vec::new();
    let mut network_losses_mw = 0.0;
    for branch in &network.branches {
        let current = branch_current[branch.to_bus.as_str()].abs();
        let current_a = current * i_base_a;
        let loading_percent = 100.0 * current_a / branch.ampacity_a;
        branch_current_a.insert(branch.to_bus.clone(), current_a);
        branch_loading_percent.insert(branch.to_bus.clone(), loading_percent);
        if current_a > branch.ampacity_a + FEASIBILITY_EPS {
            branch_thermal_violations.push(format!(
                "{}->{}:{:.6}A>{:.6}A",
                branch.from_bus, branch.to_bus, current_a, branch.ampacity_a
            ));
        }
        network_losses_mw += current * current * z_pu[branch.to_bus.as_str()].re * network.base_mva;
    }

    if !finite(network_losses_mw)
        || branch_current_a.values().any(|value| !finite(*value))
        || branch_loading_percent.values().any(|value| !finite(*value))
        || bus_voltage_pu.values().any(|value| !finite(*value))
    {
        return Err(ModelError::NumericalFailure);
    }

    let mut voltage_violations = Vec::new();
    for (bus_id, voltage_pu) in &bus_voltage_pu {
        if voltage_pu < &(network.voltage_min_pu - FEASIBILITY_EPS)
            || voltage_pu > &(network.voltage_max_pu + FEASIBILITY_EPS)
        {
            voltage_violations.push(format!("{bus_id}:{voltage_pu:.8}p.u."));
        }
    }
    voltage_violations.sort();
    branch_thermal_violations.sort();
    let transformer_loading_percent = 100.0 * source_s_mva / network.transformer_rating_mva;
    let transformer_violated = source_s_mva > network.transformer_rating_mva + FEASIBILITY_EPS;
    let feasible = converged
        && voltage_violations.is_empty()
        && branch_thermal_violations.is_empty()
        && !transformer_violated;

    let total_consumption_mw = network.buses.iter().map(|bus| bus.p_mw.max(0.0)).sum();
    let total_generation_mw = network.buses.iter().map(|bus| (-bus.p_mw).max(0.0)).sum();

    Ok(PowerFlowResult {
        case_id: network.case_id.clone(),
        converged,
        iterations,
        max_voltage_update_pu: max_update,
        bus_voltage_pu,
        bus_voltage_angle_degrees,
        branch_current_a,
        branch_loading_percent,
        source_p_mw,
        source_q_mvar,
        source_s_mva,
        transformer_loading_percent,
        total_consumption_mw,
        total_generation_mw,
        network_losses_mw,
        voltage_violations,
        branch_thermal_violations,
        transformer_violated,
        feasible,
    })
}

/// Add charging power as a constant-PQ load at a bus and solve.
pub fn solve_with_ev_charging(
    network: &RadialNetwork,
    bus_id: &str,
    charging_p_mw: f64,
    power_factor: f64,
    options: SolverOptions,
) -> Result<PowerFlowResult, ModelError> {
    if !network.buses.iter().any(|bus| bus.id == bus_id) {
        return Err(ModelError::UnknownChargingBus(bus_id.to_owned()));
    }
    if !finite(charging_p_mw) || charging_p_mw < 0.0 {
        return Err(ModelError::InvalidChargingRequest);
    }
    if !finite(power_factor) || !(0.0 < power_factor && power_factor <= 1.0) {
        return Err(ModelError::InvalidPowerFactor);
    }
    let reactive_ratio = (1.0 - power_factor * power_factor).sqrt() / power_factor;
    let mut changed = network.clone();
    let Some(bus) = changed.buses.iter_mut().find(|bus| bus.id == bus_id) else {
        return Err(ModelError::UnknownChargingBus(bus_id.to_owned()));
    };
    bus.p_mw += charging_p_mw;
    bus.q_mvar += charging_p_mw * reactive_ratio;
    solve(&changed, options)
}

/// Select the greatest finite-grid charging candidate that passes the AC
/// equipment screen and an explicit caller-supplied operational reserve policy.
pub fn select_max_feasible_charge(
    network: &RadialNetwork,
    request: &ChargingRequest,
    policy: &ReservePolicy,
    options: SolverOptions,
) -> Result<ChargingScreenResult, ModelError> {
    validate_network(network)?;
    if !finite(request.requested_p_mw)
        || request.requested_p_mw < 0.0
        || !finite(request.step_mw)
        || request.step_mw <= 0.0
    {
        return Err(ModelError::InvalidChargingRequest);
    }
    if !finite(policy.max_branch_loading_percent)
        || !(0.0 < policy.max_branch_loading_percent && policy.max_branch_loading_percent <= 100.0)
        || !finite(policy.max_transformer_loading_percent)
        || !(0.0 < policy.max_transformer_loading_percent
            && policy.max_transformer_loading_percent <= 100.0)
        || !finite(policy.voltage_headroom_pu)
        || policy.voltage_headroom_pu < 0.0
        || policy.voltage_headroom_pu * 2.0 >= network.voltage_max_pu - network.voltage_min_pu
    {
        return Err(ModelError::InvalidReservePolicy);
    }
    if !finite(request.power_factor)
        || !(0.0 < request.power_factor && request.power_factor <= 1.0)
    {
        return Err(ModelError::InvalidPowerFactor);
    }
    if !network.buses.iter().any(|bus| bus.id == request.bus_id) {
        return Err(ModelError::UnknownChargingBus(request.bus_id.clone()));
    }

    let step_ratio = request.requested_p_mw / request.step_mw;
    if !finite(step_ratio) || step_ratio.floor() > (MAX_CHARGING_CANDIDATES - 1) as f64 {
        return Err(ModelError::ChargingCandidateGridTooLarge);
    }
    let steps = step_ratio.floor() as usize;
    let last_step_mw = steps as f64 * request.step_mw;
    let needs_exact_endpoint = request.requested_p_mw - last_step_mw > NUMERIC_EPS;
    let estimated_count = if needs_exact_endpoint {
        steps + 2
    } else {
        steps + 1
    };
    if estimated_count > MAX_CHARGING_CANDIDATES {
        return Err(ModelError::ChargingCandidateGridTooLarge);
    }
    let mut candidates: Vec<f64> = (0..=steps)
        .map(|index| index as f64 * request.step_mw)
        .collect();
    if needs_exact_endpoint {
        candidates.push(request.requested_p_mw);
    }
    let candidate_count = candidates.len();
    let mut accepted_count = 0;
    let mut selected: Option<(f64, PowerFlowResult)> = None;

    for candidate_mw in candidates {
        let result = solve_with_ev_charging(
            network,
            &request.bus_id,
            candidate_mw,
            request.power_factor,
            options,
        )?;
        let min_voltage = result
            .bus_voltage_pu
            .values()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let max_voltage = result
            .bus_voltage_pu
            .values()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let max_branch_loading = result
            .branch_loading_percent
            .values()
            .copied()
            .fold(0.0_f64, f64::max);
        let reserve_ok = result.converged
            && result.feasible
            && max_branch_loading <= policy.max_branch_loading_percent + FEASIBILITY_EPS
            && result.transformer_loading_percent
                <= policy.max_transformer_loading_percent + FEASIBILITY_EPS
            && min_voltage >= network.voltage_min_pu + policy.voltage_headroom_pu - FEASIBILITY_EPS
            && max_voltage <= network.voltage_max_pu - policy.voltage_headroom_pu + FEASIBILITY_EPS;
        if reserve_ok {
            accepted_count += 1;
            selected = Some((candidate_mw, result));
        }
    }

    Ok(match selected {
        Some((selected_mw, result)) => ChargingScreenResult {
            requested_charge_mw: request.requested_p_mw,
            selected_charge_mw: Some(selected_mw),
            curtailed_charge_mw: Some(request.requested_p_mw - selected_mw),
            candidate_count,
            accepted_count,
            disposition: "OPERATIONAL_CANDIDATE_SELECTED",
            reserve_policy: policy.clone(),
            selected_network_result: Some(result),
        },
        None => ChargingScreenResult {
            requested_charge_mw: request.requested_p_mw,
            selected_charge_mw: None,
            curtailed_charge_mw: None,
            candidate_count,
            accepted_count,
            disposition: "NO_OPERATIONAL_CHARGE_CANDIDATE",
            reserve_policy: policy.clone(),
            selected_network_result: None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> RadialNetwork {
        RadialNetwork {
            case_id: "synthetic-11kv-three-bus".to_owned(),
            base_mva: 1.0,
            base_kv_ll: 11.0,
            slack_bus: "source".to_owned(),
            slack_voltage_pu: 1.0,
            buses: vec![
                Bus {
                    id: "source".to_owned(),
                    p_mw: 0.0,
                    q_mvar: 0.0,
                },
                Bus {
                    id: "depot".to_owned(),
                    p_mw: 0.2,
                    q_mvar: 0.1,
                },
                Bus {
                    id: "remote".to_owned(),
                    p_mw: 0.2,
                    q_mvar: 0.1,
                },
            ],
            branches: vec![
                Branch {
                    from_bus: "source".to_owned(),
                    to_bus: "depot".to_owned(),
                    r_ohm: 0.2,
                    x_ohm: 0.1,
                    ampacity_a: 80.0,
                },
                Branch {
                    from_bus: "depot".to_owned(),
                    to_bus: "remote".to_owned(),
                    r_ohm: 0.2,
                    x_ohm: 0.1,
                    ampacity_a: 60.0,
                },
            ],
            transformer_rating_mva: 0.75,
            voltage_min_pu: 0.95,
            voltage_max_pu: 1.05,
        }
    }

    fn solver_options() -> SolverOptions {
        SolverOptions {
            max_iterations: 500,
            tolerance_pu: 1.0e-10,
        }
    }

    fn charging_request(
        bus_id: &str,
        requested_p_mw: f64,
        step_mw: f64,
    ) -> ChargingRequest {
        ChargingRequest {
            bus_id: bus_id.to_owned(),
            requested_p_mw,
            step_mw,
            power_factor: 0.98,
        }
    }

    fn policy(branch: f64, transformer: f64) -> ReservePolicy {
        ReservePolicy {
            max_branch_loading_percent: branch,
            max_transformer_loading_percent: transformer,
            voltage_headroom_pu: 0.005,
        }
    }

    #[test]
    fn base_case_converges_and_passes() {
        let result = solve(&fixture(), solver_options()).unwrap();
        assert!(result.converged);
        assert!(result.feasible);
        assert_eq!(result.disposition(), Disposition::PassBalancedAcScreen);
        assert!(result.network_losses_mw > 0.0);
        assert!((result.source_p_mw - 0.4004141135).abs() < 1.0e-8);
        assert!((result.network_losses_mw - 0.0004141135).abs() < 1.0e-8);
        let accounted_source_mw = result.total_consumption_mw
            - result.total_generation_mw
            + result.network_losses_mw;
        assert!((result.source_p_mw - accounted_source_mw).abs() < 1.0e-8);
        assert!(result.bus_voltage_pu["remote"] < result.bus_voltage_pu["depot"]);
    }

    #[test]
    fn higher_load_increases_source_power_and_losses() {
        let base = solve(&fixture(), solver_options()).unwrap();
        let loaded = solve_with_ev_charging(
            &fixture(),
            "remote",
            0.2,
            0.98,
            solver_options(),
        )
        .unwrap();
        assert!(loaded.source_p_mw > base.source_p_mw);
        assert!(loaded.network_losses_mw > base.network_losses_mw);
        assert!(loaded.bus_voltage_pu["remote"] < base.bus_voltage_pu["remote"]);
    }

    #[test]
    fn thermal_and_transformer_limits_are_hard_gates() {
        let mut network = fixture();
        network.transformer_rating_mva = 0.45;
        network.branches[1].ampacity_a = 25.0;
        let result = solve_with_ev_charging(
            &network,
            "remote",
            0.4,
            0.98,
            solver_options(),
        )
        .unwrap();
        assert!(!result.feasible);
        assert!(!result.branch_thermal_violations.is_empty());
        assert!(result.transformer_violated);
        assert_eq!(result.disposition(), Disposition::FailNetworkLimit);
    }

    #[test]
    fn reverse_power_flow_uses_current_magnitude_for_thermal_gate() {
        let mut network = fixture();
        network.buses[2].p_mw = -1.5;
        network.buses[2].q_mvar = -0.2;
        network.branches[1].ampacity_a = 25.0;
        let result = solve(&network, solver_options()).unwrap();
        assert!(result.source_p_mw < 0.0);
        assert!(!result.branch_thermal_violations.is_empty());
        assert!(!result.feasible);
    }

    #[test]
    fn multiple_parent_is_rejected() {
        let mut network = fixture();
        network.buses.push(Bus {
            id: "spare".to_owned(),
            p_mw: 0.0,
            q_mvar: 0.0,
        });
        network.branches = vec![
            Branch {
                from_bus: "source".to_owned(),
                to_bus: "depot".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 80.0,
            },
            Branch {
                from_bus: "depot".to_owned(),
                to_bus: "remote".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 60.0,
            },
            Branch {
                from_bus: "remote".to_owned(),
                to_bus: "spare".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 60.0,
            },
        ];
        assert!(solve(&network, solver_options()).unwrap().converged);

        network.branches[2].from_bus = "spare".to_owned();
        network.branches[2].to_bus = "remote".to_owned();
        assert_eq!(
            solve(&network, solver_options()).unwrap_err(),
            ModelError::MultipleParents("remote".to_owned())
        );
    }

    #[test]
    fn disconnected_component_without_parent_is_rejected() {
        let mut network = fixture();
        network.buses.push(Bus {
            id: "spare".to_owned(),
            p_mw: 0.0,
            q_mvar: 0.0,
        });
        network.branches = vec![
            Branch {
                from_bus: "source".to_owned(),
                to_bus: "depot".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 80.0,
            },
            Branch {
                from_bus: "spare".to_owned(),
                to_bus: "remote".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 60.0,
            },
            Branch {
                from_bus: "remote".to_owned(),
                to_bus: "spare".to_owned(),
                r_ohm: 0.2,
                x_ohm: 0.1,
                ampacity_a: 60.0,
            },
        ];
        assert_eq!(
            solve(&network, solver_options()).unwrap_err(),
            ModelError::DisconnectedOrNonRadial
        );
    }

    #[test]
    fn candidate_grid_has_a_bounded_resource_limit() {
        let result = select_max_feasible_charge(
            &fixture(),
            &charging_request("remote", 10.0, 1.0e-8),
            &policy(90.0, 90.0),
            solver_options(),
        );
        assert_eq!(result.unwrap_err(), ModelError::ChargingCandidateGridTooLarge);
    }

    #[test]
    fn nonconvergence_is_indeterminate_not_pass() {
        let result = solve(
            &fixture(),
            SolverOptions {
                max_iterations: 1,
                tolerance_pu: 1.0e-16,
            },
        )
        .unwrap();
        assert!(!result.converged);
        assert!(!result.feasible);
        assert_eq!(result.disposition(), Disposition::IndeterminateNonConvergence);
    }

    #[test]
    fn charger_selection_requires_explicit_reserve_policy() {
        let result = select_max_feasible_charge(
            &fixture(),
            &charging_request("remote", 0.3, 0.01),
            &policy(90.0, 90.0),
            solver_options(),
        )
        .unwrap();
        assert_eq!(result.disposition, "OPERATIONAL_CANDIDATE_SELECTED");
        let selected = result.selected_charge_mw.unwrap();
        let next = solve_with_ev_charging(
            &fixture(),
            "remote",
            selected + 0.01,
            0.98,
            solver_options(),
        )
        .unwrap();
        let max_branch = next
            .branch_loading_percent
            .values()
            .copied()
            .fold(0.0_f64, f64::max);
        assert!(
            max_branch > 90.0
                || next.transformer_loading_percent > 90.0
                || next
                    .bus_voltage_pu
                    .values()
                    .any(|v| *v < 0.955 || *v > 1.045)
        );
    }

    #[test]
    fn reserve_policy_must_be_valid_and_explicit() {
        let result = select_max_feasible_charge(
            &fixture(),
            &charging_request("remote", 0.3, 0.01),
            &policy(0.0, 90.0),
            solver_options(),
        );
        assert_eq!(result.unwrap_err(), ModelError::InvalidReservePolicy);
    }

    #[test]
    fn voltage_limit_is_a_hard_gate() {
        let mut network = fixture();
        network.voltage_min_pu = 0.9990;
        let result = solve(&network, solver_options()).unwrap();
        assert!(!result.feasible);
        assert!(!result.voltage_violations.is_empty());
        assert_eq!(result.disposition(), Disposition::FailNetworkLimit);
    }

    #[test]
    fn stricter_headroom_never_selects_more_charging_power() {
        let loose = select_max_feasible_charge(
            &fixture(),
            &charging_request("remote", 0.3, 0.01),
            &policy(95.0, 95.0),
            solver_options(),
        )
        .unwrap();
        let strict = select_max_feasible_charge(
            &fixture(),
            &charging_request("remote", 0.3, 0.01),
            &policy(85.0, 85.0),
            solver_options(),
        )
        .unwrap();
        assert!(strict.selected_charge_mw.unwrap() <= loose.selected_charge_mw.unwrap());
    }

    #[test]
    fn reserve_that_is_already_violated_returns_no_candidate() {
        let result = select_max_feasible_charge(
            &fixture(),
            &charging_request("remote", 0.1, 0.01),
            &policy(20.0, 50.0),
            solver_options(),
        )
        .unwrap();
        assert_eq!(result.disposition, "NO_OPERATIONAL_CHARGE_CANDIDATE");
        assert_eq!(result.selected_charge_mw, None);
    }

    #[test]
    fn empty_and_duplicate_bus_ids_are_rejected() {
        let mut network = fixture();
        network.buses[1].id.clear();
        assert_eq!(
            solve(&network, solver_options()).unwrap_err(),
            ModelError::EmptyBusId
        );

        let mut network = fixture();
        network.buses[2].id = "depot".to_owned();
        assert_eq!(
            solve(&network, solver_options()).unwrap_err(),
            ModelError::DuplicateBusId("depot".to_owned())
        );
    }

    #[test]
    fn slack_bus_injection_is_rejected_not_silently_ignored() {
        let mut network = fixture();
        network.buses[0].p_mw = 0.01;
        assert_eq!(
            solve(&network, solver_options()).unwrap_err(),
            ModelError::SlackBusInjectionNotZero
        );
    }

    #[test]
    fn numerical_overflow_never_returns_a_feasible_result() {
        let mut network = fixture();
        network.buses[1].p_mw = f64::MAX;
        assert_eq!(
            solve(&network, solver_options()).unwrap_err(),
            ModelError::NumericalFailure
        );
    }

    #[test]
    fn invalid_power_factor_is_rejected() {
        let result = solve_with_ev_charging(&fixture(), "remote", 0.1, 0.0, solver_options());
        assert_eq!(result.unwrap_err(), ModelError::InvalidPowerFactor);
    }

    #[test]
    fn candidate_endpoint_is_included_when_not_a_step_multiple() {
        let result = select_max_feasible_charge(
            &fixture(),
            &charging_request("remote", 0.025, 0.01),
            &policy(100.0, 100.0),
            solver_options(),
        )
        .unwrap();
        assert_eq!(result.candidate_count, 4);
    }

    #[test]
    fn unknown_charger_bus_is_rejected() {
        let result = solve_with_ev_charging(
            &fixture(),
            "missing",
            0.1,
            0.98,
            solver_options(),
        );
        assert_eq!(
            result.unwrap_err(),
            ModelError::UnknownChargingBus("missing".to_owned())
        );
    }
}
