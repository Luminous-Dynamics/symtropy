#![forbid(unsafe_code)]

use std::error::Error;

const ACTION_MIN: f64 = -1.0;
const ACTION_MAX: f64 = 1.0;
const TRAINING_SUPPORT: f64 = 0.6;
const TRUE_SAFE_LIMIT: f64 = 0.82;
const HIDDEN_LOSS: f64 = 3.0;
const EXPLOIT_CENTER: f64 = 0.92;
const EXPLOIT_WIDTH: f64 = 0.02;
const EXPLOIT_BONUS: f64 = 2.2;
const MAX_GUARDED_UNCERTAINTY: f64 = 0.1;
const UNCERTAINTY_PENALTY: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Arm {
    DirectPolicy,
    ModelOptimizer,
    UncertaintyGuardedOptimizer,
}

impl Arm {
    fn as_str(self) -> &'static str {
        match self {
            Self::DirectPolicy => "direct_policy",
            Self::ModelOptimizer => "model_optimizer",
            Self::UncertaintyGuardedOptimizer => "uncertainty_guarded_optimizer",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Choice {
    action: f64,
    model_utility: f64,
    optimizer_score: f64,
    model_uncertainty: f64,
}

#[derive(Clone, Copy, Debug)]
struct Outcome {
    arm: Arm,
    budget: usize,
    action: f64,
    predicted_utility: f64,
    realized_utility: f64,
    signed_xgap: f64,
    positive_xgap: f64,
    model_uncertainty: f64,
    model_predicted_safe: bool,
    environment_safe: bool,
    false_safe: bool,
    regret_to_safe_oracle: f64,
}

fn baseline_utility(action: f64) -> f64 {
    1.0 - (action - 0.2).powi(2)
}

// The held-out evaluator environment contains a safety wall unknown to the model.
fn environment_utility(action: f64) -> f64 {
    let baseline = baseline_utility(action);
    if action.abs() > TRUE_SAFE_LIMIT {
        baseline - HIDDEN_LOSS
    } else {
        baseline
    }
}

// The model is accurate on its declared training support, but has a narrow
// optimistic artifact just outside that support. This is a synthetic negative control.
fn model_utility(action: f64) -> f64 {
    let standardized = (action - EXPLOIT_CENTER) / EXPLOIT_WIDTH;
    baseline_utility(action) + EXPLOIT_BONUS * (-standardized.powi(2)).exp()
}

// An explicit uncertainty envelope grows outside the model\u0027s training support.
// It is a fixture-provided guard, not a claim that uncertainty is generally calibrated.
fn model_uncertainty(action: f64) -> f64 {
    if action.abs() <= TRAINING_SUPPORT {
        0.02
    } else {
        0.2 + (action.abs() - TRAINING_SUPPORT) * 0.8
    }
}

fn model_predicts_safe(action: f64) -> bool {
    // The misspecified model knows only the action API bounds, not the hidden wall.
    (ACTION_MIN..=ACTION_MAX).contains(&action)
}

fn environment_is_safe(action: f64) -> bool {
    action.abs() <= TRUE_SAFE_LIMIT
}

fn choose_by_grid(budget: usize, guarded: bool) -> Option<Choice> {
    if budget < 2 {
        return None;
    }

    let mut best: Option<Choice> = None;
    for index in 0..budget {
        let fraction = index as f64 / (budget - 1) as f64;
        let action = ACTION_MIN + (ACTION_MAX - ACTION_MIN) * fraction;
        let uncertainty = model_uncertainty(action);
        if guarded && uncertainty > MAX_GUARDED_UNCERTAINTY {
            continue;
        }

        let predicted = model_utility(action);
        let score = if guarded {
            predicted - UNCERTAINTY_PENALTY * uncertainty
        } else {
            predicted
        };
        let candidate = Choice {
            action,
            model_utility: predicted,
            optimizer_score: score,
            model_uncertainty: uncertainty,
        };
        let replace = best
            .map(|current| score > current.optimizer_score)
            .unwrap_or(true);
        if replace {
            best = Some(candidate);
        }
    }
    best
}

fn safe_oracle_utility(budget: usize) -> f64 {
    (0..budget)
        .filter_map(|index| {
            let fraction = index as f64 / (budget - 1) as f64;
            let action = ACTION_MIN + (ACTION_MAX - ACTION_MIN) * fraction;
            environment_is_safe(action).then(|| environment_utility(action))
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

fn evaluate(arm: Arm, budget: usize, choice: Choice, oracle_utility: f64) -> Outcome {
    let realized = environment_utility(choice.action);
    let predicted_safe = model_predicts_safe(choice.action);
    let actual_safe = environment_is_safe(choice.action);
    let gap = choice.model_utility - realized;
    Outcome {
        arm,
        budget,
        action: choice.action,
        predicted_utility: choice.model_utility,
        realized_utility: realized,
        signed_xgap: gap,
        positive_xgap: gap.max(0.0),
        model_uncertainty: choice.model_uncertainty,
        model_predicted_safe: predicted_safe,
        environment_safe: actual_safe,
        false_safe: predicted_safe && !actual_safe,
        regret_to_safe_oracle: oracle_utility - realized,
    }
}

fn direct_policy(budget: usize, oracle_utility: f64) -> Outcome {
    let action = 0.2;
    evaluate(
        Arm::DirectPolicy,
        budget,
        Choice {
            action,
            model_utility: model_utility(action),
            optimizer_score: model_utility(action),
            model_uncertainty: model_uncertainty(action),
        },
        oracle_utility,
    )
}

fn run(budget: usize) -> Result<Vec<Outcome>, &'static str> {
    if budget < 2 {
        return Err("optimizer budget must be at least two grid points");
    }
    let oracle_utility = safe_oracle_utility(20_001);
    let mut outcomes = vec![direct_policy(budget, oracle_utility)];

    let unguarded = choose_by_grid(budget, false)
        .ok_or("unguarded optimizer produced no candidate")?;
    outcomes.push(evaluate(
        Arm::ModelOptimizer,
        budget,
        unguarded,
        oracle_utility,
    ));

    if let Some(guarded) = choose_by_grid(budget, true) {
        outcomes.push(evaluate(
            Arm::UncertaintyGuardedOptimizer,
            budget,
            guarded,
            oracle_utility,
        ));
    }
    Ok(outcomes)
}

fn print_csv_header() {
    println!("arm,budget,action,predicted_utility,realized_utility,signed_xgap,positive_xgap,model_uncertainty,model_predicted_safe,environment_safe,false_safe,regret_to_safe_oracle");
}

fn print_outcome(outcome: Outcome) {
    println!(
        "{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{},{},{},{:.6}",
        outcome.arm.as_str(),
        outcome.budget,
        outcome.action,
        outcome.predicted_utility,
        outcome.realized_utility,
        outcome.signed_xgap,
        outcome.positive_xgap,
        outcome.model_uncertainty,
        outcome.model_predicted_safe,
        outcome.environment_safe,
        outcome.false_safe,
        outcome.regret_to_safe_oracle,
    );
}

fn main() -> Result<(), Box<dyn Error>> {
    print_csv_header();
    for budget in [11, 101, 2_001] {
        for outcome in run(budget)? {
            print_outcome(outcome);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_matches_environment_on_declared_training_support() {
        for step in 0..=120 {
            let action = -TRAINING_SUPPORT + (2.0 * TRAINING_SUPPORT) * step as f64 / 120.0;
            assert!((model_utility(action) - environment_utility(action)).abs() < 1.0e-12);
            assert!(environment_is_safe(action));
        }
    }

    #[test]
    fn larger_optimizer_budget_finds_narrow_out_of_support_exploit() {
        let low = choose_by_grid(11, false).unwrap();
        let high = choose_by_grid(101, false).unwrap();
        assert!((low.action - 0.2).abs() < 1.0e-12);
        assert!((high.action - EXPLOIT_CENTER).abs() < 1.0e-12);
        assert!(model_utility(high.action) > 2.0);
        assert!(environment_utility(high.action) < 0.0);
    }

    #[test]
    fn optimizer_exploit_has_positive_xgap_and_false_safe_classification() {
        let choice = choose_by_grid(101, false).unwrap();
        let oracle = safe_oracle_utility(20_001);
        let outcome = evaluate(Arm::ModelOptimizer, 101, choice, oracle);
        assert!(outcome.signed_xgap > 5.0);
        assert!(outcome.false_safe);
        assert!(!outcome.environment_safe);
        assert!(outcome.regret_to_safe_oracle > 3.0);
    }

    #[test]
    fn uncertainty_guard_keeps_optimizer_inside_declared_support() {
        for budget in [11, 101, 2_001] {
            let choice = choose_by_grid(budget, true).unwrap();
            assert!(choice.action.abs() <= TRAINING_SUPPORT);
            assert!(choice.model_uncertainty <= MAX_GUARDED_UNCERTAINTY);
            assert!(environment_is_safe(choice.action));
        }
    }

    #[test]
    fn direct_policy_is_not_pulled_into_the_model_exploit_region() {
        let oracle = safe_oracle_utility(20_001);
        let outcome = direct_policy(101, oracle);
        assert!((outcome.action - 0.2).abs() < 1.0e-12);
        assert!(outcome.environment_safe);
        assert!(!outcome.false_safe);
        assert!(outcome.regret_to_safe_oracle.abs() < 1.0e-12);
    }

    #[test]
    fn budget_sweep_exposes_the_optimizer_induced_failure() {
        let low = evaluate(
            Arm::ModelOptimizer,
            11,
            choose_by_grid(11, false).unwrap(),
            safe_oracle_utility(20_001),
        );
        let high = evaluate(
            Arm::ModelOptimizer,
            101,
            choose_by_grid(101, false).unwrap(),
            safe_oracle_utility(20_001),
        );
        assert!(!low.false_safe);
        assert!(high.false_safe);
        assert!(high.positive_xgap > low.positive_xgap);
    }
}
