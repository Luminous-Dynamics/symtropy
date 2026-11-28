#![forbid(unsafe_code)]

//! Monotone archive API for independently replayed physical-mobility candidates.
//!
//! This module qualifies only the supplied synthetic physical mobility model.
//! It does not qualify source evidence, actor knowledge, authority, legal access,
//! field conditions, or delivered beneficiary service.

use crate::mobility_oracle::{
    MobilityInstance, MobilityReport, mobility_instance_digest, mobility_plan_digest,
    validate_mobility_instance, verify_mobility_report,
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
}
