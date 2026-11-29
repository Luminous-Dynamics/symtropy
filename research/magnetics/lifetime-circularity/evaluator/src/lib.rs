//! Service-normalized lifecycle and circularity evidence evaluator.
//!
//! This crate evaluates submitted lifecycle records. It does not solve motor
//! physics, perform an LCA, authenticate issuers, or qualify a physical motor.
//! Its v0.1 claim ceiling is an auditable comparison of scoped input records.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval { pub lower: f64, pub upper: f64 }

impl Interval {
    pub const fn new(lower: f64, upper: f64) -> Self { Self { lower, upper } }
    pub fn is_valid(self) -> bool { self.lower.is_finite() && self.upper.is_finite() && self.lower <= self.upper }
    pub fn is_nonnegative(self) -> bool { self.is_valid() && self.lower >= 0.0 }
    pub fn add(self, rhs: Self) -> Self { Self::new(self.lower + rhs.lower, self.upper + rhs.upper) }
    pub fn divide_by_positive(self, denominator: Self) -> Option<Self> {
        if !self.is_nonnegative() || !denominator.is_valid() || denominator.lower <= 0.0 { return None; }
        let result = Self::new(self.lower / denominator.upper, self.upper / denominator.lower);
        result.is_valid().then_some(result)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MaterialElement { Nd, Pr, Dy, Tb }
impl MaterialElement { pub const ALL: [Self; 4] = [Self::Nd, Self::Pr, Self::Dy, Self::Tb]; }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SourceClass {
    Virgin, ExternalSecondaryPostIndustrial, ExternalSecondaryPostConsumer, InternalRecycled, DirectReuse,
}
impl SourceClass {
    pub const ALL: [Self; 5] = [
        Self::Virgin, Self::ExternalSecondaryPostIndustrial, Self::ExternalSecondaryPostConsumer,
        Self::InternalRecycled, Self::DirectReuse,
    ];
    fn requires_provenance(self) -> bool {
        matches!(self, Self::ExternalSecondaryPostIndustrial | Self::ExternalSecondaryPostConsumer | Self::InternalRecycled | Self::DirectReuse)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImpactStage { Materials, Manufacturing, Transport, Use, Repair, EndOfLife }
impl ImpactStage {
    pub const ALL: [Self; 6] = [Self::Materials, Self::Manufacturing, Self::Transport, Self::Use, Self::Repair, Self::EndOfLife];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceClass {
    PhysicalMeasurement, ProductionRecord, PublishedDataset, ModelledImpact,
    SupplierDeclaration, Simulation, SyntheticControl,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition { Qualified, Fail, Indeterminate, NotComparable }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryPassportDisposition {
    Qualified,
    Fail,
    Indeterminate,
    NotEvaluable,
    NotComparable,
    SyntheticControl,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonDecision { CandidateDominates, BaselineDominates, Tradeoff, Indeterminate, NotComparable }

#[derive(Clone, Debug, PartialEq)]
pub struct LifecycleSpec {
    pub benchmark_id: String,
    pub scope_digest: String,
    pub application_contract_digest: String,
    pub system_boundary_digest: String,
    pub allocation_method_id: String,
    pub geography_id: String,
    pub electricity_scenario_id: String,
    pub optimization_budget_digest: String,
    pub minimum_accepted_shaft_service_mwh: f64,
    pub required_elements: Vec<MaterialElement>,
    pub required_impact_stages: Vec<ImpactStage>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialFlow {
    pub flow_id: String,
    pub element: MaterialElement,
    pub source_class: SourceClass,
    pub mass_g: Interval,
    pub lot_id: String,
    pub provenance_record_id: Option<String>,
    pub receipt_digest: String,
    pub evidence_class: EvidenceClass,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ImpactRecord {
    pub record_id: String,
    pub stage: ImpactStage,
    pub greenhouse_gas_kg_co2e: Interval,
    pub primary_energy_mj: Interval,
    pub method_id: String,
    pub dataset_or_measurement_digest: String,
    pub evidence_class: EvidenceClass,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RecoveryEvent {
    pub event_id: String,
    pub recovery_passport_id: String,
    pub recovery_passport_digest: String,
    pub recovery_passport_disposition: RecoveryPassportDisposition,
    pub elemental_composition_digest: String,
    pub element: MaterialElement,
    pub route_id: String,
    pub input_mass_g: Interval,
    pub recovered_mass_g: Interval,
    pub evidence_receipt_id: String,
    pub evidence_digest: String,
    pub evidence_class: EvidenceClass,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateRecord {
    pub candidate_id: String,
    pub scope_digest: String,
    pub application_contract_digest: String,
    pub system_boundary_digest: String,
    pub allocation_method_id: String,
    pub geography_id: String,
    pub electricity_scenario_id: String,
    pub optimization_budget_digest: String,
    pub service_delivered_mwh: Interval,
    pub service_evidence_id: String,
    pub service_evidence_digest: String,
    pub service_evidence_class: EvidenceClass,
    pub material_flows: Vec<MaterialFlow>,
    pub impact_records: Vec<ImpactRecord>,
    pub recovery_events: Vec<RecoveryEvent>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ElementIntensity { pub element: MaterialElement, pub virgin_g_per_mwh: Option<Interval> }
#[derive(Clone, Debug, PartialEq)]
pub struct ElementRecoveryYield {
    pub element: MaterialElement,
    pub applicable: bool,
    pub recovery_yield: Option<Interval>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateSummary {
    pub candidate_id: String,
    pub service_delivered_mwh: Option<Interval>,
    pub greenhouse_gas_kg_co2e_per_mwh: Option<Interval>,
    pub primary_energy_mj_per_mwh: Option<Interval>,
    pub virgin_element_intensities: Vec<ElementIntensity>,
    pub total_virgin_critical_material_g_per_mwh: Option<Interval>,
    pub end_of_life_recovery_applicable: bool,
    pub end_of_life_recovery_yield: Option<Interval>,
    pub element_recovery_yields: Vec<ElementRecoveryYield>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocker {
    InvalidSpec, MissingIdentity, InvalidDigest, ScopeMismatch, OptimizationBudgetMismatch,
    InvalidServiceInterval, ServiceBelowMinimum, ServiceThresholdUnresolved, NonPhysicalServiceEvidence,
    MissingMaterialFlow, DuplicateMaterialFlow, MissingMaterialLot, InvalidMaterialMass,
    NonProductionMaterialEvidence, MissingSourceProvenance, DuplicateProvenanceCredit,
    MissingImpactStage, DuplicateImpactStage, InvalidImpactInterval, MissingImpactMethod,
    NonAdmissibleImpactEvidence, MissingRecoveryEvent, DuplicateRecoveryEvent, InvalidRecoveryMass,
    RecoveredMassExceedsInput, NonPhysicalRecoveryEvidence, ZeroRecoveryInput,
    RecoveryPassportNotQualified, RecoveryPassportNotComparable, MissingEndOfLifeImpact,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation {
    pub disposition: Disposition,
    pub summary: CandidateSummary,
    pub blockers: Vec<Blocker>,
    pub claim_ceiling: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    pub decision: ComparisonDecision,
    pub candidate: Evaluation,
    pub baseline: Evaluation,
    pub compared_dimensions: usize,
    pub candidate_better_dimensions: Vec<String>,
    pub candidate_worse_dimensions: Vec<String>,
    pub unresolved_dimensions: Vec<String>,
    pub claim_ceiling: String,
}

fn valid_digest(value: &str) -> bool {
    let Some(hex) = value.strip_prefix("sha256:") else { return false; };
    hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}
fn nonblank(value: &str) -> bool { !value.trim().is_empty() }
fn admissible_material_evidence(class: EvidenceClass) -> bool {
    matches!(class, EvidenceClass::PhysicalMeasurement | EvidenceClass::ProductionRecord)
}
fn admissible_impact_evidence(class: EvidenceClass) -> bool {
    matches!(class, EvidenceClass::PhysicalMeasurement | EvidenceClass::ProductionRecord
        | EvidenceClass::PublishedDataset | EvidenceClass::ModelledImpact)
}
fn sum_intervals(values: impl Iterator<Item = Interval>) -> Interval {
    values.fold(Interval::new(0.0, 0.0), Interval::add)
}

fn validate_spec(spec: &LifecycleSpec) -> Vec<Blocker> {
    let mut blockers = Vec::new();
    if !nonblank(&spec.benchmark_id) || !valid_digest(&spec.scope_digest)
        || !valid_digest(&spec.application_contract_digest) || !valid_digest(&spec.system_boundary_digest)
        || !nonblank(&spec.allocation_method_id) || !nonblank(&spec.geography_id)
        || !nonblank(&spec.electricity_scenario_id) || !valid_digest(&spec.optimization_budget_digest)
        || !spec.minimum_accepted_shaft_service_mwh.is_finite()
        || spec.minimum_accepted_shaft_service_mwh <= 0.0
        || spec.required_elements.is_empty() || spec.required_impact_stages.is_empty()
    { blockers.push(Blocker::InvalidSpec); }
    let unique_elements: BTreeSet<_> = spec.required_elements.iter().copied().collect();
    let unique_stages: BTreeSet<_> = spec.required_impact_stages.iter().copied().collect();
    let expected_elements: BTreeSet<_> = MaterialElement::ALL.into_iter().collect();
    let expected_stages: BTreeSet<_> = ImpactStage::ALL.into_iter().collect();
    if unique_elements != expected_elements
        || unique_stages != expected_stages
        || unique_elements.len() != spec.required_elements.len()
        || unique_stages.len() != spec.required_impact_stages.len()
    {
        blockers.push(Blocker::InvalidSpec);
    }
    blockers
}

/// Evaluate one candidate against a frozen application and lifecycle scope.
/// Synthetic records can exercise arithmetic but can never qualify.
pub fn evaluate_candidate(spec: &LifecycleSpec, candidate: &CandidateRecord) -> Evaluation {
    let mut blockers = validate_spec(spec);
    let mut not_comparable = blockers.contains(&Blocker::InvalidSpec);
    let mut hard_failure = false;
    let mut unresolved = false;

    if !nonblank(&candidate.candidate_id) || !nonblank(&candidate.service_evidence_id)
        || !valid_digest(&candidate.service_evidence_digest)
    { blockers.push(Blocker::MissingIdentity); unresolved = true; }
    if candidate.scope_digest != spec.scope_digest
        || candidate.application_contract_digest != spec.application_contract_digest
        || candidate.system_boundary_digest != spec.system_boundary_digest
        || candidate.allocation_method_id != spec.allocation_method_id
        || candidate.geography_id != spec.geography_id
        || candidate.electricity_scenario_id != spec.electricity_scenario_id
    { blockers.push(Blocker::ScopeMismatch); not_comparable = true; }
    if candidate.optimization_budget_digest != spec.optimization_budget_digest {
        blockers.push(Blocker::OptimizationBudgetMismatch); not_comparable = true;
    }

    if !candidate.service_delivered_mwh.is_nonnegative() {
        blockers.push(Blocker::InvalidServiceInterval); unresolved = true;
    } else if candidate.service_delivered_mwh.upper < spec.minimum_accepted_shaft_service_mwh {
        blockers.push(Blocker::ServiceBelowMinimum); hard_failure = true;
    } else if candidate.service_delivered_mwh.lower < spec.minimum_accepted_shaft_service_mwh {
        blockers.push(Blocker::ServiceThresholdUnresolved); unresolved = true;
    }
    if candidate.service_evidence_class != EvidenceClass::PhysicalMeasurement {
        blockers.push(Blocker::NonPhysicalServiceEvidence); unresolved = true;
    }

    let mut material_rows = BTreeMap::new();
    let mut flow_ids = BTreeSet::new();
    let mut provenance_credits = BTreeSet::new();
    for flow in &candidate.material_flows {
        if !flow_ids.insert(flow.flow_id.as_str()) {
            blockers.push(Blocker::DuplicateMaterialFlow); unresolved = true;
        }
        if !nonblank(&flow.flow_id) || !nonblank(&flow.lot_id) {
            blockers.push(Blocker::MissingMaterialLot); unresolved = true;
        }
        if !valid_digest(&flow.receipt_digest) { blockers.push(Blocker::InvalidDigest); unresolved = true; }
        if !flow.mass_g.is_nonnegative() { blockers.push(Blocker::InvalidMaterialMass); unresolved = true; }
        if !admissible_material_evidence(flow.evidence_class) {
            blockers.push(Blocker::NonProductionMaterialEvidence); unresolved = true;
        }
        if flow.source_class.requires_provenance() && flow.mass_g.upper > 0.0 {
            match &flow.provenance_record_id {
                Some(id) if nonblank(id) => {
                    let key = format!("{:?}:{}", flow.element, id);
                    if !provenance_credits.insert(key) {
                        blockers.push(Blocker::DuplicateProvenanceCredit); unresolved = true;
                    }
                }
                _ => { blockers.push(Blocker::MissingSourceProvenance); unresolved = true; }
            }
        }
        if material_rows.insert((flow.element, flow.source_class), flow.mass_g).is_some() {
            blockers.push(Blocker::DuplicateMaterialFlow); unresolved = true;
        }
    }

    let mut virgin_mass_by_element = BTreeMap::new();
    for element in &spec.required_elements {
        let mut virgin_mass = None;
        for source_class in SourceClass::ALL {
            match material_rows.get(&(*element, source_class)) {
                Some(mass) => { if source_class == SourceClass::Virgin { virgin_mass = Some(*mass); } }
                None => { blockers.push(Blocker::MissingMaterialFlow); unresolved = true; }
            }
        }
        virgin_mass_by_element.insert(*element, virgin_mass);
    }

    let mut impact_rows = BTreeMap::new();
    let mut impact_ids = BTreeSet::new();
    for impact in &candidate.impact_records {
        if !impact_ids.insert(impact.record_id.as_str()) {
            blockers.push(Blocker::DuplicateImpactStage); unresolved = true;
        }
        if !nonblank(&impact.record_id) || !nonblank(&impact.method_id) {
            blockers.push(Blocker::MissingImpactMethod); unresolved = true;
        }
        if !valid_digest(&impact.dataset_or_measurement_digest) {
            blockers.push(Blocker::InvalidDigest); unresolved = true;
        }
        if !impact.greenhouse_gas_kg_co2e.is_nonnegative() || !impact.primary_energy_mj.is_nonnegative() {
            blockers.push(Blocker::InvalidImpactInterval); unresolved = true;
        }
        if !admissible_impact_evidence(impact.evidence_class) {
            blockers.push(Blocker::NonAdmissibleImpactEvidence); unresolved = true;
        }
        if impact_rows.insert(impact.stage, impact).is_some() {
            blockers.push(Blocker::DuplicateImpactStage); unresolved = true;
        }
    }
    for stage in &spec.required_impact_stages {
        if !impact_rows.contains_key(stage) { blockers.push(Blocker::MissingImpactStage); unresolved = true; }
    }

    let mut recovery_rows = BTreeMap::new();
    let mut recovery_ids = BTreeSet::new();
    for event in &candidate.recovery_events {
        if !nonblank(&event.recovery_passport_id) {
            blockers.push(Blocker::MissingIdentity);
            unresolved = true;
        }
        if !valid_digest(&event.recovery_passport_digest)
            || !valid_digest(&event.elemental_composition_digest)
        {
            blockers.push(Blocker::InvalidDigest);
            unresolved = true;
        }
        match event.recovery_passport_disposition {
            RecoveryPassportDisposition::Qualified => {}
            RecoveryPassportDisposition::Fail => {
                blockers.push(Blocker::RecoveryPassportNotQualified);
                hard_failure = true;
            }
            RecoveryPassportDisposition::NotComparable
            | RecoveryPassportDisposition::NotEvaluable => {
                blockers.push(Blocker::RecoveryPassportNotComparable);
                not_comparable = true;
            }
            RecoveryPassportDisposition::Indeterminate
            | RecoveryPassportDisposition::SyntheticControl => {
                blockers.push(Blocker::RecoveryPassportNotQualified);
                unresolved = true;
            }
        }
        if !recovery_ids.insert(event.event_id.as_str()) {
            blockers.push(Blocker::DuplicateRecoveryEvent); unresolved = true;
        }
        if !nonblank(&event.event_id) || !nonblank(&event.route_id)
            || !nonblank(&event.evidence_receipt_id) || !valid_digest(&event.evidence_digest)
        { blockers.push(Blocker::MissingIdentity); unresolved = true; }
        if !event.input_mass_g.is_nonnegative() || !event.recovered_mass_g.is_nonnegative() {
            blockers.push(Blocker::InvalidRecoveryMass); unresolved = true;
        } else if event.recovered_mass_g.lower > event.input_mass_g.upper {
            blockers.push(Blocker::RecoveredMassExceedsInput); hard_failure = true;
        } else if event.recovered_mass_g.upper > event.input_mass_g.lower {
            blockers.push(Blocker::InvalidRecoveryMass); unresolved = true;
        }
        let zero_input_and_output = event.input_mass_g == Interval::new(0.0, 0.0)
            && event.recovered_mass_g == Interval::new(0.0, 0.0);
        if event.input_mass_g.lower <= 0.0 && !zero_input_and_output {
            blockers.push(Blocker::ZeroRecoveryInput);
            unresolved = true;
        }
        if !matches!(event.evidence_class, EvidenceClass::PhysicalMeasurement | EvidenceClass::ProductionRecord) {
            blockers.push(Blocker::NonPhysicalRecoveryEvidence); unresolved = true;
        }
        if recovery_rows.insert(event.element, event).is_some() {
            blockers.push(Blocker::DuplicateRecoveryEvent); unresolved = true;
        }
    }
    for element in &spec.required_elements {
        if !recovery_rows.contains_key(element) { blockers.push(Blocker::MissingRecoveryEvent); unresolved = true; }
    }

    let service = candidate.service_delivered_mwh;
    let total_ghg = sum_intervals(impact_rows.values().map(|record| record.greenhouse_gas_kg_co2e));
    let total_energy = sum_intervals(impact_rows.values().map(|record| record.primary_energy_mj));
    let greenhouse_gas_kg_co2e_per_mwh = total_ghg.divide_by_positive(service);
    let primary_energy_mj_per_mwh = total_energy.divide_by_positive(service);

    let mut virgin_element_intensities = Vec::new();
    let mut virgin_masses = Vec::new();
    for element in &spec.required_elements {
        let mass = virgin_mass_by_element.get(element).copied().flatten();
        if let Some(mass) = mass {
            virgin_masses.push(mass);
            virgin_element_intensities.push(ElementIntensity { element: *element, virgin_g_per_mwh: mass.divide_by_positive(service) });
        } else {
            virgin_element_intensities.push(ElementIntensity { element: *element, virgin_g_per_mwh: None });
        }
    }
    let total_virgin_critical_material_g_per_mwh =
        sum_intervals(virgin_masses.into_iter()).divide_by_positive(service);
    let recovery_inputs = sum_intervals(recovery_rows.values().map(|event| event.input_mass_g));
    let recovery_outputs = sum_intervals(recovery_rows.values().map(|event| event.recovered_mass_g));
    let end_of_life_recovery_applicable = recovery_inputs.upper > 0.0;
    let end_of_life_recovery_yield = recovery_outputs.divide_by_positive(recovery_inputs);
    let element_recovery_yields = spec.required_elements.iter().map(|element| {
        let recovery_yield = recovery_rows.get(element).and_then(|event| {
            event.recovered_mass_g.divide_by_positive(event.input_mass_g)
        });
        ElementRecoveryYield {
            element: *element,
            applicable: recovery_rows.get(element).is_some_and(|event| event.input_mass_g.upper > 0.0),
            recovery_yield,
        }
    }).collect::<Vec<_>>();

    let summary = CandidateSummary {
        candidate_id: candidate.candidate_id.clone(),
        service_delivered_mwh: service.is_valid().then_some(service),
        greenhouse_gas_kg_co2e_per_mwh,
        primary_energy_mj_per_mwh,
        virgin_element_intensities,
        total_virgin_critical_material_g_per_mwh,
        end_of_life_recovery_applicable,
        end_of_life_recovery_yield,
        element_recovery_yields,
    };
    let disposition = if not_comparable {
        Disposition::NotComparable
    } else if hard_failure {
        Disposition::Fail
    } else if unresolved || greenhouse_gas_kg_co2e_per_mwh.is_none()
        || primary_energy_mj_per_mwh.is_none()
        || total_virgin_critical_material_g_per_mwh.is_none()
        || (end_of_life_recovery_applicable && end_of_life_recovery_yield.is_none())
        || virgin_element_intensities.iter().any(|item| item.virgin_g_per_mwh.is_none())
        || element_recovery_yields.iter().any(|item| item.applicable && item.recovery_yield.is_none())
    { Disposition::Indeterminate } else { Disposition::Qualified };

    Evaluation {
        disposition, summary, blockers,
        claim_ceiling: "Service-normalized record comparison only; no independent LCA, motor physics, issuer authentication, certification, or physical superiority claim.".to_string(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MetricRelation { CandidateBetter, CandidateWorse, CandidateNoWorse, BaselineNoWorse, Overlap }
fn lower_is_better(candidate: Interval, baseline: Interval) -> MetricRelation {
    if candidate.upper < baseline.lower { MetricRelation::CandidateBetter }
    else if candidate.lower > baseline.upper { MetricRelation::CandidateWorse }
    else if candidate.upper <= baseline.lower { MetricRelation::CandidateNoWorse }
    else if baseline.upper <= candidate.lower { MetricRelation::BaselineNoWorse }
    else { MetricRelation::Overlap }
}
fn higher_is_better(candidate: Interval, baseline: Interval) -> MetricRelation {
    if candidate.lower > baseline.upper { MetricRelation::CandidateBetter }
    else if candidate.upper < baseline.lower { MetricRelation::CandidateWorse }
    else if candidate.lower >= baseline.upper { MetricRelation::CandidateNoWorse }
    else if baseline.lower >= candidate.upper { MetricRelation::BaselineNoWorse }
    else { MetricRelation::Overlap }
}

/// Compare only candidates that each independently satisfy the frozen scope.
/// Overlapping intervals cannot establish robust dominance.
pub fn compare_candidates(spec: &LifecycleSpec, baseline: &CandidateRecord, candidate: &CandidateRecord) -> Comparison {
    let baseline_eval = evaluate_candidate(spec, baseline);
    let candidate_eval = evaluate_candidate(spec, candidate);
    if baseline_eval.disposition == Disposition::NotComparable || candidate_eval.disposition == Disposition::NotComparable {
        return Comparison {
            decision: ComparisonDecision::NotComparable, candidate: candidate_eval, baseline: baseline_eval,
            compared_dimensions: 0, candidate_better_dimensions: Vec::new(), candidate_worse_dimensions: Vec::new(),
            unresolved_dimensions: Vec::new(),
            claim_ceiling: "No comparison: application or lifecycle scope is not matched.".to_string(),
        };
    }
    if baseline_eval.disposition != Disposition::Qualified || candidate_eval.disposition != Disposition::Qualified {
        return Comparison {
            decision: ComparisonDecision::Indeterminate, candidate: candidate_eval, baseline: baseline_eval,
            compared_dimensions: 0, candidate_better_dimensions: Vec::new(), candidate_worse_dimensions: Vec::new(),
            unresolved_dimensions: vec!["candidate_or_baseline_qualification".to_string()],
            claim_ceiling: "No superiority claim: at least one record is not qualified.".to_string(),
        };
    }

    let mut dimensions = vec![
        ("greenhouse_gas_kg_co2e_per_mwh".to_string(),
            candidate_eval.summary.greenhouse_gas_kg_co2e_per_mwh.unwrap(),
            baseline_eval.summary.greenhouse_gas_kg_co2e_per_mwh.unwrap(), false),
        ("primary_energy_mj_per_mwh".to_string(),
            candidate_eval.summary.primary_energy_mj_per_mwh.unwrap(),
            baseline_eval.summary.primary_energy_mj_per_mwh.unwrap(), false),
        ("total_virgin_critical_material_g_per_mwh".to_string(),
            candidate_eval.summary.total_virgin_critical_material_g_per_mwh.unwrap(),
            baseline_eval.summary.total_virgin_critical_material_g_per_mwh.unwrap(), false),
    ];
    for item in &candidate_eval.summary.virgin_element_intensities {
        let base = baseline_eval.summary.virgin_element_intensities.iter()
            .find(|other| other.element == item.element).and_then(|other| other.virgin_g_per_mwh).unwrap();
        dimensions.push((format!("virgin_{:?}_g_per_mwh", item.element), item.virgin_g_per_mwh.unwrap(), base, false));
    }
    for item in &candidate_eval.summary.element_recovery_yields {
        let baseline_item = baseline_eval.summary.element_recovery_yields.iter()
            .find(|other| other.element == item.element).unwrap();
        if item.applicable && baseline_item.applicable {
            dimensions.push((
                format!("recovery_{:?}_yield", item.element),
                item.recovery_yield.unwrap(),
                baseline_item.recovery_yield.unwrap(),
                true,
            ));
        }
    }
    if candidate_eval.summary.end_of_life_recovery_applicable
        && baseline_eval.summary.end_of_life_recovery_applicable
    {
        dimensions.push((
            "end_of_life_recovery_yield".to_string(),
            candidate_eval.summary.end_of_life_recovery_yield.unwrap(),
            baseline_eval.summary.end_of_life_recovery_yield.unwrap(),
            true,
        ));
    }

    let mut better = Vec::new();
    let mut worse = Vec::new();
    let mut unresolved_dimensions = Vec::new();
    let mut candidate_nonworse = true;
    let mut baseline_nonworse = true;
    for (name, candidate_value, baseline_value, higher_better) in &dimensions {
        let relation = if *higher_better {
            higher_is_better(*candidate_value, *baseline_value)
        } else { lower_is_better(*candidate_value, *baseline_value) };
        match relation {
            MetricRelation::CandidateBetter => { better.push(name.clone()); baseline_nonworse = false; }
            MetricRelation::CandidateWorse => { worse.push(name.clone()); candidate_nonworse = false; }
            MetricRelation::CandidateNoWorse => baseline_nonworse = false,
            MetricRelation::BaselineNoWorse => candidate_nonworse = false,
            MetricRelation::Overlap => {
                unresolved_dimensions.push(name.clone());
                candidate_nonworse = false;
                baseline_nonworse = false;
            }
        }
    }
    let decision = if candidate_nonworse && !better.is_empty() {
        ComparisonDecision::CandidateDominates
    } else if baseline_nonworse && !worse.is_empty() {
        ComparisonDecision::BaselineDominates
    } else if !better.is_empty() && !worse.is_empty() {
        ComparisonDecision::Tradeoff
    } else { ComparisonDecision::Indeterminate };

    Comparison {
        decision, candidate: candidate_eval, baseline: baseline_eval,
        compared_dimensions: dimensions.len(), candidate_better_dimensions: better,
        candidate_worse_dimensions: worse, unresolved_dimensions,
        claim_ceiling: "Robust interval Pareto relation on registered dimensions only; no universal or market-wide SOTA claim.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(ch: char) -> String { format!("sha256:{}", ch.to_string().repeat(64)) }
    fn spec() -> LifecycleSpec {
        LifecycleSpec {
            benchmark_id: "MAG-LIFECYCLE-001".to_string(), scope_digest: digest('a'),
            application_contract_digest: digest('b'), system_boundary_digest: digest('c'),
            allocation_method_id: "cutoff_no_avoided_burden_v0".to_string(), geography_id: "ZA".to_string(),
            electricity_scenario_id: "ZA-GRID-2026-DECLARED".to_string(), optimization_budget_digest: digest('d'),
            minimum_accepted_shaft_service_mwh: 10.0, required_elements: MaterialElement::ALL.to_vec(),
            required_impact_stages: ImpactStage::ALL.to_vec(),
        }
    }
    // Synthetic positive-path controls only: these in-memory values exercise the
    // evaluator's admissible evidence-class branches. They are not physical
    // measurements, production records, or a claim that any motor was tested.
    fn candidate(id: &str, ghg: f64, energy: f64, virgin_nd: f64) -> CandidateRecord {
        let s = spec();
        let mut material_flows = Vec::new();
        for element in MaterialElement::ALL {
            for source_class in SourceClass::ALL {
                let mass = match (element, source_class) {
                    (MaterialElement::Nd, SourceClass::Virgin) => virgin_nd,
                    (MaterialElement::Nd, SourceClass::ExternalSecondaryPostConsumer) => 5.0,
                    (MaterialElement::Pr, SourceClass::Virgin) => 30.0,
                    (MaterialElement::Dy, SourceClass::Virgin) => 2.0,
                    (MaterialElement::Tb, SourceClass::Virgin) => 1.0,
                    _ => 0.0,
                };
                material_flows.push(MaterialFlow {
                    flow_id: format!("{:?}-{:?}", element, source_class), element, source_class,
                    mass_g: Interval::new(mass, mass + 0.1),
                    lot_id: format!("LOT-{:?}-{:?}", element, source_class),
                    provenance_record_id: source_class.requires_provenance()
                        .then(|| format!("PROV-{:?}-{:?}", element, source_class)),
                    receipt_digest: digest('e'), evidence_class: EvidenceClass::ProductionRecord,
                });
            }
        }
        let impact_records = ImpactStage::ALL.iter().enumerate().map(|(index, stage)| ImpactRecord {
            record_id: format!("IMPACT-{index}"), stage: *stage,
            greenhouse_gas_kg_co2e: Interval::new(ghg / 6.0, ghg / 6.0 + 0.01),
            primary_energy_mj: Interval::new(energy / 6.0, energy / 6.0 + 0.1),
            method_id: "LCI-METHOD-001".to_string(), dataset_or_measurement_digest: digest('f'),
            evidence_class: EvidenceClass::ModelledImpact,
        }).collect();
        let recovery_events = MaterialElement::ALL.iter().enumerate().map(|(index, element)| RecoveryEvent {
            event_id: format!("RECOVERY-{index}"),
            recovery_passport_id: format!("RECOVERY-PASSPORT-{id}-{index}"),
            recovery_passport_digest: digest('7'),
            recovery_passport_disposition: RecoveryPassportDisposition::Qualified,
            elemental_composition_digest: digest('8'),
            element: *element,
            route_id: "MECHANICAL-LIBERATION-001".to_string(),
            input_mass_g: Interval::new(100.0, 100.0), recovered_mass_g: Interval::new(80.0, 80.0),
            evidence_receipt_id: format!("REC-RECEIPT-{index}"), evidence_digest: digest('1'),
            evidence_class: EvidenceClass::ProductionRecord,
        }).collect();
        CandidateRecord {
            candidate_id: id.to_string(), scope_digest: s.scope_digest,
            application_contract_digest: s.application_contract_digest, system_boundary_digest: s.system_boundary_digest,
            allocation_method_id: s.allocation_method_id, geography_id: s.geography_id,
            electricity_scenario_id: s.electricity_scenario_id, optimization_budget_digest: s.optimization_budget_digest,
            service_delivered_mwh: Interval::new(10.0, 10.0), service_evidence_id: format!("SERVICE-{id}"),
            service_evidence_digest: digest('2'), service_evidence_class: EvidenceClass::PhysicalMeasurement,
            material_flows, impact_records, recovery_events,
        }
    }

    #[test]
    fn complete_record_with_admissible_evidence_classes_is_qualified() {
        let result = evaluate_candidate(&spec(), &candidate("BASE", 100.0, 500.0, 100.0));
        assert_eq!(result.disposition, Disposition::Qualified);
        assert_eq!(result.summary.virgin_element_intensities.len(), 4);
        assert_eq!(result.summary.element_recovery_yields.len(), 4);
        assert!(result.summary.element_recovery_yields.iter().all(|item| item.applicable));
        assert!(result.summary.greenhouse_gas_kg_co2e_per_mwh.is_some());
    }
    #[test]
    fn service_is_the_normalization_denominator() {
        let result = evaluate_candidate(&spec(), &candidate("BASE", 100.0, 500.0, 100.0));
        let value = result.summary.greenhouse_gas_kg_co2e_per_mwh.expect("normalized impact");
        assert!(value.lower <= 10.0);
        assert!(value.upper >= 10.0);
    }
    #[test]
    fn missing_impact_stage_is_indeterminate() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0); item.impact_records.pop();
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Indeterminate);
        assert!(result.blockers.contains(&Blocker::MissingImpactStage));
    }
    #[test]
    fn missing_material_source_class_is_not_zero_filled() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.material_flows.retain(|f| !(f.element == MaterialElement::Dy && f.source_class == SourceClass::Virgin));
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Indeterminate);
        assert!(result.blockers.contains(&Blocker::MissingMaterialFlow));
    }
    #[test]
    fn duplicate_provenance_cannot_be_credited_twice() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        let duplicate = item.material_flows.iter_mut().find(|f| {
            f.element == MaterialElement::Nd && f.source_class == SourceClass::ExternalSecondaryPostConsumer
        }).expect("post-consumer row");
        duplicate.provenance_record_id = Some("PROV-DUPLICATE".to_string());
        item.material_flows.push(MaterialFlow {
            flow_id: "ND-SECOND-CLAIM".to_string(), element: MaterialElement::Nd,
            source_class: SourceClass::DirectReuse, mass_g: Interval::new(1.0, 1.0),
            lot_id: "LOT-DIRECT-REUSE".to_string(), provenance_record_id: Some("PROV-DUPLICATE".to_string()),
            receipt_digest: digest('3'), evidence_class: EvidenceClass::ProductionRecord,
        });
        let result = evaluate_candidate(&spec(), &item);
        assert!(result.blockers.contains(&Blocker::DuplicateProvenanceCredit));
        assert_ne!(result.disposition, Disposition::Qualified);
    }
    #[test]
    fn recovered_feedstock_requires_source_provenance() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        let flow = item.material_flows.iter_mut().find(|f| f.source_class == SourceClass::ExternalSecondaryPostConsumer)
            .expect("secondary row");
        flow.provenance_record_id = None;
        let result = evaluate_candidate(&spec(), &item);
        assert!(result.blockers.contains(&Blocker::MissingSourceProvenance));
        assert_eq!(result.disposition, Disposition::Indeterminate);
    }

    #[test]
    fn internal_recycled_stream_requires_scrap_origin_provenance() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        let flow = item.material_flows.iter_mut().find(|f| f.source_class == SourceClass::InternalRecycled)
            .expect("internal scrap row");
        flow.provenance_record_id = None;
        let result = evaluate_candidate(&spec(), &item);
        assert!(result.blockers.contains(&Blocker::MissingSourceProvenance));
        assert_eq!(result.disposition, Disposition::Indeterminate);
    }
    #[test]
    fn synthetic_service_cannot_qualify_physical_lifetime() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.service_evidence_class = EvidenceClass::SyntheticControl;
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Indeterminate);
        assert!(result.blockers.contains(&Blocker::NonPhysicalServiceEvidence));
    }
    #[test]
    fn definite_service_shortfall_fails() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.service_delivered_mwh = Interval::new(8.0, 9.0);
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Fail);
        assert!(result.blockers.contains(&Blocker::ServiceBelowMinimum));
    }
    #[test]
    fn service_interval_crossing_target_is_indeterminate() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.service_delivered_mwh = Interval::new(9.5, 10.5);
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Indeterminate);
        assert!(result.blockers.contains(&Blocker::ServiceThresholdUnresolved));
    }
    #[test]
    fn recovery_overclaim_is_a_hard_failure() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.recovery_events[0].recovered_mass_g = Interval::new(101.0, 102.0);
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Fail);
        assert!(result.blockers.contains(&Blocker::RecoveredMassExceedsInput));
    }
    #[test]
    fn recovery_interval_overlap_is_indeterminate() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.recovery_events[0].input_mass_g = Interval::new(99.0, 101.0);
        item.recovery_events[0].recovered_mass_g = Interval::new(100.0, 100.5);
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Indeterminate);
        assert!(result.blockers.contains(&Blocker::InvalidRecoveryMass));
    }
    #[test]
    fn upstream_recovery_passport_must_be_qualified() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.recovery_events[0].recovery_passport_disposition = RecoveryPassportDisposition::Indeterminate;
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Indeterminate);
        assert!(result.blockers.contains(&Blocker::RecoveryPassportNotQualified));
    }
    #[test]
    fn failed_upstream_recovery_passport_fails_closed() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.recovery_events[0].recovery_passport_disposition = RecoveryPassportDisposition::Fail;
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Fail);
        assert!(result.blockers.contains(&Blocker::RecoveryPassportNotQualified));
    }
    #[test]
    fn not_comparable_upstream_passport_blocks_lifecycle_comparison() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.recovery_events[0].recovery_passport_disposition = RecoveryPassportDisposition::NotComparable;
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::NotComparable);
        assert!(result.blockers.contains(&Blocker::RecoveryPassportNotComparable));
    }
    #[test]
    fn negative_avoided_burden_credit_is_rejected_in_v01() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0);
        item.impact_records[5].greenhouse_gas_kg_co2e = Interval::new(-10.0, -5.0);
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Indeterminate);
        assert!(result.blockers.contains(&Blocker::InvalidImpactInterval));
    }
    #[test]
    fn changed_grid_scenario_is_not_comparable() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0); item.electricity_scenario_id = "OTHER-GRID".to_string();
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::NotComparable);
        assert!(result.blockers.contains(&Blocker::ScopeMismatch));
    }
    #[test]
    fn mismatched_optimization_budget_is_not_comparable() {
        let mut item = candidate("BASE", 100.0, 500.0, 100.0); item.optimization_budget_digest = digest('9');
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::NotComparable);
        assert!(result.blockers.contains(&Blocker::OptimizationBudgetMismatch));
    }
    #[test]
    fn robust_pareto_dominance_requires_separation_on_every_dimension() {
        let baseline = candidate("BASE", 100.0, 500.0, 100.0);
        let candidate = candidate("CANDIDATE", 80.0, 400.0, 70.0);
        let result = compare_candidates(&spec(), &baseline, &candidate);
        assert_eq!(result.decision, ComparisonDecision::CandidateDominates);
        assert!(!result.candidate_better_dimensions.is_empty());
        assert_eq!(result.candidate_worse_dimensions.len(), 0);
    }
    #[test]
    fn an_environmental_material_tradeoff_is_not_hidden_by_weighting() {
        let baseline = candidate("BASE", 100.0, 500.0, 100.0);
        let candidate = candidate("CANDIDATE", 80.0, 450.0, 130.0);
        let result = compare_candidates(&spec(), &baseline, &candidate);
        assert_eq!(result.decision, ComparisonDecision::Tradeoff);
        assert!(result.candidate_better_dimensions.contains(&"greenhouse_gas_kg_co2e_per_mwh".to_string()));
        assert!(result.candidate_worse_dimensions.contains(&"total_virgin_critical_material_g_per_mwh".to_string()));
    }
    #[test]
    fn overlapping_intervals_do_not_establish_dominance() {
        let baseline = candidate("BASE", 100.0, 500.0, 100.0);
        let candidate = candidate("CANDIDATE", 99.9, 499.9, 99.9);
        let result = compare_candidates(&spec(), &baseline, &candidate);
        assert_eq!(result.decision, ComparisonDecision::Indeterminate);
    }

    #[test]
    fn every_registered_element_has_a_separate_recovery_yield() {
        let result = evaluate_candidate(&spec(), &candidate("BASE", 100.0, 500.0, 100.0));
        assert_eq!(result.disposition, Disposition::Qualified);
        assert_eq!(result.summary.element_recovery_yields.len(), 4);
        assert!(result.summary.element_recovery_yields.iter().all(|item| {
            item.applicable && item.recovery_yield.is_some_and(|yield_interval| {
                yield_interval.lower == 0.8 && yield_interval.upper == 0.8
            })
        }));
    }

    #[test]
    fn element_recovery_tradeoff_is_not_hidden_by_aggregate_yield() {
        let baseline = candidate("BASE", 100.0, 500.0, 100.0);
        let mut alternative = candidate("ALTERNATIVE", 80.0, 400.0, 70.0);
        alternative.recovery_events[0].recovered_mass_g = Interval::new(50.0, 50.0);
        for event in alternative.recovery_events.iter_mut().skip(1) {
            event.recovered_mass_g = Interval::new(95.0, 95.0);
        }
        let result = compare_candidates(&spec(), &baseline, &alternative);
        assert_eq!(result.decision, ComparisonDecision::Tradeoff);
        assert!(result.candidate_worse_dimensions.contains(&"recovery_Nd_yield".to_string()));
        assert!(result.candidate_better_dimensions.contains(&"end_of_life_recovery_yield".to_string()));
    }

    #[test]
    fn lifecycle_scope_cannot_omit_required_stages() {
        let mut incomplete_spec = spec();
        incomplete_spec.required_impact_stages.remove(1);
        let result = evaluate_candidate(&incomplete_spec, &candidate("BASE", 100.0, 500.0, 100.0));
        assert_eq!(result.disposition, Disposition::NotComparable);
        assert!(result.blockers.contains(&Blocker::InvalidSpec));
    }

    #[test]
    fn rare_earth_free_candidate_uses_explicit_zero_flows_without_fake_recovery_rate() {
        let mut item = candidate("FERRITE-SYNRM", 100.0, 500.0, 0.0);
        for flow in &mut item.material_flows {
            flow.mass_g = Interval::new(0.0, 0.0);
            flow.provenance_record_id = None;
        }
        for event in &mut item.recovery_events {
            event.input_mass_g = Interval::new(0.0, 0.0);
            event.recovered_mass_g = Interval::new(0.0, 0.0);
        }
        let result = evaluate_candidate(&spec(), &item);
        assert_eq!(result.disposition, Disposition::Qualified);
        assert_eq!(result.summary.total_virgin_critical_material_g_per_mwh, Some(Interval::new(0.0, 0.0)));
        assert!(!result.summary.end_of_life_recovery_applicable);
        assert!(result.summary.end_of_life_recovery_yield.is_none());
        assert!(result.summary.element_recovery_yields.iter().all(|item| !item.applicable && item.recovery_yield.is_none()));
    }

    #[test]
    fn rare_earth_free_topology_is_compared_without_fake_recovery_penalty() {
        let baseline = candidate("NDFEB", 100.0, 500.0, 100.0);
        let mut alternative = candidate("FERRITE-SYNRM", 100.0, 500.0, 0.0);
        for flow in &mut alternative.material_flows {
            flow.mass_g = Interval::new(0.0, 0.0);
            flow.provenance_record_id = None;
        }
        for event in &mut alternative.recovery_events {
            event.input_mass_g = Interval::new(0.0, 0.0);
            event.recovered_mass_g = Interval::new(0.0, 0.0);
        }
        let result = compare_candidates(&spec(), &baseline, &alternative);
        assert_eq!(result.decision, ComparisonDecision::CandidateDominates);
        assert!(result.candidate_better_dimensions.contains(
            &"total_virgin_critical_material_g_per_mwh".to_string()
        ));
        assert!(!result.unresolved_dimensions.iter().any(|name| name.contains("recovery")));
    }
}
