use living_garden_core::{
    evaluate_polygonal_layout, GateState, MetricPoint, PolygonComponent, PolygonFeature,
    PolygonGeometryError, PolygonIssue, PolygonLayoutInput, PolygonRing, PolygonSpatialState,
    PolygonalSite,
};
use serde::Deserialize;

const FIXTURES: &str = include_str!("../fixtures/polygon_cases.v1.json");
const RANDOM_FIXTURES: &str = include_str!("../fixtures/polygon_random_cases.v1.json");

#[derive(Debug, Deserialize)]
struct Corpus {
    schema_version: String,
    #[serde(default)]
    case_count: Option<usize>,
    cases: Vec<FixtureCase>,
}

#[derive(Debug, Deserialize)]
struct FixtureCase {
    id: String,
    coordinate_frame_id: String,
    site: Vec<FixtureComponent>,
    boundary_survey_review: String,
    obstacle_inventory_review: String,
    features: Vec<FixtureFeature>,
    keep_outs: Vec<FixtureFeature>,
    expected_state: Option<String>,
    #[serde(default)]
    expected_issues: Vec<FixtureIssue>,
    expected_error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FixtureComponent {
    exterior: Vec<[f64; 2]>,
    #[serde(default)]
    holes: Vec<Vec<[f64; 2]>>,
}

#[derive(Debug, Deserialize)]
struct FixtureFeature {
    id: String,
    envelope: Vec<[f64; 2]>,
}

#[derive(Debug, Deserialize)]
struct FixtureIssue {
    kind: String,
    feature_id: Option<String>,
    first_feature_id: Option<String>,
    second_feature_id: Option<String>,
    keep_out_id: Option<String>,
}

fn point_ring(points: Vec<[f64; 2]>) -> PolygonRing {
    PolygonRing {
        vertices: points
            .into_iter()
            .map(|point| MetricPoint {
                x_m: point[0],
                y_m: point[1],
            })
            .collect(),
    }
}

fn component(raw: FixtureComponent) -> PolygonComponent {
    PolygonComponent {
        exterior: point_ring(raw.exterior),
        holes: raw.holes.into_iter().map(point_ring).collect(),
    }
}

fn feature(raw: FixtureFeature) -> PolygonFeature {
    PolygonFeature {
        id: raw.id,
        envelope: point_ring(raw.envelope),
    }
}

fn gate(raw: &str) -> GateState {
    match raw {
        "pass" => GateState::Pass,
        "fail" => GateState::Fail,
        "unassessed" => GateState::Unassessed,
        other => panic!("unsupported gate state {other}"),
    }
}

fn expected_state(raw: &str) -> PolygonSpatialState {
    match raw {
        "clear" => PolygonSpatialState::Clear,
        "blocked" => PolygonSpatialState::Blocked,
        "unassessed" => PolygonSpatialState::Unassessed,
        other => panic!("unsupported spatial state {other}"),
    }
}

fn expected_issues(raw: Vec<FixtureIssue>) -> Vec<PolygonIssue> {
    raw.into_iter()
        .map(|issue| match issue.kind.as_str() {
            "feature_outside_site" => PolygonIssue::FeatureOutsideSite {
                feature_id: issue.feature_id.expect("feature id required"),
            },
            "feature_overlap" => PolygonIssue::FeatureOverlap {
                first_feature_id: issue.first_feature_id.expect("first id required"),
                second_feature_id: issue.second_feature_id.expect("second id required"),
            },
            "keep_out_intrusion" => PolygonIssue::KeepOutIntrusion {
                feature_id: issue.feature_id.expect("feature id required"),
                keep_out_id: issue.keep_out_id.expect("keep-out id required"),
            },
            other => panic!("unsupported issue type {other}"),
        })
        .collect()
}

fn layout(
    case: FixtureCase,
) -> (
    String,
    PolygonLayoutInput,
    Option<String>,
    Option<PolygonSpatialState>,
    Vec<PolygonIssue>,
) {
    let id = case.id;
    let input = PolygonLayoutInput {
        coordinate_frame_id: case.coordinate_frame_id,
        site: PolygonalSite {
            components: case.site.into_iter().map(component).collect(),
        },
        boundary_survey_review: gate(&case.boundary_survey_review),
        obstacle_inventory_review: gate(&case.obstacle_inventory_review),
        features: case.features.into_iter().map(feature).collect(),
        keep_outs: case.keep_outs.into_iter().map(feature).collect(),
    };
    let state = case.expected_state.as_deref().map(expected_state);
    let issues = expected_issues(case.expected_issues);
    (id, input, case.expected_error, state, issues)
}

#[test]
fn static_polygon_corpus_matches_rust_kernel_or_expected_validation_errors() {
    let corpus: Corpus = serde_json::from_str(FIXTURES).expect("valid polygon fixture JSON");
    assert_eq!(corpus.schema_version, "1.0.0");
    assert_eq!(corpus.cases.len(), 17);

    for case in corpus.cases {
        let (id, input, expected_error, expected_state, expected_issues) = layout(case);
        match evaluate_polygonal_layout(&input) {
            Ok(actual) => {
                assert!(expected_error.is_none(), "fixture {id} should have errored");
                assert_eq!(
                    actual.state,
                    expected_state.expect("expected state"),
                    "fixture {id}"
                );
                assert_eq!(actual.issues, expected_issues, "fixture {id} issues");
            }
            Err(error) => {
                assert_eq!(
                    format!("{error:?}"),
                    expected_error.expect("expected error"),
                    "fixture {id} error"
                );
            }
        }
    }
}

#[test]
fn seeded_random_polygon_corpus_matches_rust_kernel() {
    let corpus: Corpus =
        serde_json::from_str(RANDOM_FIXTURES).expect("valid randomized polygon fixture JSON");
    assert_eq!(corpus.schema_version, "1.0.0");
    assert_eq!(corpus.case_count, Some(256));
    assert_eq!(corpus.cases.len(), 256);

    for case in corpus.cases {
        let (id, input, expected_error, expected_state, expected_issues) = layout(case);
        assert!(
            expected_error.is_none(),
            "random fixture {id} must be valid input"
        );
        let actual = evaluate_polygonal_layout(&input)
            .unwrap_or_else(|error| panic!("random polygon fixture {id}: {error:?}"));
        assert_eq!(
            actual.state,
            expected_state.expect("random fixture expected state"),
            "random polygon fixture {id}"
        );
        assert_eq!(
            actual.issues, expected_issues,
            "random polygon fixture {id} issues"
        );
    }
}
