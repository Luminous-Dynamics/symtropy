use living_garden_core::{
    robust_pareto_frontier, AlternativeProfile, CandidateEligibility, ObjectiveDirection,
    ObjectiveInterval, ParetoExclusionReason,
};
use serde::Deserialize;

const FIXTURES: &str = include_str!("../fixtures/pareto_random_cases.v1.json");

#[derive(Debug, Deserialize)]
struct Corpus {
    schema_version: String,
    seed: u64,
    case_count: usize,
    cases: Vec<FixtureCase>,
}

#[derive(Debug, Deserialize)]
struct FixtureCase {
    id: String,
    candidates: Vec<FixtureCandidate>,
    expected: ExpectedResult,
}

#[derive(Debug, Deserialize)]
struct FixtureCandidate {
    candidate_id: String,
    eligibility: String,
    objectives: Vec<FixtureObjective>,
}

#[derive(Debug, Deserialize)]
struct FixtureObjective {
    name: String,
    unit: String,
    direction: String,
    lower_bound: f64,
    upper_bound: f64,
}

#[derive(Debug, Deserialize)]
struct ExpectedResult {
    frontier_ids: Vec<String>,
    dominated_ids: Vec<String>,
    excluded: Vec<ExpectedExclusion>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct ExpectedExclusion {
    candidate_id: String,
    reason: String,
}

fn candidate(raw: FixtureCandidate) -> AlternativeProfile {
    AlternativeProfile {
        candidate_id: raw.candidate_id,
        eligibility: match raw.eligibility.as_str() {
            "eligible" => CandidateEligibility::Eligible,
            "ineligible" => CandidateEligibility::Ineligible,
            "unassessed" => CandidateEligibility::Unassessed,
            other => panic!("unsupported eligibility state {other}"),
        },
        objectives: raw
            .objectives
            .into_iter()
            .map(|objective| ObjectiveInterval {
                name: objective.name,
                unit: objective.unit,
                direction: match objective.direction.as_str() {
                    "minimize" => ObjectiveDirection::Minimize,
                    "maximize" => ObjectiveDirection::Maximize,
                    other => panic!("unsupported objective direction {other}"),
                },
                lower_bound: objective.lower_bound,
                upper_bound: objective.upper_bound,
            })
            .collect(),
    }
}

#[test]
fn randomized_rust_pareto_frontier_matches_independent_python_reference() {
    let corpus: Corpus = serde_json::from_str(FIXTURES).expect("valid Pareto fixture JSON");
    assert_eq!(corpus.schema_version, "1.0.0");
    assert_eq!(corpus.seed, 20261218);
    assert_eq!(corpus.case_count, 512);
    assert_eq!(corpus.cases.len(), 512);

    for case in corpus.cases {
        let result = robust_pareto_frontier(
            &case.candidates.into_iter().map(candidate).collect::<Vec<_>>(),
        )
        .unwrap_or_else(|error| panic!("case {}: {error:?}", case.id));

        assert_eq!(result.frontier_ids, case.expected.frontier_ids, "{}", case.id);
        assert_eq!(result.dominated_ids, case.expected.dominated_ids, "{}", case.id);
        let actual_excluded: Vec<ExpectedExclusion> = result
            .excluded
            .into_iter()
            .map(|item| ExpectedExclusion {
                candidate_id: item.candidate_id,
                reason: match item.reason {
                    ParetoExclusionReason::HardConstraintFailed => "hard_constraint_failed",
                    ParetoExclusionReason::HardConstraintUnassessed => "hard_constraint_unassessed",
                }
                .to_owned(),
            })
            .collect();
        assert_eq!(actual_excluded, case.expected.excluded, "{}", case.id);
    }
}
