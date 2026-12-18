use living_garden_core::{
    evaluate_spatial_layout, GateState, SiteBounds, SpatialFootprint, SpatialIssue,
    SpatialLayoutInput, SpatialState,
};
use serde::Deserialize;

const FIXTURES: &str = include_str!("../fixtures/spatial_cases.v1.json");
const RANDOM_FIXTURES: &str = include_str!("../fixtures/spatial_random_cases.v1.json");

#[derive(Debug, Deserialize)]
struct Corpus {
    schema_version: String,
    cases: Vec<FixtureCase>,
}

#[derive(Debug, Deserialize)]
struct FixtureCase {
    id: String,
    coordinate_frame_id: String,
    site_bounds: FixtureBounds,
    site_boundary_clearance_m: f64,
    boundary_survey_review: String,
    obstacle_inventory_review: String,
    features: Vec<FixtureFeature>,
    expected_state: String,
    expected_issues: Vec<FixtureIssue>,
}

#[derive(Debug, Deserialize)]
struct FixtureBounds {
    min_x_m: f64,
    min_y_m: f64,
    max_x_m: f64,
    max_y_m: f64,
}

#[derive(Debug, Deserialize)]
struct FixtureFeature {
    id: String,
    center_x_m: f64,
    center_y_m: f64,
    width_m: f64,
    depth_m: f64,
    heading_radians: f64,
    edge_clearance_m: f64,
}

#[derive(Debug, Deserialize)]
struct FixtureIssue {
    kind: String,
    feature_id: Option<String>,
    first_feature_id: Option<String>,
    second_feature_id: Option<String>,
}

fn gate(value: &str) -> GateState {
    match value {
        "pass" => GateState::Pass,
        "fail" => GateState::Fail,
        "unassessed" => GateState::Unassessed,
        other => panic!("unsupported gate state: {other}"),
    }
}

fn state(value: &str) -> SpatialState {
    match value {
        "clear" => SpatialState::Clear,
        "blocked" => SpatialState::Blocked,
        "unassessed" => SpatialState::Unassessed,
        other => panic!("unsupported expected state: {other}"),
    }
}

fn issues(fixtures: Vec<FixtureIssue>) -> Vec<SpatialIssue> {
    fixtures
        .into_iter()
        .map(|issue| match issue.kind.as_str() {
            "outside_site_clearance" => SpatialIssue::OutsideSiteClearance {
                feature_id: issue
                    .feature_id
                    .expect("outside-site issue requires feature_id"),
            },
            "insufficient_clearance" => SpatialIssue::InsufficientClearance {
                first_feature_id: issue
                    .first_feature_id
                    .expect("pair issue requires first_feature_id"),
                second_feature_id: issue
                    .second_feature_id
                    .expect("pair issue requires second_feature_id"),
            },
            other => panic!("unsupported fixture issue: {other}"),
        })
        .collect()
}

fn input(case: FixtureCase) -> (String, SpatialLayoutInput, SpatialState, Vec<SpatialIssue>) {
    let id = case.id;
    let layout = SpatialLayoutInput {
        coordinate_frame_id: case.coordinate_frame_id,
        site_bounds: SiteBounds {
            min_x_m: case.site_bounds.min_x_m,
            min_y_m: case.site_bounds.min_y_m,
            max_x_m: case.site_bounds.max_x_m,
            max_y_m: case.site_bounds.max_y_m,
        },
        site_boundary_clearance_m: case.site_boundary_clearance_m,
        boundary_survey_review: gate(&case.boundary_survey_review),
        obstacle_inventory_review: gate(&case.obstacle_inventory_review),
        features: case
            .features
            .into_iter()
            .map(|feature| SpatialFootprint {
                id: feature.id,
                center_x_m: feature.center_x_m,
                center_y_m: feature.center_y_m,
                width_m: feature.width_m,
                depth_m: feature.depth_m,
                heading_radians: feature.heading_radians,
                edge_clearance_m: feature.edge_clearance_m,
            })
            .collect(),
    };
    (
        id,
        layout,
        state(&case.expected_state),
        issues(case.expected_issues),
    )
}


#[test]
fn seeded_random_spatial_fixture_corpus_matches_rust_kernel() {
    let corpus: Corpus =
        serde_json::from_str(RANDOM_FIXTURES).expect("valid randomized fixture JSON");
    assert_eq!(corpus.schema_version, "1.0.0");
    assert_eq!(corpus.cases.len(), 256);

    for fixture in corpus.cases {
        let (id, layout, expected_state, expected_issues) = input(fixture);
        let actual = evaluate_spatial_layout(&layout)
            .unwrap_or_else(|error| panic!("random fixture {id} rejected unexpectedly: {error:?}"));
        assert_eq!(actual.state, expected_state, "random fixture {id} state");
        assert_eq!(actual.issues, expected_issues, "random fixture {id} issues");
    }
}

#[test]
fn frozen_spatial_fixture_corpus_matches_rust_kernel() {
    let corpus: Corpus = serde_json::from_str(FIXTURES).expect("valid fixture JSON");
    assert_eq!(corpus.schema_version, "1.0.0");
    assert!(!corpus.cases.is_empty());

    for fixture in corpus.cases {
        let (id, layout, expected_state, expected_issues) = input(fixture);
        let actual = evaluate_spatial_layout(&layout)
            .unwrap_or_else(|error| panic!("fixture {id} rejected unexpectedly: {error:?}"));
        assert_eq!(actual.state, expected_state, "fixture {id} state");
        assert_eq!(actual.issues, expected_issues, "fixture {id} issues");
    }
}
