#![forbid(unsafe_code)]

//! Monotone archive API for independently replayed physical-mobility candidates.
//!
//! This module qualifies only the supplied synthetic physical mobility model.
//! It does not qualify source evidence, actor knowledge, authority, legal access,
//! field conditions, or delivered beneficiary service.

use crate::mobility_oracle::{
    FeasibilityStatus, MOBILITY_CLAIM_CEILING, MOBILITY_INSTANCE_SCHEMA, MOBILITY_REPORT_SCHEMA,
    MobilityAction, MobilityDisposition, MobilityInstance, MobilityReport, PolicyMode,
    mobility_instance_digest, mobility_plan_digest, validate_mobility_instance,
    validate_mobility_instance_for_verification, verify_mobility_report,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const MOBILITY_CANDIDATE_RECEIPT_SCHEMA: &str =
    "safrb-mobility-candidate-receipt-v0.1";
pub const MOBILITY_CANDIDATE_ARCHIVE_SCHEMA: &str =
    "safrb-mobility-candidate-archive-v0.1";
pub const MOBILITY_CANDIDATE_VERIFIER_PROFILE: &str =
    "safrb-bounded-mobility-independent-replay-v0.1";
pub const MOBILITY_CANDIDATE_CLAIM_CEILING: &str =
    "Independent replay of a feasible plan against the exact supplied bounded synthetic physical-mobility model only. This does not authenticate source evidence, actor identity, knowledge eligibility, authority, legal access, physical route truth, scenario completeness, dispatch permission, or delivered field service.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobilityCandidateDisposition {
    PhysicalModelVerified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MobilityCandidateReceipt {
    pub schema_version: String,
    pub case_id: String,
    pub instance_sha256: String,
    pub plan_sha256: String,
    pub report_sha256: String,
    pub verifier_profile: String,
    pub disposition: MobilityCandidateDisposition,
    pub claim_ceiling: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifiedMobilityCandidateArchive {
    pub schema_version: String,
    pub case_id: String,
    pub instance_sha256: String,
    entries: Vec<MobilityCandidateReceipt>,
    pub claim_ceiling: String,
}

/// Hashes the deterministic Serde JSON serialization used by this verifier profile.
/// This is not a digest of arbitrary original input bytes or a detached signature.
fn report_digest(report: &MobilityReport) -> Result<String, String> {
    let bytes = serde_json::to_vec(report)
        .map_err(|error| format!("could not encode mobility report: {error}"))?;
    let mut payload = b"LUMINOUS-SAFRB-MOBILITY-CANDIDATE-REPORT-V1\0".to_vec();
    payload.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
    payload.extend_from_slice(&bytes);
    Ok(format!("sha256:{:x}", Sha256::digest(payload)))
}

/// Independently verifies a mobility report and emits a receipt for its exact
/// feasible plan. The resulting disposition is deliberately physical-model-only.
pub fn verify_mobility_candidate(
    instance: &MobilityInstance,
    report: &MobilityReport,
) -> Result<MobilityCandidateReceipt, String> {
    verify_mobility_report(instance, report)?;

    if report.plan.is_none() || report.plan_sha256.is_none() {
        return Err("candidate has no independently replayable feasible plan".to_string());
    }
    if report.mobility_status
        != crate::mobility_oracle::FeasibilityStatus::Feasible
    {
        return Err("candidate mobility status is not feasible".to_string());
    }

    let instance_sha256 = mobility_instance_digest(instance)?;
    let plan_sha256 = mobility_plan_digest(
        report
            .plan
            .as_ref()
            .ok_or_else(|| "candidate plan disappeared after verification".to_string())?,
    )?;
    if report.plan_sha256.as_deref() != Some(plan_sha256.as_str()) {
        return Err("candidate plan digest does not match the replayed plan".to_string());
    }

    Ok(MobilityCandidateReceipt {
        schema_version: MOBILITY_CANDIDATE_RECEIPT_SCHEMA.to_string(),
        case_id: instance.case_id.clone(),
        instance_sha256,
        plan_sha256,
        report_sha256: report_digest(report)?,
        verifier_profile: MOBILITY_CANDIDATE_VERIFIER_PROFILE.to_string(),
        disposition: MobilityCandidateDisposition::PhysicalModelVerified,
        claim_ceiling: MOBILITY_CANDIDATE_CLAIM_CEILING.to_string(),
    })
}

/// Replays the independent verifier and checks every field of a portable
/// physical-candidate receipt against the supplied source model and report.
pub fn verify_mobility_candidate_receipt(
    instance: &MobilityInstance,
    report: &MobilityReport,
    receipt: &MobilityCandidateReceipt,
) -> Result<(), String> {
    let expected = verify_mobility_candidate(instance, report)?;
    if &expected != receipt {
        return Err("mobility candidate receipt does not match independent replay".to_string());
    }
    Ok(())
}

impl VerifiedMobilityCandidateArchive {
    pub fn new(instance: &MobilityInstance) -> Result<Self, String> {
        validate_mobility_instance(instance)?;
        Ok(Self {
            schema_version: MOBILITY_CANDIDATE_ARCHIVE_SCHEMA.to_string(),
            case_id: instance.case_id.clone(),
            instance_sha256: mobility_instance_digest(instance)?,
            entries: Vec::new(),
            claim_ceiling: MOBILITY_CANDIDATE_CLAIM_CEILING.to_string(),
        })
    }

    pub fn entries(&self) -> &[MobilityCandidateReceipt] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Admits only a candidate that passes independent physical-model replay.
    ///
    /// Re-admitting the exact same plan/report is idempotent. A receipt for an
    /// already archived plan cannot be silently replaced by a different report.
    /// Failed verification never changes the archive.
    pub fn admit(
        &mut self,
        instance: &MobilityInstance,
        report: &MobilityReport,
    ) -> Result<MobilityCandidateReceipt, String> {
        self.validate_binding(instance)?;
        let receipt = verify_mobility_candidate(instance, report)?;

        if let Some(existing) = self
            .entries
            .iter()
            .find(|entry| entry.plan_sha256 == receipt.plan_sha256)
        {
            if existing == &receipt {
                return Ok(existing.clone());
            }
            return Err(
                "candidate plan is already archived with a different report receipt".to_string(),
            );
        }

        self.entries.push(receipt.clone());
        Ok(receipt)
    }

    /// Verifies the archive binding and independently replays every supplied
    /// report needed to substantiate an archived receipt. Extra reports are
    /// allowed; every archive entry must have exactly one matching receipt.
    pub fn verify(
        &self,
        instance: &MobilityInstance,
        reports: &[MobilityReport],
    ) -> Result<(), String> {
        self.validate_binding(instance)?;

        let mut verified_by_plan = BTreeMap::new();
        for report in reports {
            if let Ok(receipt) = verify_mobility_candidate(instance, report) {
                if verified_by_plan
                    .insert(receipt.plan_sha256.clone(), receipt)
                    .is_some()
                {
                    return Err(
                        "multiple supplied reports verify to the same candidate plan".to_string(),
                    );
                }
            }
        }

        let mut seen_plans = BTreeSet::new();
        for archived in &self.entries {
            if !seen_plans.insert(archived.plan_sha256.as_str()) {
                return Err("archive contains a duplicate candidate plan".to_string());
            }
            let verified = verified_by_plan
                .get(&archived.plan_sha256)
                .ok_or_else(|| {
                    "archive entry has no independently verified source report".to_string()
                })?;
            let source_report = reports
                .iter()
                .find(|report| {
                    report_digest(report).ok().as_deref()
                        == Some(archived.report_sha256.as_str())
                })
                .ok_or_else(|| {
                    "archive report digest is absent from supplied reports".to_string()
                })?;
            verify_mobility_candidate_receipt(instance, source_report, archived)?;
            if verified != archived {
                return Err(
                    "archive entry differs from its independently verified receipt".to_string(),
                );
            }
        }
        Ok(())
    }

    fn validate_binding(&self, instance: &MobilityInstance) -> Result<(), String> {
        if self.schema_version != MOBILITY_CANDIDATE_ARCHIVE_SCHEMA
            || self.case_id != instance.case_id
            || self.instance_sha256 != mobility_instance_digest(instance)?
            || self.claim_ceiling != MOBILITY_CANDIDATE_CLAIM_CEILING
        {
            return Err("mobility candidate archive is stale or has an invalid binding".to_string());
        }
        Ok(())
    }
}


pub const MOBILITY_COUNTEREXAMPLE_SCHEMA: &str =
    "safrb-mobility-counterexample-v0.1";
pub const MOBILITY_EXACT_NO_GOOD_SCHEMA: &str =
    "safrb-mobility-exact-no-good-v0.1";
pub const MOBILITY_EXACT_NO_GOOD_SET_SCHEMA: &str =
    "safrb-mobility-exact-no-good-set-v0.1";
pub const MOBILITY_SERVICE_FLOOR_PREDICATE: &str =
    "beneficiary_service_floor_not_met";
pub const MOBILITY_COUNTEREXAMPLE_CLAIM_CEILING: &str =
    "Concrete beneficiary service-floor shortfall replayed against one supplied bounded synthetic physical-mobility scenario and one here-and-now plan only. This does not establish source authenticity, actor eligibility, authority, legal access, scenario completeness, dispatch permission, or delivered field service.";
pub const MOBILITY_EXACT_NO_GOOD_CLAIM_CEILING: &str =
    "Excludes only the exact candidate plan digest against the exact supplied physical-model digest under this bounded synthetic profile. It is not a generalized physical constraint or a decision-level authority restriction.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobilityCounterexamplePredicate {
    BeneficiaryServiceFloorNotMet,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MobilityServiceFloorCounterexample {
    pub schema_version: String,
    pub case_id: String,
    pub instance_sha256: String,
    pub plan_sha256: String,
    pub report_sha256: String,
    pub verifier_profile: String,
    pub predicate: MobilityCounterexamplePredicate,
    pub scenario_id: String,
    pub site_id: String,
    pub period: u64,
    pub required_units: u64,
    pub observed_units: u64,
    pub shortfall_units: u64,
    pub claim_ceiling: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobilityEvaluationIndeterminateReason {
    NoSupportedReplayableCounterexample,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MobilityEvaluationUnsupportedReason {
    UnsupportedInputSchema,
    UnsupportedCandidateProfile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "disposition", rename_all = "snake_case")]
pub enum MobilityCandidateEvaluation {
    PhysicalModelVerified {
        receipt: MobilityCandidateReceipt,
    },
    Rejected {
        counterexample: MobilityServiceFloorCounterexample,
    },
    Indeterminate {
        reason: MobilityEvaluationIndeterminateReason,
    },
    Unsupported {
        reason: MobilityEvaluationUnsupportedReason,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MobilityExactCandidateNoGood {
    pub schema_version: String,
    pub case_id: String,
    pub instance_sha256: String,
    pub plan_sha256: String,
    pub counterexample_sha256: String,
    pub verifier_profile: String,
    pub predicate: MobilityCounterexamplePredicate,
    pub claim_ceiling: String,
}

/// Physical-model-only no-good set. Its mutation API is admission-only;
/// serialized bytes are not a cryptographic append-only completeness proof.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MobilityExactNoGoodSet {
    pub schema_version: String,
    pub case_id: String,
    pub instance_sha256: String,
    entries: Vec<MobilityExactCandidateNoGood>,
    pub claim_ceiling: String,
}

pub const MOBILITY_EXACT_NO_GOOD_SET_CLAIM_CEILING: &str =
    "Monotone in-process admission of exact candidate exclusions for one supplied synthetic physical-mobility instance only. The serialized set is not a signature, transparency log, external append-only proof, or completeness proof. Each entry must be independently replayed. This does not qualify evidence authority, actor eligibility, legal access, dispatch permission, or delivered field service.";

/// Position state used only by the narrow counterexample replay. This is kept
/// separate from the mobility oracle's producer and verifier state types.
#[derive(Debug, Clone, PartialEq, Eq)]
enum CounterexamplePosition {
    AtSite(String),
    InTransit {
        arc_id: String,
        arrival_period: u64,
    },
}

fn counterexample_domain_hash(domain: &[u8], bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(domain);
    hasher.update((bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
    format!("sha256:{:x}", hasher.finalize())
}

fn here_and_now_information_set_digest() -> String {
    counterexample_domain_hash(
        b"LUMINOUS-SAFRB-HERE-AND-NOW-V1\0",
        b"all-scenarios-share-one-policy",
    )
}

fn counterexample_digest(
    counterexample: &MobilityServiceFloorCounterexample,
) -> Result<String, String> {
    let bytes = serde_json::to_vec(counterexample)
        .map_err(|error| format!("could not encode mobility counterexample: {error}"))?;
    Ok(counterexample_domain_hash(
        b"LUMINOUS-SAFRB-MOBILITY-COUNTEREXAMPLE-V1\0",
        &bytes,
    ))
}

/// Evaluates a candidate without converting generic verifier failures into
/// solver constraints. Only the supported, independently replayed service-floor
/// witness below can produce Rejected; all other failures remain indeterminate.
pub fn evaluate_mobility_candidate(
    instance: &MobilityInstance,
    report: &MobilityReport,
) -> MobilityCandidateEvaluation {
    if instance.schema_version != MOBILITY_INSTANCE_SCHEMA
        || report.schema_version != MOBILITY_REPORT_SCHEMA
    {
        return MobilityCandidateEvaluation::Unsupported {
            reason: MobilityEvaluationUnsupportedReason::UnsupportedInputSchema,
        };
    }

    if let Ok(receipt) = verify_mobility_candidate(instance, report) {
        return MobilityCandidateEvaluation::PhysicalModelVerified { receipt };
    }

    if !supports_service_floor_counterexample_profile(instance, report) {
        return MobilityCandidateEvaluation::Unsupported {
            reason: MobilityEvaluationUnsupportedReason::UnsupportedCandidateProfile,
        };
    }

    match derive_service_floor_counterexample(instance, report) {
        Ok(Some(counterexample)) => MobilityCandidateEvaluation::Rejected { counterexample },
        Ok(None) | Err(_) => MobilityCandidateEvaluation::Indeterminate {
            reason: MobilityEvaluationIndeterminateReason::NoSupportedReplayableCounterexample,
        },
    }
}

fn supports_service_floor_counterexample_profile(
    instance: &MobilityInstance,
    report: &MobilityReport,
) -> bool {
    if instance.scenarios.len() != 1 {
        return false;
    }
    let Some(plan) = report.plan.as_ref() else {
        return false;
    };
    if plan.mode != PolicyMode::HereAndNow {
        return false;
    }
    let scenario = &instance.scenarios[0];
    scenario.observations.is_empty()
        && scenario.route_closures.is_empty()
        && scenario.route_capacity_overrides.is_empty()
}

/// Independently re-derives the narrow supported service-floor counterexample.
/// The v0.1 diagnostic deliberately abstains for multiple scenarios, adaptive
/// policies, observation/closure timelines, or dynamic capacity overrides.
fn derive_service_floor_counterexample(
    instance: &MobilityInstance,
    report: &MobilityReport,
) -> Result<Option<MobilityServiceFloorCounterexample>, String> {
    if verify_mobility_report(instance, report).is_ok() {
        return Ok(None);
    }
    validate_mobility_instance_for_verification(instance)?;

    if report.schema_version != MOBILITY_REPORT_SCHEMA
        || report.case_id != instance.case_id
        || report.instance_sha256 != mobility_instance_digest(instance)?
        || report.claim_ceiling != MOBILITY_CLAIM_CEILING
        || report.disposition != MobilityDisposition::HereAndNowFeasible
        || report.here_and_now_status != FeasibilityStatus::Feasible
        || report.mobility_status != FeasibilityStatus::Feasible
    {
        return Ok(None);
    }

    let Some(plan) = report.plan.as_ref() else {
        return Ok(None);
    };
    let Some(submitted_plan_digest) = report.plan_sha256.as_deref() else {
        return Ok(None);
    };
    let plan_sha256 = mobility_plan_digest(plan)?;
    if submitted_plan_digest != plan_sha256 || plan.mode != PolicyMode::HereAndNow {
        return Ok(None);
    }

    if instance.scenarios.len() != 1 {
        return Ok(None);
    }
    let scenario = &instance.scenarios[0];
    if !scenario.observations.is_empty()
        || !scenario.route_closures.is_empty()
        || !scenario.route_capacity_overrides.is_empty()
    {
        return Ok(None);
    }

    let expected_information_set = here_and_now_information_set_digest();
    let mut submitted = BTreeMap::<(u64, String), &MobilityAction>::new();
    for decision in &plan.decisions {
        if decision.period >= instance.horizon_last_period
            || decision.information_set_sha256 != expected_information_set
            || !instance.units.iter().any(|unit| unit.unit_id == decision.unit_id)
            || submitted
                .insert(
                    (decision.period, decision.unit_id.clone()),
                    &decision.action,
                )
                .is_some()
        {
            return Ok(None);
        }
    }

    let mut used = BTreeSet::<(u64, String)>::new();
    let mut positions = instance
        .units
        .iter()
        .map(|unit| CounterexamplePosition::AtSite(unit.initial_site_id.clone()))
        .collect::<Vec<_>>();
    let mut first_shortfall = None;

    for period in 0..=instance.horizon_last_period {
        // Advance arrivals before checking service at this boundary.
        for index in 0..positions.len() {
            let transit = match &positions[index] {
                CounterexamplePosition::AtSite(_) => None,
                CounterexamplePosition::InTransit {
                    arc_id,
                    arrival_period,
                } => Some((arc_id.clone(), *arrival_period)),
            };
            if let Some((arc_id, arrival_period)) = transit {
                if arrival_period < period {
                    return Ok(None);
                }
                if arrival_period == period {
                    let Some(arc) = instance.arcs.iter().find(|arc| arc.arc_id == arc_id) else {
                        return Ok(None);
                    };
                    positions[index] =
                        CounterexamplePosition::AtSite(arc.to_site_id.clone());
                }
            }
        }

        // A service-floor shortfall is the only physical contradiction supported
        // by this first counterexample profile.
        for floor in scenario
            .service_floors
            .iter()
            .filter(|floor| floor.period == period)
        {
            let observed_count = positions
                .iter()
                .filter(|position| {
                    matches!(position, CounterexamplePosition::AtSite(site) if site == &floor.site_id)
                })
                .count();
            let observed_units =
                u64::try_from(observed_count).map_err(|_| "observed unit count exceeds u64")?;
            if observed_units < floor.minimum_units && first_shortfall.is_none() {
                first_shortfall = Some((
                    floor.site_id.clone(),
                    period,
                    floor.minimum_units,
                    observed_units,
                ));
            }
        }

        if period == instance.horizon_last_period {
            break;
        }

        let mut pending_moves = Vec::<(usize, String, u64)>::new();
        let mut arc_use = BTreeMap::<String, u64>::new();
        let mut corridor_use = BTreeMap::<String, u64>::new();

        for (unit_index, position) in positions.iter().enumerate() {
            let CounterexamplePosition::AtSite(site_id) = position else {
                continue;
            };
            let unit_id = instance.units[unit_index].unit_id.clone();
            let key = (period, unit_id.clone());
            let Some(action) = submitted.get(&key).copied() else {
                return Ok(None);
            };
            used.insert(key);

            if let MobilityAction::Move { arc_id } = action {
                let Some(arc) = instance.arcs.iter().find(|arc| arc.arc_id == *arc_id) else {
                    return Ok(None);
                };
                if arc.from_site_id != *site_id
                    || !arc.available_departure_periods.contains(&period)
                    || arc.travel_time_periods == 0
                {
                    return Ok(None);
                }
                let Some(arrival_period) = period.checked_add(arc.travel_time_periods) else {
                    return Ok(None);
                };
                let Some(next_arc) = arc_use.get(arc_id).copied().unwrap_or(0).checked_add(1)
                else {
                    return Ok(None);
                };
                arc_use.insert(arc_id.clone(), next_arc);
                let Some(next_corridor) = corridor_use
                    .get(&arc.corridor_ref)
                    .copied()
                    .unwrap_or(0)
                    .checked_add(1)
                else {
                    return Ok(None);
                };
                corridor_use.insert(arc.corridor_ref.clone(), next_corridor);
                pending_moves.push((unit_index, arc_id.clone(), arrival_period));
            }
        }

        for (arc_id, used_units) in &arc_use {
            let Some(arc) = instance.arcs.iter().find(|arc| arc.arc_id == *arc_id) else {
                return Ok(None);
            };
            if *used_units > arc.arc_capacity_per_departure {
                return Ok(None);
            }
        }
        for (corridor_ref, used_units) in &corridor_use {
            let Some(arc) = instance
                .arcs
                .iter()
                .find(|arc| arc.corridor_ref == *corridor_ref)
            else {
                return Ok(None);
            };
            if *used_units > arc.corridor_capacity_per_departure {
                return Ok(None);
            }
        }

        for (unit_index, arc_id, arrival_period) in pending_moves {
            positions[unit_index] = CounterexamplePosition::InTransit {
                arc_id,
                arrival_period,
            };
        }
    }

    // A malformed/incomplete/extra decision set is not a supported negative
    // physical witness; leave it indeterminate rather than infer infeasibility.
    if used.len() != submitted.len() {
        return Ok(None);
    }
    let Some((site_id, period, required_units, observed_units)) = first_shortfall else {
        return Ok(None);
    };

    let counterexample = MobilityServiceFloorCounterexample {
        schema_version: MOBILITY_COUNTEREXAMPLE_SCHEMA.to_string(),
        case_id: instance.case_id.clone(),
        instance_sha256: mobility_instance_digest(instance)?,
        plan_sha256,
        report_sha256: report_digest(report)?,
        verifier_profile: MOBILITY_CANDIDATE_VERIFIER_PROFILE.to_string(),
        predicate: MobilityCounterexamplePredicate::BeneficiaryServiceFloorNotMet,
        scenario_id: scenario.scenario_id.clone(),
        site_id,
        period,
        required_units,
        observed_units,
        shortfall_units: required_units - observed_units,
        claim_ceiling: MOBILITY_COUNTEREXAMPLE_CLAIM_CEILING.to_string(),
    };
    Ok(Some(counterexample))
}

/// Replays the independent, supported counterexample checker and compares every
/// receipt field. A digest or caller-supplied rejection label is never sufficient.
pub fn verify_mobility_counterexample(
    instance: &MobilityInstance,
    report: &MobilityReport,
    counterexample: &MobilityServiceFloorCounterexample,
) -> Result<(), String> {
    let expected = derive_service_floor_counterexample(instance, report)?
        .ok_or_else(|| "no supported service-floor counterexample is replayable".to_string())?;
    if &expected != counterexample {
        return Err("mobility counterexample differs from independent replay".to_string());
    }
    Ok(())
}

/// Converts a replayed counterexample into an exact candidate-and-model no-good.
/// The returned record excludes only the exact plan against the exact physical
/// model digest; it cannot be generalized to neighboring plans or new inputs.
pub fn admit_exact_mobility_no_good(
    instance: &MobilityInstance,
    report: &MobilityReport,
    counterexample: &MobilityServiceFloorCounterexample,
) -> Result<MobilityExactCandidateNoGood, String> {
    verify_mobility_counterexample(instance, report, counterexample)?;
    Ok(MobilityExactCandidateNoGood {
        schema_version: MOBILITY_EXACT_NO_GOOD_SCHEMA.to_string(),
        case_id: instance.case_id.clone(),
        instance_sha256: mobility_instance_digest(instance)?,
        plan_sha256: mobility_plan_digest(
            report
                .plan
                .as_ref()
                .ok_or_else(|| "counterexample report omitted its plan".to_string())?,
        )?,
        counterexample_sha256: counterexample_digest(counterexample)?,
        verifier_profile: MOBILITY_CANDIDATE_VERIFIER_PROFILE.to_string(),
        predicate: counterexample.predicate,
        claim_ceiling: MOBILITY_EXACT_NO_GOOD_CLAIM_CEILING.to_string(),
    })
}

impl MobilityExactNoGoodSet {
    pub fn new(instance: &MobilityInstance) -> Result<Self, String> {
        validate_mobility_instance_for_verification(instance)?;
        Ok(Self {
            schema_version: MOBILITY_EXACT_NO_GOOD_SET_SCHEMA.to_string(),
            case_id: instance.case_id.clone(),
            instance_sha256: mobility_instance_digest(instance)?,
            entries: Vec::new(),
            claim_ceiling: MOBILITY_EXACT_NO_GOOD_SET_CLAIM_CEILING.to_string(),
        })
    }

    pub fn entries(&self) -> &[MobilityExactCandidateNoGood] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Admits only a no-good derived from an independently replayed concrete
    /// service-floor counterexample. Exact duplicate admission is idempotent;
    /// conflicting evidence for the same plan is rejected without mutation.
    pub fn admit(
        &mut self,
        instance: &MobilityInstance,
        report: &MobilityReport,
        counterexample: &MobilityServiceFloorCounterexample,
    ) -> Result<MobilityExactCandidateNoGood, String> {
        self.validate_binding(instance)?;
        let no_good = admit_exact_mobility_no_good(instance, report, counterexample)?;

        if let Some(existing) = self
            .entries
            .iter()
            .find(|entry| entry.plan_sha256 == no_good.plan_sha256)
        {
            if existing == &no_good {
                return Ok(existing.clone());
            }
            return Err(
                "exact candidate already has a conflicting physical no-good receipt".to_string(),
            );
        }

        self.entries.push(no_good.clone());
        Ok(no_good)
    }

    /// Returns true only for the exact plan digest under this exact physical
    /// instance. It does not suppress neighboring plans or new model snapshots.
    pub fn contains_exact_plan(
        &self,
        instance: &MobilityInstance,
        plan_sha256: &str,
    ) -> Result<bool, String> {
        self.validate_binding(instance)?;
        if !is_sha256_digest(plan_sha256) {
            return Err("candidate plan digest is malformed".to_string());
        }
        Ok(self
            .entries
            .iter()
            .any(|entry| entry.plan_sha256 == plan_sha256))
    }

    /// Replays every stored no-good against its exact source report and
    /// counterexample. Extra supplied reports are permitted; every stored entry
    /// must have one exact independently replayable pair.
    pub fn verify(
        &self,
        instance: &MobilityInstance,
        reports: &[(MobilityReport, MobilityServiceFloorCounterexample)],
    ) -> Result<(), String> {
        self.validate_binding(instance)?;

        let mut replayed = BTreeMap::<String, MobilityExactCandidateNoGood>::new();
        for (report, counterexample) in reports {
            let no_good = admit_exact_mobility_no_good(instance, report, counterexample)?;
            if replayed
                .insert(no_good.plan_sha256.clone(), no_good)
                .is_some()
            {
                return Err(
                    "multiple supplied counterexample pairs target the same plan digest"
                        .to_string(),
                );
            }
        }

        let mut seen = BTreeSet::new();
        for archived in &self.entries {
            if !seen.insert(archived.plan_sha256.as_str()) {
                return Err("physical no-good set contains a duplicate plan digest".to_string());
            }
            let replay = replayed.get(&archived.plan_sha256).ok_or_else(|| {
                "physical no-good entry has no independently replayable source pair".to_string()
            })?;
            if replay != archived {
                return Err(
                    "physical no-good entry differs from its independently replayed receipt"
                        .to_string(),
                );
            }
        }
        Ok(())
    }

    fn validate_binding(&self, instance: &MobilityInstance) -> Result<(), String> {
        validate_mobility_instance_for_verification(instance)?;
        if self.schema_version != MOBILITY_EXACT_NO_GOOD_SET_SCHEMA
            || self.case_id != instance.case_id
            || self.instance_sha256 != mobility_instance_digest(instance)?
            || self.claim_ceiling != MOBILITY_EXACT_NO_GOOD_SET_CLAIM_CEILING
        {
            return Err(
                "physical no-good set is stale or has an invalid claim/scope binding".to_string(),
            );
        }
        Ok(())
    }
}

fn is_sha256_digest(value: &str) -> bool {
    let Some(hex) = value.strip_prefix("sha256:") else {
        return false;
    };
    hex.len() == 64
        && hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Checks that an exact no-good is backed by the exact counterexample, report,
/// candidate plan and physical-model digest. This function has no generalized
/// exclusion semantics.
pub fn verify_exact_mobility_no_good(
    instance: &MobilityInstance,
    report: &MobilityReport,
    counterexample: &MobilityServiceFloorCounterexample,
    no_good: &MobilityExactCandidateNoGood,
) -> Result<(), String> {
    let expected = admit_exact_mobility_no_good(instance, report, counterexample)?;
    if &expected != no_good {
        return Err("exact mobility no-good differs from its replayed counterexample".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobility_oracle::{
        MOBILITY_INSTANCE_SCHEMA, MobilityScenario, MobilityUnit, ServiceFloor,
        solve_mobility_policy,
    };

    fn positive_instance() -> MobilityInstance {
        MobilityInstance {
            schema_version: MOBILITY_INSTANCE_SCHEMA.to_string(),
            case_id: "candidate-archive-positive".to_string(),
            horizon_last_period: 1,
            sites: vec!["site-a".to_string(), "site-b".to_string()],
            units: vec![MobilityUnit {
                unit_id: "unit-1".to_string(),
                initial_site_id: "site-a".to_string(),
            }],
            arcs: Vec::new(),
            scenarios: vec![MobilityScenario {
                scenario_id: "world-1".to_string(),
                observations: Vec::new(),
                route_closures: Vec::new(),
                service_floors: vec![ServiceFloor {
                    site_id: "site-a".to_string(),
                    period: 0,
                    minimum_units: 1,
                }],
                route_capacity_overrides: Vec::new(),
            }],
        }
    }

    #[test]
    fn only_independently_replayed_feasible_plan_gets_a_candidate_receipt() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let receipt = verify_mobility_candidate(&instance, &report).unwrap();

        assert_eq!(
            receipt.disposition,
            MobilityCandidateDisposition::PhysicalModelVerified
        );
        assert_eq!(receipt.case_id, instance.case_id);
        assert_eq!(receipt.instance_sha256, mobility_instance_digest(&instance).unwrap());
        assert_eq!(receipt.plan_sha256, report.plan_sha256.clone().unwrap());
        assert_eq!(receipt.verifier_profile, MOBILITY_CANDIDATE_VERIFIER_PROFILE);
        assert!(receipt.claim_ceiling.contains("synthetic physical-mobility model only"));
    }

    #[test]
    fn receipt_mutation_is_rejected_by_independent_replay() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let mut receipt = verify_mobility_candidate(&instance, &report).unwrap();
        receipt.plan_sha256 = "sha256:forged".to_string();

        assert!(verify_mobility_candidate_receipt(&instance, &report, &receipt).is_err());
    }

    #[test]
    fn archive_admission_is_idempotent_and_keeps_one_exact_report_per_plan() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let mut archive = VerifiedMobilityCandidateArchive::new(&instance).unwrap();

        let first = archive.admit(&instance, &report).unwrap();
        let second = archive.admit(&instance, &report).unwrap();

        assert_eq!(first, second);
        assert_eq!(archive.len(), 1);
        archive.verify(&instance, std::slice::from_ref(&report)).unwrap();
    }

    #[test]
    fn same_plan_with_a_different_report_cannot_replace_archived_receipt() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let mut archive = VerifiedMobilityCandidateArchive::new(&instance).unwrap();
        let original = archive.admit(&instance, &report).unwrap();

        // Search accounting is not part of the plan feasibility proof, but it
        // is part of the exact report bytes bound by the archive receipt.
        let mut altered_report = report.clone();
        altered_report.producer_search_steps += 1;
        let altered_receipt = verify_mobility_candidate(&instance, &altered_report).unwrap();
        assert_eq!(original.plan_sha256, altered_receipt.plan_sha256);
        assert_ne!(original.report_sha256, altered_receipt.report_sha256);

        assert!(archive.admit(&instance, &altered_report).is_err());
        assert_eq!(archive.entries(), &[original]);
    }

    #[test]
    fn tampered_archive_receipt_is_rejected_by_offline_replay() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let mut archive = VerifiedMobilityCandidateArchive::new(&instance).unwrap();
        archive.admit(&instance, &report).unwrap();

        archive.entries[0].report_sha256 = "sha256:forged".to_string();
        assert!(archive.verify(&instance, std::slice::from_ref(&report)).is_err());
    }

    #[test]
    fn failed_candidate_does_not_overwrite_or_extend_verified_archive() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let mut archive = VerifiedMobilityCandidateArchive::new(&instance).unwrap();
        archive.admit(&instance, &report).unwrap();

        let before = archive.entries().to_vec();
        let mut invalid_report = report.clone();
        invalid_report.plan_sha256 = Some("sha256:tampered".to_string());

        assert!(archive.admit(&instance, &invalid_report).is_err());
        assert_eq!(archive.entries(), before.as_slice());
    }

    #[test]
    fn archive_is_stale_for_a_changed_physical_input_and_keeps_history() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let mut archive = VerifiedMobilityCandidateArchive::new(&instance).unwrap();
        archive.admit(&instance, &report).unwrap();

        let mut changed = instance.clone();
        changed.case_id = "candidate-archive-changed".to_string();

        assert!(archive.verify(&changed, std::slice::from_ref(&report)).is_err());
        assert_eq!(archive.len(), 1);
        assert_eq!(
            archive.entries()[0].instance_sha256,
            mobility_instance_digest(&instance).unwrap()
        );
    }

    #[test]
    fn serialized_archive_requires_offline_replay_after_round_trip() {
        let instance = positive_instance();
        let report = solve_mobility_policy(&instance).unwrap();
        let mut archive = VerifiedMobilityCandidateArchive::new(&instance).unwrap();
        archive.admit(&instance, &report).unwrap();

        let bytes = serde_json::to_vec(&archive).unwrap();
        let restored: VerifiedMobilityCandidateArchive =
            serde_json::from_slice(&bytes).unwrap();
        restored.verify(&instance, std::slice::from_ref(&report)).unwrap();
    }

    #[test]
    fn portable_candidate_schemas_are_version_bound_and_strict() {
        let receipt_schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/mobility-candidate-receipt-v0.1.schema.json"
        ))
        .unwrap();
        let archive_schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/mobility-candidate-archive-v0.1.schema.json"
        ))
        .unwrap();

        assert_eq!(
            receipt_schema["properties"]["schema_version"]["const"],
            MOBILITY_CANDIDATE_RECEIPT_SCHEMA
        );
        assert_eq!(
            archive_schema["properties"]["schema_version"]["const"],
            MOBILITY_CANDIDATE_ARCHIVE_SCHEMA
        );
        assert_eq!(
            receipt_schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
        assert_eq!(
            archive_schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
    }

    fn service_floor_miss_instance() -> MobilityInstance {
        use crate::mobility_oracle::MovementArc;

        MobilityInstance {
            schema_version: MOBILITY_INSTANCE_SCHEMA.to_string(),
            case_id: "candidate-counterexample-service-floor".to_string(),
            horizon_last_period: 1,
            sites: vec!["site-a".to_string(), "site-b".to_string()],
            units: vec![MobilityUnit {
                unit_id: "unit-1".to_string(),
                initial_site_id: "site-a".to_string(),
            }],
            arcs: vec![MovementArc {
                arc_id: "arc-a-b".to_string(),
                from_site_id: "site-a".to_string(),
                to_site_id: "site-b".to_string(),
                travel_time_periods: 1,
                arc_capacity_per_departure: 1,
                corridor_ref: "corridor-a-b".to_string(),
                corridor_capacity_per_departure: 1,
                available_departure_periods: vec![0],
            }],
            scenarios: vec![MobilityScenario {
                scenario_id: "world-1".to_string(),
                observations: Vec::new(),
                route_closures: Vec::new(),
                service_floors: vec![ServiceFloor {
                    site_id: "site-b".to_string(),
                    period: 1,
                    minimum_units: 1,
                }],
                route_capacity_overrides: Vec::new(),
            }],
        }
    }

    fn forged_service_floor_miss_report() -> (MobilityInstance, MobilityReport) {
        let instance = service_floor_miss_instance();
        let mut report = solve_mobility_policy(&instance).unwrap();
        let plan = report.plan.as_mut().unwrap();
        assert_eq!(plan.mode, PolicyMode::HereAndNow);
        assert_eq!(plan.decisions.len(), 1);
        plan.decisions[0].action = MobilityAction::Wait;
        report.plan_sha256 = Some(mobility_plan_digest(plan).unwrap());
        (instance, report)
    }

    #[test]
    fn supported_service_floor_violation_emits_replayable_typed_counterexample() {
        let (instance, report) = forged_service_floor_miss_report();
        assert!(verify_mobility_report(&instance, &report).is_err());

        let evaluation = evaluate_mobility_candidate(&instance, &report);
        let MobilityCandidateEvaluation::Rejected { counterexample } = evaluation else {
            panic!("supported service-floor violation must be rejected with a typed witness");
        };
        assert_eq!(
            counterexample.predicate,
            MobilityCounterexamplePredicate::BeneficiaryServiceFloorNotMet
        );
        assert_eq!(counterexample.scenario_id, "world-1");
        assert_eq!(counterexample.site_id, "site-b");
        assert_eq!(counterexample.period, 1);
        assert_eq!(counterexample.required_units, 1);
        assert_eq!(counterexample.observed_units, 0);
        assert_eq!(counterexample.shortfall_units, 1);
        assert_eq!(
            counterexample.verifier_profile,
            MOBILITY_CANDIDATE_VERIFIER_PROFILE
        );
        verify_mobility_counterexample(&instance, &report, &counterexample).unwrap();

        let mut forged = counterexample.clone();
        forged.observed_units = 1;
        assert!(verify_mobility_counterexample(&instance, &report, &forged).is_err());
    }

    #[test]
    fn exact_no_good_replays_only_against_its_exact_candidate_and_model() {
        let (instance, report) = forged_service_floor_miss_report();
        let MobilityCandidateEvaluation::Rejected { counterexample } =
            evaluate_mobility_candidate(&instance, &report)
        else {
            panic!("expected a supported service-floor rejection");
        };
        let no_good =
            admit_exact_mobility_no_good(&instance, &report, &counterexample).unwrap();
        let duplicate =
            admit_exact_mobility_no_good(&instance, &report, &counterexample).unwrap();
        assert_eq!(no_good, duplicate);
        verify_exact_mobility_no_good(&instance, &report, &counterexample, &no_good).unwrap();

        let mut different_plan = report.clone();
        different_plan.plan.as_mut().unwrap().decisions[0].action =
            MobilityAction::Move {
                arc_id: "arc-a-b".to_string(),
            };
        different_plan.plan_sha256 = Some(
            mobility_plan_digest(different_plan.plan.as_ref().unwrap()).unwrap(),
        );
        assert!(
            verify_exact_mobility_no_good(
                &instance,
                &different_plan,
                &counterexample,
                &no_good
            )
            .is_err()
        );

        let mut changed_instance = instance.clone();
        changed_instance.case_id = "different-physical-scope".to_string();
        assert!(
            verify_exact_mobility_no_good(
                &changed_instance,
                &report,
                &counterexample,
                &no_good
            )
            .is_err()
        );
    }

    #[test]
    fn exact_no_good_set_is_idempotent_and_never_excludes_neighboring_plans() {
        let (instance, report) = forged_service_floor_miss_report();
        let MobilityCandidateEvaluation::Rejected { counterexample } =
            evaluate_mobility_candidate(&instance, &report)
        else {
            panic!("expected a supported replayable service-floor counterexample");
        };

        let mut set = MobilityExactNoGoodSet::new(&instance).unwrap();
        let first = set.admit(&instance, &report, &counterexample).unwrap();
        let duplicate = set.admit(&instance, &report, &counterexample).unwrap();
        assert_eq!(first, duplicate);
        assert_eq!(set.len(), 1);
        assert!(
            set.contains_exact_plan(&instance, &report.plan_sha256.clone().unwrap())
                .unwrap()
        );

        let mut other_plan = report.plan.as_ref().unwrap().clone();
        other_plan.decisions[0].action = MobilityAction::Move {
            arc_id: "arc-a-b".to_string(),
        };
        let other_digest = mobility_plan_digest(&other_plan).unwrap();
        assert!(!set.contains_exact_plan(&instance, &other_digest).unwrap());

        set.verify(
            &instance,
            &[(report.clone(), counterexample.clone())],
        )
        .unwrap();
    }

    #[test]
    fn conflicting_report_receipt_for_same_plan_is_not_admitted() {
        let (instance, report) = forged_service_floor_miss_report();
        let MobilityCandidateEvaluation::Rejected { counterexample } =
            evaluate_mobility_candidate(&instance, &report)
        else {
            panic!("expected a supported service-floor rejection");
        };
        let mut set = MobilityExactNoGoodSet::new(&instance).unwrap();
        set.admit(&instance, &report, &counterexample).unwrap();

        let mut changed_report = report.clone();
        changed_report.producer_search_steps += 1;
        let MobilityCandidateEvaluation::Rejected {
            counterexample: changed_counterexample,
        } = evaluate_mobility_candidate(&instance, &changed_report)
        else {
            panic!("changed report should retain the same supported physical rejection");
        };
        assert_eq!(report.plan_sha256, changed_report.plan_sha256);
        assert_ne!(
            counterexample.report_sha256,
            changed_counterexample.report_sha256
        );

        assert!(
            set.admit(&instance, &changed_report, &changed_counterexample)
                .is_err()
        );
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn no_good_set_rejects_failed_admission_without_mutation() {
        let (instance, report) = forged_service_floor_miss_report();
        let MobilityCandidateEvaluation::Rejected { mut counterexample } =
            evaluate_mobility_candidate(&instance, &report)
        else {
            panic!("expected a supported service-floor rejection");
        };
        let mut set = MobilityExactNoGoodSet::new(&instance).unwrap();
        counterexample.observed_units = 1;

        assert!(set.admit(&instance, &report, &counterexample).is_err());
        assert!(set.is_empty());
    }

    #[test]
    fn no_good_set_is_stale_for_a_changed_physical_model() {
        let (instance, report) = forged_service_floor_miss_report();
        let MobilityCandidateEvaluation::Rejected { counterexample } =
            evaluate_mobility_candidate(&instance, &report)
        else {
            panic!("expected a supported service-floor rejection");
        };
        let mut set = MobilityExactNoGoodSet::new(&instance).unwrap();
        set.admit(&instance, &report, &counterexample).unwrap();

        let mut changed = instance.clone();
        changed.case_id = "changed-model-snapshot".to_string();
        assert!(set.contains_exact_plan(&changed, &report.plan_sha256.unwrap()).is_err());
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn serialized_no_good_set_requires_offline_replay_and_detects_tampering() {
        let (instance, report) = forged_service_floor_miss_report();
        let MobilityCandidateEvaluation::Rejected { counterexample } =
            evaluate_mobility_candidate(&instance, &report)
        else {
            panic!("expected a supported service-floor rejection");
        };
        let mut set = MobilityExactNoGoodSet::new(&instance).unwrap();
        set.admit(&instance, &report, &counterexample).unwrap();

        let bytes = serde_json::to_vec(&set).unwrap();
        let restored: MobilityExactNoGoodSet = serde_json::from_slice(&bytes).unwrap();
        restored
            .verify(
                &instance,
                &[(report.clone(), counterexample.clone())],
            )
            .unwrap();

        let mut tampered = restored.clone();
        tampered.entries[0].counterexample_sha256 = "sha256:forged".to_string();
        assert!(
            tampered
                .verify(&instance, &[(report, counterexample)])
                .is_err()
        );
    }

    #[test]
    fn generic_digest_failure_remains_indeterminate_and_never_becomes_a_no_good() {
        let instance = service_floor_miss_instance();
        let mut report = solve_mobility_policy(&instance).unwrap();
        report.plan_sha256 = Some("sha256:forged".to_string());

        assert_eq!(
            evaluate_mobility_candidate(&instance, &report),
            MobilityCandidateEvaluation::Indeterminate {
                reason:
                    MobilityEvaluationIndeterminateReason::NoSupportedReplayableCounterexample,
            }
        );
    }

    #[test]
    fn unsupported_report_schema_is_not_a_candidate_rejection() {
        let instance = positive_instance();
        let mut report = solve_mobility_policy(&instance).unwrap();
        report.schema_version = "safrb-mobility-report-v99".to_string();

        assert_eq!(
            evaluate_mobility_candidate(&instance, &report),
            MobilityCandidateEvaluation::Unsupported {
                reason: MobilityEvaluationUnsupportedReason::UnsupportedInputSchema,
            }
        );
    }

    #[test]
    fn adaptive_candidate_is_unsupported_by_the_narrow_counterexample_profile() {
        let instance = positive_instance();
        let mut report = solve_mobility_policy(&instance).unwrap();
        let plan = report.plan.as_mut().unwrap();
        plan.mode = PolicyMode::ObservationAdaptive;
        report.plan_sha256 = Some(mobility_plan_digest(plan).unwrap());

        assert_eq!(
            evaluate_mobility_candidate(&instance, &report),
            MobilityCandidateEvaluation::Unsupported {
                reason: MobilityEvaluationUnsupportedReason::UnsupportedCandidateProfile,
            }
        );
    }

    #[test]
    fn portable_no_good_set_schema_is_strict_and_versioned() {
        let schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/mobility-exact-no-good-set-v0.1.schema.json"
        ))
        .unwrap();
        assert_eq!(
            schema["properties"]["schema_version"]["const"],
            MOBILITY_EXACT_NO_GOOD_SET_SCHEMA
        );
        assert_eq!(
            schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
    }

    #[test]
    fn portable_counterexample_and_no_good_schemas_are_strict_and_versioned() {
        let counterexample_schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/mobility-counterexample-v0.1.schema.json"
        ))
        .unwrap();
        let no_good_schema: serde_json::Value = serde_json::from_str(include_str!(
            "../schemas/mobility-exact-no-good-v0.1.schema.json"
        ))
        .unwrap();

        assert_eq!(
            counterexample_schema["properties"]["schema_version"]["const"],
            MOBILITY_COUNTEREXAMPLE_SCHEMA
        );
        assert_eq!(
            no_good_schema["properties"]["schema_version"]["const"],
            MOBILITY_EXACT_NO_GOOD_SCHEMA
        );
        assert_eq!(
            counterexample_schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );
        assert_eq!(
            no_good_schema["additionalProperties"],
            serde_json::Value::Bool(false)
        );

        assert_eq!(
            serde_json::to_value(MobilityCounterexamplePredicate::BeneficiaryServiceFloorNotMet)
                .unwrap(),
            MOBILITY_SERVICE_FLOOR_PREDICATE
        );
    }

}
