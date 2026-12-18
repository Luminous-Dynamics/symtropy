//! Deterministic, evidence-gated plant/site feasibility decisions.
//!
//! This module does not infer botanical suitability. It consumes explicit
//! PASS/FAIL/UNASSESSED reviews and returns an auditable decision with reasons.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateState {
    Pass,
    Fail,
    Unassessed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegalSpeciesStatus {
    VerifiedPermitted,
    Prohibited,
    Unassessed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntendedPlantUse {
    Food,
    Culinary,
    Ornamental,
    BotanicalStudy,
}

impl IntendedPlantUse {
    pub fn is_edible(self) -> bool {
        matches!(self, Self::Food | Self::Culinary)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesignEligibility {
    Eligible,
    Conditional,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdibleHarvestQualification {
    NotApplicable,
    Qualified,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeasibilityReason {
    IdentityUnassessed,
    IdentityFailed,
    LegalStatusUnassessed,
    SpeciesProhibited,
    LightMismatch,
    FrostOrTemperatureMismatch,
    WaterMismatch,
    SoilOrDrainageMismatch,
    SpaceOrMatureSizeMismatch,
    LightUnassessed,
    FrostOrTemperatureUnassessed,
    WaterUnassessed,
    SoilOrDrainageUnassessed,
    SpaceOrMatureSizeUnassessed,
    EdibleHarvestRequiresEligibleDesign,
    SoilSafetyNotPassed,
    IrrigationWaterNotPassed,
    HarvestHygieneNotPassed,
    EdibleUseNotVerified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiteFitReviews {
    pub light: GateState,
    pub frost_or_temperature: GateState,
    pub water: GateState,
    pub soil_or_drainage: GateState,
    pub mature_size_and_space: GateState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdibleReviews {
    pub soil_safety: GateState,
    pub irrigation_water: GateState,
    pub harvest_hygiene: GateState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateReviews {
    pub botanical_identity: GateState,
    pub legal_status: LegalSpeciesStatus,
    pub site_fit: SiteFitReviews,
    /// PASS only when the edible species, part, and use have been verified.
    pub edible_use_verified: GateState,
    pub edible: EdibleReviews,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeasibilityReport {
    pub design_eligibility: DesignEligibility,
    pub edible_harvest: EdibleHarvestQualification,
    pub reasons: Vec<FeasibilityReason>,
}

fn add_fit_reason(
    state: GateState,
    mismatch: FeasibilityReason,
    unassessed: FeasibilityReason,
    reasons: &mut Vec<FeasibilityReason>,
    blocked: &mut bool,
    conditional: &mut bool,
) {
    match state {
        GateState::Pass => {}
        GateState::Fail => {
            *blocked = true;
            reasons.push(mismatch);
        }
        GateState::Unassessed => {
            *conditional = true;
            reasons.push(unassessed);
        }
    }
}

/// Evaluate a candidate for layout eligibility and, separately, edible harvest.
///
/// Unknown identity and unknown legal status block design eligibility.
/// Unknown environmental fit yields CONDITIONAL if there is no known mismatch.
/// Edible harvest is qualified only when every independent edible gate is PASS.
pub fn evaluate_candidate(
    intended_use: IntendedPlantUse,
    reviews: CandidateReviews,
) -> FeasibilityReport {
    let mut reasons = Vec::new();
    let mut blocked = false;
    let mut conditional = false;

    match reviews.botanical_identity {
        GateState::Pass => {}
        GateState::Fail => {
            blocked = true;
            reasons.push(FeasibilityReason::IdentityFailed);
        }
        GateState::Unassessed => {
            blocked = true;
            reasons.push(FeasibilityReason::IdentityUnassessed);
        }
    }

    match reviews.legal_status {
        LegalSpeciesStatus::VerifiedPermitted => {}
        LegalSpeciesStatus::Prohibited => {
            blocked = true;
            reasons.push(FeasibilityReason::SpeciesProhibited);
        }
        LegalSpeciesStatus::Unassessed => {
            blocked = true;
            reasons.push(FeasibilityReason::LegalStatusUnassessed);
        }
    }

    let fit = reviews.site_fit;
    add_fit_reason(
        fit.light,
        FeasibilityReason::LightMismatch,
        FeasibilityReason::LightUnassessed,
        &mut reasons,
        &mut blocked,
        &mut conditional,
    );
    add_fit_reason(
        fit.frost_or_temperature,
        FeasibilityReason::FrostOrTemperatureMismatch,
        FeasibilityReason::FrostOrTemperatureUnassessed,
        &mut reasons,
        &mut blocked,
        &mut conditional,
    );
    add_fit_reason(
        fit.water,
        FeasibilityReason::WaterMismatch,
        FeasibilityReason::WaterUnassessed,
        &mut reasons,
        &mut blocked,
        &mut conditional,
    );
    add_fit_reason(
        fit.soil_or_drainage,
        FeasibilityReason::SoilOrDrainageMismatch,
        FeasibilityReason::SoilOrDrainageUnassessed,
        &mut reasons,
        &mut blocked,
        &mut conditional,
    );
    add_fit_reason(
        fit.mature_size_and_space,
        FeasibilityReason::SpaceOrMatureSizeMismatch,
        FeasibilityReason::SpaceOrMatureSizeUnassessed,
        &mut reasons,
        &mut blocked,
        &mut conditional,
    );

    let design_eligibility = if blocked {
        DesignEligibility::Blocked
    } else if conditional {
        DesignEligibility::Conditional
    } else {
        DesignEligibility::Eligible
    };

    let edible_harvest = if !intended_use.is_edible() {
        EdibleHarvestQualification::NotApplicable
    } else {
        let mut edible_blocked = false;
        if reviews.edible_use_verified != GateState::Pass {
            edible_blocked = true;
            reasons.push(FeasibilityReason::EdibleUseNotVerified);
        }
        if design_eligibility != DesignEligibility::Eligible {
            edible_blocked = true;
            reasons.push(FeasibilityReason::EdibleHarvestRequiresEligibleDesign);
        }
        if reviews.edible.soil_safety != GateState::Pass {
            edible_blocked = true;
            reasons.push(FeasibilityReason::SoilSafetyNotPassed);
        }
        if reviews.edible.irrigation_water != GateState::Pass {
            edible_blocked = true;
            reasons.push(FeasibilityReason::IrrigationWaterNotPassed);
        }
        if reviews.edible.harvest_hygiene != GateState::Pass {
            edible_blocked = true;
            reasons.push(FeasibilityReason::HarvestHygieneNotPassed);
        }

        if edible_blocked {
            EdibleHarvestQualification::Blocked
        } else {
            EdibleHarvestQualification::Qualified
        }
    };

    FeasibilityReport {
        design_eligibility,
        edible_harvest,
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fully_passed() -> CandidateReviews {
        CandidateReviews {
            botanical_identity: GateState::Pass,
            legal_status: LegalSpeciesStatus::VerifiedPermitted,
            site_fit: SiteFitReviews {
                light: GateState::Pass,
                frost_or_temperature: GateState::Pass,
                water: GateState::Pass,
                soil_or_drainage: GateState::Pass,
                mature_size_and_space: GateState::Pass,
            },
            edible_use_verified: GateState::Pass,
            edible: EdibleReviews {
                soil_safety: GateState::Pass,
                irrigation_water: GateState::Pass,
                harvest_hygiene: GateState::Pass,
            },
        }
    }

    #[test]
    fn fully_qualified_food_candidate_passes_both_decisions() {
        let report = evaluate_candidate(IntendedPlantUse::Food, fully_passed());
        assert_eq!(report.design_eligibility, DesignEligibility::Eligible);
        assert_eq!(report.edible_harvest, EdibleHarvestQualification::Qualified);
        assert!(report.reasons.is_empty());
    }

    #[test]
    fn unknown_botanical_identity_blocks_design() {
        let mut input = fully_passed();
        input.botanical_identity = GateState::Unassessed;
        let report = evaluate_candidate(IntendedPlantUse::Ornamental, input);
        assert_eq!(report.design_eligibility, DesignEligibility::Blocked);
        assert!(report
            .reasons
            .contains(&FeasibilityReason::IdentityUnassessed));
        assert_eq!(
            report.edible_harvest,
            EdibleHarvestQualification::NotApplicable
        );
    }

    #[test]
    fn unknown_legal_status_blocks_design() {
        let mut input = fully_passed();
        input.legal_status = LegalSpeciesStatus::Unassessed;
        let report = evaluate_candidate(IntendedPlantUse::Food, input);
        assert_eq!(report.design_eligibility, DesignEligibility::Blocked);
        assert!(report
            .reasons
            .contains(&FeasibilityReason::LegalStatusUnassessed));
    }

    #[test]
    fn prohibited_species_blocks_design() {
        let mut input = fully_passed();
        input.legal_status = LegalSpeciesStatus::Prohibited;
        let report = evaluate_candidate(IntendedPlantUse::Ornamental, input);
        assert_eq!(report.design_eligibility, DesignEligibility::Blocked);
        assert!(report
            .reasons
            .contains(&FeasibilityReason::SpeciesProhibited));
    }

    #[test]
    fn unknown_site_fit_is_conditional_not_eligible() {
        let mut input = fully_passed();
        input.site_fit.water = GateState::Unassessed;
        let report = evaluate_candidate(IntendedPlantUse::Ornamental, input);
        assert_eq!(report.design_eligibility, DesignEligibility::Conditional);
        assert!(report.reasons.contains(&FeasibilityReason::WaterUnassessed));
    }

    #[test]
    fn any_known_site_mismatch_blocks_design() {
        let mut input = fully_passed();
        input.site_fit.frost_or_temperature = GateState::Fail;
        let report = evaluate_candidate(IntendedPlantUse::Ornamental, input);
        assert_eq!(report.design_eligibility, DesignEligibility::Blocked);
        assert!(report
            .reasons
            .contains(&FeasibilityReason::FrostOrTemperatureMismatch));
    }

    #[test]
    fn edible_harvest_remains_blocked_when_soil_is_unassessed() {
        let mut input = fully_passed();
        input.edible.soil_safety = GateState::Unassessed;
        let report = evaluate_candidate(IntendedPlantUse::Food, input);
        assert_eq!(report.design_eligibility, DesignEligibility::Eligible);
        assert_eq!(report.edible_harvest, EdibleHarvestQualification::Blocked);
        assert!(report
            .reasons
            .contains(&FeasibilityReason::SoilSafetyNotPassed));
    }

    #[test]
    fn edible_harvest_remains_blocked_when_water_is_unassessed() {
        let mut input = fully_passed();
        input.edible.irrigation_water = GateState::Unassessed;
        let report = evaluate_candidate(IntendedPlantUse::Culinary, input);
        assert_eq!(report.edible_harvest, EdibleHarvestQualification::Blocked);
        assert!(report
            .reasons
            .contains(&FeasibilityReason::IrrigationWaterNotPassed));
    }

    #[test]
    fn edible_harvest_remains_blocked_when_edible_use_or_part_is_unverified() {
        let mut input = fully_passed();
        input.edible_use_verified = GateState::Unassessed;
        let report = evaluate_candidate(IntendedPlantUse::Food, input);
        assert_eq!(report.design_eligibility, DesignEligibility::Eligible);
        assert_eq!(report.edible_harvest, EdibleHarvestQualification::Blocked);
        assert!(report
            .reasons
            .contains(&FeasibilityReason::EdibleUseNotVerified));
    }

    #[test]
    fn non_edible_use_does_not_claim_harvest_qualification() {
        let report = evaluate_candidate(IntendedPlantUse::BotanicalStudy, fully_passed());
        assert_eq!(
            report.edible_harvest,
            EdibleHarvestQualification::NotApplicable
        );
    }
}
