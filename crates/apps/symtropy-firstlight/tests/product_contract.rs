// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later

use symtropy_crawler_core::{CrawlerProfile, RouteClass};
use symtropy_firstlight::{
    FirstlightSession, OpeningPhase, canonical_service_span, run_reference_sequence,
};
use symtropy_firstlight_bent_feeder::OperationOutcome;
use symtropy_firstlight_catastrophe::CatastrophePhase;
use symtropy_game_state::StableId;

#[test]
fn reference_sequence_crosses_product_boundaries() {
    let session = run_reference_sequence(42).expect("reference sequence");
    assert_eq!(session.world.phase, OpeningPhase::ContinuanceDeparture);
    assert_eq!(
        session.world.bent_feeder.outcome,
        Some(OperationOutcome::DurableRepair)
    );
    assert_eq!(
        session.world.catastrophe.phase,
        CatastrophePhase::AcuteBreaking
    );
    assert_eq!(
        session
            .world
            .crawler
            .qualify_route(&canonical_service_span(42))
            .class,
        RouteClass::Red
    );
    session.events.verify().expect("cross-system event chain");
}

#[test]
fn clv7_reference_values_close_and_remain_human_scale() {
    let profile = CrawlerProfile::clv7_wayhouse();
    profile.validate().expect("reference profile closes");
    assert_eq!(profile.length_mm, 34_800);
    assert_eq!(profile.reference_gross_mass_kg, 320_000);
    assert_eq!(profile.nominal_residents, 24);
    assert_eq!(profile.evacuation_positions, 48);
}

#[test]
fn identical_seed_produces_identical_serialized_world() {
    let first = run_reference_sequence(77).expect("first sequence");
    let second = run_reference_sequence(77).expect("second sequence");
    let first_json = serde_json::to_vec(&first.world).expect("serialize first world");
    let second_json = serde_json::to_vec(&second.world).expect("serialize second world");
    assert_eq!(first_json, second_json);
}

#[test]
fn bent_feeder_assessment_does_not_grant_resident_consent() {
    let session = FirstlightSession::canonical(42).expect("canonical Firstlight session");
    let protected_claim = StableId::derive("claim-feeder", 42, 2);

    let assessment = session.assess_bent_feeder();

    assert!(
        !assessment.evidence_claim_ids.contains(&protected_claim),
        "a ConsentRequired claim must not be disclosed without an explicit consent receipt"
    );
    assert!(
        !assessment
            .statement
            .contains("resident depends on continuity"),
        "the assessment must not reveal the protected resident claim"
    );
}

#[test]
fn emergency_assessment_does_not_convert_emergency_into_resident_consent() {
    let mut session = FirstlightSession::canonical(43).expect("canonical Firstlight session");
    session.world.phase = OpeningPhase::Breaking;
    let protected_claim = StableId::derive("claim-feeder", 43, 2);

    let assessment = session.assess_bent_feeder();

    assert!(
        !assessment.evidence_claim_ids.contains(&protected_claim),
        "life-safety emergency must not silently override ConsentRequired"
    );
    assert!(
        !assessment
            .statement
            .contains("resident depends on continuity"),
        "the emergency assessment must preserve the resident's disclosure boundary"
    );
}
