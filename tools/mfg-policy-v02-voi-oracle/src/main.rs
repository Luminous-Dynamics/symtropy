use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

const PROBLEM_SCHEMA_JSON: &str =
    include_str!("../../../schemas/manufacturing/mfg_policy_v02_voi_problem.schema.json");
const RECEIPT_SCHEMA_JSON: &str =
    include_str!("../../../schemas/manufacturing/mfg_policy_v02_voi_receipt.schema.json");

const PROBLEM_SCHEMA_ID: &str =
    "https://luminousdynamics.io/schemas/mfg-policy-v0.2-voi-problem";
const RECEIPT_SCHEMA_ID: &str =
    "https://luminousdynamics.io/schemas/mfg-policy-v0.2-voi-receipt";
const BENCHMARK_ID: &str = "MFG-POLICY-V02-CHALLENGE-001";
const PPM: i128 = 1_000_000;
const PPM_SQUARED: i128 = 1_000_000_000_000;
const PROBLEM_CLAIM_CEILING: &str = "Exact finite one-step EVSI/EVPI calculation over evaluator-supplied worlds, action utilities and observation likelihoods. It is not a learned sensing policy, physical measurement model validation, or factory performance claim.";
const RECEIPT_CLAIM_CEILING: &str = "Evaluator-only exact finite one-step EVSI/EVPI oracle. World identities and evaluator labels are not included in the receipt. Values are conditional on the supplied utility table and observation likelihoods.";

#[derive(Debug, Clone)]
struct World {
    id: String,
    probability_ppm: i128,
    utility_by_action: BTreeMap<String, i128>,
}

#[derive(Debug, Clone)]
struct Action {
    id: String,
}

#[derive(Debug, Clone)]
struct Outcome {
    id: String,
    likelihood_by_world: BTreeMap<String, i128>,
}

#[derive(Debug, Clone)]
struct Query {
    id: String,
    cost_units: i128,
    latency_ms: u64,
    outcomes: Vec<Outcome>,
}

#[derive(Debug, Clone)]
struct Problem {
    problem_id: String,
    utility_unit: String,
    decision_deadline_ms: u64,
    actions: Vec<Action>,
    worlds: Vec<World>,
    queries: Vec<Query>,
}

#[derive(Debug, Clone, Serialize)]
struct OutcomeReceipt {
    outcome_id: String,
    probability_mass_numerator: String,
    probability_mass_denominator: u64,
    selected_action: String,
}

#[derive(Debug, Clone, Serialize)]
struct QueryReceipt {
    rank: usize,
    query_id: String,
    cost_units: String,
    latency_ms: u64,
    status: String,
    gross_evsi_numerator: String,
    net_evsi_numerator: String,
    evsi_denominator: u64,
    outcomes: Vec<OutcomeReceipt>,
}

#[derive(Debug, Clone, Serialize)]
struct Receipt {
    schema_id: &'static str,
    benchmark_id: &'static str,
    problem_id: String,
    problem_digest: String,
    utility_unit: String,
    prior_best_action: String,
    prior_expected_utility_numerator: String,
    prior_expected_utility_denominator: u64,
    perfect_information_gain_numerator: String,
    perfect_information_gain_denominator: u64,
    queries: Vec<QueryReceipt>,
    claim_ceiling: &'static str,
}

#[derive(Debug, Clone)]
struct RankedQuery {
    receipt: QueryReceipt,
    net_evsi_numerator: i128,
    eligible: bool,
}

fn fail(message: impl Into<String>) -> String {
    message.into()
}

fn required_string<'a>(value: &'a Value, key: &str, context: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|item| !item.trim().is_empty())
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn required_u64(value: &Value, key: &str, context: &str) -> Result<u64, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn required_i64(value: &Value, key: &str, context: &str) -> Result<i64, String> {
    value
        .get(key)
        .and_then(Value::as_i64)
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn required_array<'a>(
    value: &'a Value,
    key: &str,
    context: &str,
) -> Result<&'a Vec<Value>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| fail(format!("{context}_{key}_missing_or_invalid")))
}

fn validate_schema(instance: &Value, schema_text: &str, label: &str) -> Result<(), String> {
    let schema: Value = serde_json::from_str(schema_text)
        .map_err(|error| fail(format!("{label}_schema_json:{error}")))?;
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .map_err(|error| fail(format!("{label}_schema_compile:{error}")))?;
    validator
        .validate(instance)
        .map_err(|error| fail(format!("{label}_schema_validation:{error}")))
}

fn digest_value(value: &Value) -> Result<String, String> {
    let bytes = serde_json::to_vec(value)
        .map_err(|error| fail(format!("voi_problem_serialize:{error}")))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn unique_string_set(
    items: &[(String, String)],
    duplicate_code: &str,
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (value, _) in items {
        if !seen.insert(value.clone()) {
            return Err(fail(duplicate_code));
        }
    }
    Ok(())
}

fn parse_problem(input: &Value) -> Result<Problem, String> {
    validate_schema(input, PROBLEM_SCHEMA_JSON, "voi_problem")?;
    if required_string(input, "schema_id", "voi_problem")? != PROBLEM_SCHEMA_ID
        || required_string(input, "benchmark_id", "voi_problem")? != BENCHMARK_ID
        || required_string(input, "information_plane", "voi_problem")? != "EVALUATOR_ONLY"
        || required_u64(input, "probability_scale_ppm", "voi_problem")? != PPM as u64
        || required_string(input, "claim_ceiling", "voi_problem")? != PROBLEM_CLAIM_CEILING
    {
        return Err(fail("voi_problem_identity_or_claim_ceiling_mismatch"));
    }

    let problem_id = required_string(input, "problem_id", "voi_problem")?.to_string();
    let utility_unit = required_string(input, "utility_unit", "voi_problem")?.to_string();
    let decision_deadline_ms = required_u64(input, "decision_deadline_ms", "voi_problem")?;

    let actions = required_array(input, "actions", "voi_problem")?
        .iter()
        .map(|item| {
            item.as_str()
                .filter(|value| !value.trim().is_empty())
                .map(|id| Action { id: id.to_string() })
                .ok_or_else(|| fail("action_id_invalid"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if actions.is_empty() {
        return Err(fail("actions_empty"));
    }
    unique_string_set(
        &actions
            .iter()
            .map(|action| (action.id.clone(), String::new()))
            .collect::<Vec<_>>(),
        "action_id_duplicate",
    )?;
    let action_ids = actions
        .iter()
        .map(|action| action.id.clone())
        .collect::<BTreeSet<_>>();

    let mut worlds = Vec::new();
    let mut world_ids = BTreeSet::new();
    let mut total_probability = 0_i128;
    for item in required_array(input, "worlds", "voi_problem")? {
        let id = required_string(item, "world_id", "world")?.to_string();
        if !world_ids.insert(id.clone()) {
            return Err(fail("world_id_duplicate"));
        }
        let probability_ppm = required_u64(item, "probability_ppm", "world")? as i128;
        total_probability += probability_ppm;
        let utility_object = item
            .get("utility_by_action")
            .and_then(Value::as_object)
            .ok_or_else(|| fail("world_utility_by_action_missing"))?;
        let supplied_actions = utility_object.keys().cloned().collect::<BTreeSet<_>>();
        if supplied_actions != action_ids {
            return Err(fail("world_action_utility_set_mismatch"));
        }
        let mut utility_by_action = BTreeMap::new();
        for action in &actions {
            let utility = required_i64(
                utility_object
                    .get(&action.id)
                    .ok_or_else(|| fail("world_action_utility_missing"))?,
                "value",
                "world_action_utility",
            )?;
            utility_by_action.insert(action.id.clone(), utility as i128);
        }
        worlds.push(World {
            id,
            probability_ppm,
            utility_by_action,
        });
    }
    if total_probability != PPM {
        return Err(fail("world_probabilities_must_sum_to_one_million_ppm"));
    }
    let world_id_set = world_ids;

    let mut queries = Vec::new();
    let mut query_ids = BTreeSet::new();
    for item in required_array(input, "queries", "voi_problem")? {
        let query_id = required_string(item, "query_id", "query")?.to_string();
        if !query_ids.insert(query_id.clone()) {
            return Err(fail("query_id_duplicate"));
        }
        let cost_units = required_u64(item, "cost_units", "query")? as i128;
        let latency_ms = required_u64(item, "latency_ms", "query")?;
        let mut outcomes = Vec::new();
        let mut outcome_ids = BTreeSet::new();
        let mut likelihood_sum_by_world: BTreeMap<String, i128> = world_id_set
            .iter()
            .map(|id| (id.clone(), 0))
            .collect();

        for outcome in required_array(item, "outcomes", "query")? {
            let outcome_id = required_string(outcome, "outcome_id", "outcome")?.to_string();
            if !outcome_ids.insert(outcome_id.clone()) {
                return Err(fail("query_outcome_id_duplicate"));
            }
            let likelihood_object = outcome
                .get("likelihood_ppm_by_world")
                .and_then(Value::as_object)
                .ok_or_else(|| fail("outcome_likelihoods_missing"))?;
            let supplied_worlds = likelihood_object.keys().cloned().collect::<BTreeSet<_>>();
            if supplied_worlds != world_id_set {
                return Err(fail("outcome_world_likelihood_set_mismatch"));
            }
            let mut likelihood_by_world = BTreeMap::new();
            for world_id in &world_id_set {
                let likelihood = required_u64(
                    likelihood_object
                        .get(world_id)
                        .ok_or_else(|| fail("world_likelihood_missing"))?,
                    "value",
                    "world_likelihood",
                )? as i128;
                *likelihood_sum_by_world
                    .get_mut(world_id)
                    .ok_or_else(|| fail("likelihood_accumulator_world_missing"))? += likelihood;
                likelihood_by_world.insert(world_id.clone(), likelihood);
            }
            outcomes.push(Outcome {
                id: outcome_id,
                likelihood_by_world,
            });
        }

        if likelihood_sum_by_world.values().any(|sum| *sum != PPM) {
            return Err(fail("query_outcome_likelihoods_must_sum_to_one_million_per_world"));
        }
        queries.push(Query {
            id: query_id,
            cost_units,
            latency_ms,
            outcomes,
        });
    }

    if queries.is_empty() {
        return Err(fail("queries_empty"));
    }

    Ok(Problem {
        problem_id,
        utility_unit,
        decision_deadline_ms,
        actions,
        worlds,
        queries,
    })
}

fn best_action_for_numerators(
    action_values: &BTreeMap<String, i128>,
) -> Result<(String, i128), String> {
    action_values
        .iter()
        .max_by(|left, right| {
            left.1
                .cmp(right.1)
                .then_with(|| right.0.cmp(left.0))
        })
        .map(|(action, value)| (action.clone(), *value))
        .ok_or_else(|| fail("action_value_table_empty"))
}

fn evaluate_query(
    problem: &Problem,
    query: &Query,
    prior_best_action: &str,
    prior_best_numerator: i128,
) -> Result<RankedQuery, String> {
    let mut expected_after_query_numerator = 0_i128;
    let mut outcome_receipts = Vec::new();
    let mut total_outcome_mass = 0_i128;

    for outcome in &query.outcomes {
        let mut probability_mass = 0_i128;
        let mut action_values = BTreeMap::<String, i128>::new();
        for action in &problem.actions {
            action_values.insert(action.id.clone(), 0);
        }

        for world in &problem.worlds {
            let likelihood = outcome
                .likelihood_by_world
                .get(&world.id)
                .copied()
                .ok_or_else(|| fail("query_world_likelihood_missing"))?;
            let world_mass = world.probability_ppm * likelihood;
            probability_mass += world_mass;
            for action in &problem.actions {
                let utility = world
                    .utility_by_action
                    .get(&action.id)
                    .copied()
                    .ok_or_else(|| fail("world_action_utility_missing"))?;
                let current = action_values
                    .get_mut(&action.id)
                    .ok_or_else(|| fail("action_value_accumulator_missing"))?;
                *current += world_mass * utility;
            }
        }

        total_outcome_mass += probability_mass;
        let (selected_action, best_conditional_numerator) =
            best_action_for_numerators(&action_values)?;
        expected_after_query_numerator += best_conditional_numerator;
        outcome_receipts.push(OutcomeReceipt {
            outcome_id: outcome.id.clone(),
            probability_mass_numerator: probability_mass.to_string(),
            probability_mass_denominator: PPM_SQUARED as u64,
            selected_action,
        });
    }

    if total_outcome_mass != PPM_SQUARED {
        return Err(fail("query_outcome_probability_mass_mismatch"));
    }

    // Both values use denominator PPM^2: the prior value is multiplied by PPM.
    let prior_value_at_query_scale = prior_best_numerator * PPM;
    let gross_evsi_numerator = expected_after_query_numerator - prior_value_at_query_scale;
    if gross_evsi_numerator < 0 {
        return Err(fail("exact_evsi_cannot_be_negative"));
    }

    let perfect_information_numerator = problem
        .worlds
        .iter()
        .map(|world| {
            let best = world
                .utility_by_action
                .values()
                .copied()
                .max()
                .unwrap_or(0);
            world.probability_ppm * best
        })
        .sum::<i128>();
    let perfect_information_gain = perfect_information_numerator - prior_best_numerator;
    if perfect_information_gain < 0 {
        return Err(fail("perfect_information_gain_cannot_be_negative"));
    }
    if gross_evsi_numerator > perfect_information_gain * PPM {
        return Err(fail("sample_information_exceeds_perfect_information_bound"));
    }

    let net_evsi_numerator = gross_evsi_numerator - query.cost_units * PPM_SQUARED;
    let status = if query.latency_ms > problem.decision_deadline_ms {
        "LATENCY_EXCEEDED"
    } else if net_evsi_numerator > 0 {
        "POSITIVE_VOI"
    } else {
        "NON_POSITIVE_VOI"
    };
    let eligible = status == "POSITIVE_VOI";

    let _ = prior_best_action;
    Ok(RankedQuery {
        receipt: QueryReceipt {
            rank: 0,
            query_id: query.id.clone(),
            cost_units: query.cost_units.to_string(),
            latency_ms: query.latency_ms,
            status: status.to_string(),
            gross_evsi_numerator: gross_evsi_numerator.to_string(),
            net_evsi_numerator: net_evsi_numerator.to_string(),
            evsi_denominator: PPM_SQUARED as u64,
            outcomes: outcome_receipts,
        },
        net_evsi_numerator,
        eligible,
    })
}

fn evaluate_problem(problem_value: &Value) -> Result<Receipt, String> {
    let problem = parse_problem(problem_value)?;
    let prior_action_values = problem
        .actions
        .iter()
        .map(|action| {
            let expected_utility = problem
                .worlds
                .iter()
                .map(|world| {
                    world.probability_ppm
                        * world
                            .utility_by_action
                            .get(&action.id)
                            .copied()
                            .unwrap_or(0)
                })
                .sum::<i128>();
            (action.id.clone(), expected_utility)
        })
        .collect::<BTreeMap<_, _>>();
    let (prior_best_action, prior_best_numerator) =
        best_action_for_numerators(&prior_action_values)?;

    let perfect_information_numerator = problem
        .worlds
        .iter()
        .map(|world| {
            world.probability_ppm
                * world
                    .utility_by_action
                    .values()
                    .copied()
                    .max()
                    .unwrap_or(0)
        })
        .sum::<i128>();
    let perfect_information_gain = perfect_information_numerator - prior_best_numerator;
    if perfect_information_gain < 0 {
        return Err(fail("perfect_information_gain_cannot_be_negative"));
    }

    let mut ranked_queries = problem
        .queries
        .iter()
        .map(|query| evaluate_query(&problem, query, &prior_best_action, prior_best_numerator))
        .collect::<Result<Vec<_>, _>>()?;
    ranked_queries.sort_by(|left, right| {
        right
            .eligible
            .cmp(&left.eligible)
            .then_with(|| right.net_evsi_numerator.cmp(&left.net_evsi_numerator))
            .then_with(|| left.receipt.query_id.cmp(&right.receipt.query_id))
    });

    let problem_digest = digest_value(problem_value)?;
    let mut queries = ranked_queries
        .into_iter()
        .enumerate()
        .map(|(index, mut query)| {
            query.receipt.rank = index + 1;
            query.receipt
        })
        .collect::<Vec<_>>();

    // Keep the public result deterministic, including zero-VOI and over-deadline queries.
    queries.sort_by(|left, right| left.rank.cmp(&right.rank));

    Ok(Receipt {
        schema_id: RECEIPT_SCHEMA_ID,
        benchmark_id: BENCHMARK_ID,
        problem_id: problem.problem_id,
        problem_digest,
        utility_unit: problem.utility_unit,
        prior_best_action,
        prior_expected_utility_numerator: prior_best_numerator.to_string(),
        prior_expected_utility_denominator: PPM as u64,
        perfect_information_gain_numerator: perfect_information_gain.to_string(),
        perfect_information_gain_denominator: PPM as u64,
        queries,
        claim_ceiling: RECEIPT_CLAIM_CEILING,
    })
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        return Err("usage: mfg-policy-v02-voi-oracle <evaluator-only-voi-problem.json>".into());
    }
    let bytes = std::fs::read(&args[1]).map_err(|error| fail(format!("voi_problem_read:{error}")))?;
    let problem: Value =
        serde_json::from_slice(&bytes).map_err(|error| fail(format!("voi_problem_json:{error}")))?;
    let receipt = evaluate_problem(&problem)?;
    let output = serde_json::to_value(&receipt)
        .map_err(|error| fail(format!("voi_receipt_serialize:{error}")))?;
    validate_schema(&output, RECEIPT_SCHEMA_JSON, "voi_receipt")?;
    println!(
        "{}",
        serde_json::to_string_pretty(&output)
            .map_err(|error| fail(format!("voi_receipt_json:{error}")))?
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn problem() -> Value {
        json!({
            "schema_id": PROBLEM_SCHEMA_ID,
            "benchmark_id": BENCHMARK_ID,
            "problem_id": "INSPECTION-CHOICE-01",
            "information_plane": "EVALUATOR_ONLY",
            "probability_scale_ppm": 1000000,
            "utility_unit": "micro-value-unit",
            "decision_deadline_ms": 50,
            "actions": ["A", "B"],
            "worlds": [
                {"world_id": "WORLD-A", "probability_ppm": 500000,
                 "utility_by_action": {"A": 10, "B": -5}},
                {"world_id": "WORLD-B", "probability_ppm": 500000,
                 "utility_by_action": {"A": -5, "B": 10}}
            ],
            "queries": [
                {
                    "query_id": "PERFECT-INSPECTION",
                    "cost_units": 1,
                    "latency_ms": 10,
                    "outcomes": [
                        {"outcome_id": "PASS", "likelihood_ppm_by_world": {"WORLD-A": 1000000, "WORLD-B": 0}},
                        {"outcome_id": "FAIL", "likelihood_ppm_by_world": {"WORLD-A": 0, "WORLD-B": 1000000}}
                    ]
                },
                {
                    "query_id": "NO-INFORMATION",
                    "cost_units": 0,
                    "latency_ms": 5,
                    "outcomes": [
                        {"outcome_id": "SAME", "likelihood_ppm_by_world": {"WORLD-A": 1000000, "WORLD-B": 1000000}}
                    ]
                },
                {
                    "query_id": "NOISY-INSPECTION",
                    "cost_units": 0,
                    "latency_ms": 20,
                    "outcomes": [
                        {"outcome_id": "POSITIVE", "likelihood_ppm_by_world": {"WORLD-A": 800000, "WORLD-B": 200000}},
                        {"outcome_id": "NEGATIVE", "likelihood_ppm_by_world": {"WORLD-A": 200000, "WORLD-B": 800000}}
                    ]
                }
            ],
            "claim_ceiling": PROBLEM_CLAIM_CEILING
        })
    }

    #[test]
    fn exact_perfect_information_query_matches_evpi_and_subtracts_cost() {
        let receipt = evaluate_problem(&problem()).unwrap();
        assert_eq!(receipt.prior_best_action, "A");
        assert_eq!(receipt.prior_expected_utility_numerator, "2500000");
        assert_eq!(receipt.perfect_information_gain_numerator, "7500000");
        let perfect = receipt
            .queries
            .iter()
            .find(|query| query.query_id == "PERFECT-INSPECTION")
            .unwrap();
        assert_eq!(perfect.status, "POSITIVE_VOI");
        assert_eq!(perfect.gross_evsi_numerator, "7500000000000");
        assert_eq!(perfect.net_evsi_numerator, "6500000000000");
    }

    #[test]
    fn uninformative_query_has_zero_gross_evsi() {
        let receipt = evaluate_problem(&problem()).unwrap();
        let query = receipt
            .queries
            .iter()
            .find(|query| query.query_id == "NO-INFORMATION")
            .unwrap();
        assert_eq!(query.gross_evsi_numerator, "0");
        assert_eq!(query.status, "NON_POSITIVE_VOI");
    }

    #[test]
    fn noisy_observation_is_bounded_by_perfect_information() {
        let receipt = evaluate_problem(&problem()).unwrap();
        let noisy = receipt
            .queries
            .iter()
            .find(|query| query.query_id == "NOISY-INSPECTION")
            .unwrap();
        assert_eq!(noisy.gross_evsi_numerator, "4500000000000");
        assert!(noisy.gross_evsi_numerator.parse::<i128>().unwrap()
            <= receipt.perfect_information_gain_numerator.parse::<i128>().unwrap() * PPM);
    }

    #[test]
    fn latency_deadline_can_make_positive_information_unusable() {
        let mut input = problem();
        input["decision_deadline_ms"] = Value::from(0);
        let receipt = evaluate_problem(&input).unwrap();
        let perfect = receipt
            .queries
            .iter()
            .find(|query| query.query_id == "PERFECT-INSPECTION")
            .unwrap();
        assert_eq!(perfect.status, "LATENCY_EXCEEDED");
    }

    #[test]
    fn invalid_prior_probability_sum_fails_closed() {
        let mut input = problem();
        input["worlds"][0]["probability_ppm"] = Value::from(400000);
        assert_eq!(
            evaluate_problem(&input).unwrap_err(),
            "world_probabilities_must_sum_to_one_million_ppm"
        );
    }

    #[test]
    fn invalid_observation_likelihood_sum_fails_closed() {
        let mut input = problem();
        input["queries"][0]["outcomes"][0]["likelihood_ppm_by_world"]["WORLD-A"] =
            Value::from(900000);
        assert_eq!(
            evaluate_problem(&input).unwrap_err(),
            "query_outcome_likelihoods_must_sum_to_one_million_per_world"
        );
    }

    #[test]
    fn hidden_world_ids_do_not_appear_in_receipt() {
        let value = serde_json::to_value(evaluate_problem(&problem()).unwrap()).unwrap();
        let serialized = value.to_string();
        assert!(!serialized.contains("WORLD-A"));
        assert!(!serialized.contains("WORLD-B"));
    }
}
