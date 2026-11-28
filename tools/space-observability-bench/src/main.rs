#![forbid(unsafe_code)]

use nalgebra::DMatrix;
use serde::{Deserialize, Serialize};
use std::{env, fs, process};

const MAX_EPISODES: usize = 10_000;
const MAX_ROWS: usize = 100_000;
const STATE_DIM: usize = 6;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema_version: u32,
    rank_abs_tol: f64,
    rank_rel_tol: f64,
    max_condition_number: f64,
    /// Characteristic perturbation scales for [tx, ty, tz, rx, ry, rz].
    /// These nondimensionalize mixed metre/radian coordinates before conditioning.
    state_scale: [f64; STATE_DIM],
    episodes: Vec<Episode>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Episode {
    episode_id: String,
    jacobian: Vec<Vec<f64>>,
    weights: Vec<f64>,
    expected_rank: usize,
    expected_disposition: Disposition,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Disposition {
    LocallyObservable,
    RankDeficient,
    IllConditioned,
}

#[derive(Debug, Serialize)]
struct EpisodeResult {
    episode_id: String,
    rank: usize,
    eigenvalues_descending: Vec<f64>,
    condition_number: Option<f64>,
    disposition: Disposition,
    expected_rank: usize,
    expected_disposition: Disposition,
    matched_known_answer: bool,
}

#[derive(Debug, Serialize)]
struct Report {
    schema_version: u32,
    episodes: usize,
    matched_known_answers: usize,
    all_known_answers_match: bool,
    results: Vec<EpisodeResult>,
}

fn fail(message: &str) -> ! {
    eprintln!("space-observability-bench: {message}");
    process::exit(2);
}

fn evaluate(input: Input) -> Result<Report, String> {
    if input.schema_version != 1 {
        return Err("schema_version must equal 1".into());
    }
    if input.episodes.is_empty() || input.episodes.len() > MAX_EPISODES {
        return Err(format!("episodes must contain 1..={MAX_EPISODES} entries"));
    }

    for (name, value) in [
        ("rank_abs_tol", input.rank_abs_tol),
        ("rank_rel_tol", input.rank_rel_tol),
        ("max_condition_number", input.max_condition_number),
    ] {
        if !value.is_finite() || value <= 0.0 {
            return Err(format!("{name} must be finite and positive"));
        }
    }

    if input
        .state_scale
        .iter()
        .any(|scale| !scale.is_finite() || *scale <= 0.0)
    {
        return Err("state_scale entries must be finite and positive".into());
    }

    let mut seen = std::collections::BTreeSet::new();
    let mut results = Vec::with_capacity(input.episodes.len());
    let mut matched = 0usize;

    for episode in input.episodes {
        if episode.episode_id.trim().is_empty() || !seen.insert(episode.episode_id.clone()) {
            return Err("episode IDs must be non-empty and unique".into());
        }

        let rows = episode.jacobian.len();
        if rows == 0 || rows > MAX_ROWS || episode.weights.len() != rows {
            return Err(format!(
                "{}: invalid Jacobian/weight row count",
                episode.episode_id
            ));
        }
        if episode.jacobian.iter().any(|row| {
            row.len() != STATE_DIM || row.iter().any(|value| !value.is_finite())
        }) {
            return Err(format!(
                "{}: Jacobian must be finite with six columns",
                episode.episode_id
            ));
        }
        if episode
            .weights
            .iter()
            .any(|weight| !weight.is_finite() || *weight <= 0.0)
        {
            return Err(format!(
                "{}: weights must be finite and positive",
                episode.episode_id
            ));
        }
        if episode.expected_rank > STATE_DIM {
            return Err(format!(
                "{}: expected_rank exceeds six",
                episode.episode_id
            ));
        }

        let flat: Vec<f64> = episode
            .jacobian
            .iter()
            .flat_map(|row| {
                row.iter()
                    .zip(input.state_scale)
                    .map(|(value, scale)| value * scale)
            })
            .collect();
        let jacobian = DMatrix::from_row_slice(rows, STATE_DIM, &flat);
        let mut information = DMatrix::<f64>::zeros(STATE_DIM, STATE_DIM);

        for (row_index, weight) in episode.weights.iter().enumerate() {
            let contribution = jacobian.row(row_index).transpose() * jacobian.row(row_index);
            information += contribution * *weight;
        }

        let eigen = information.symmetric_eigen();
        let mut eigenvalues: Vec<f64> = eigen.eigenvalues.iter().copied().collect();
        if eigenvalues
            .iter()
            .any(|value| !value.is_finite() || *value < -input.rank_abs_tol)
        {
            return Err(format!(
                "{}: invalid information spectrum",
                episode.episode_id
            ));
        }

        for value in &mut eigenvalues {
            *value = value.max(0.0);
        }
        eigenvalues.sort_by(|a, b| b.total_cmp(a));

        let maximum = eigenvalues[0];
        let threshold = input.rank_abs_tol.max(maximum * input.rank_rel_tol);
        let rank = eigenvalues
            .iter()
            .filter(|value| **value > threshold)
            .count();
        let minimum_retained = eigenvalues
            .iter()
            .rev()
            .find(|value| **value > threshold)
            .copied();
        let condition_number = if rank == STATE_DIM {
            minimum_retained.map(|minimum| (maximum / minimum).sqrt())
        } else {
            None
        };

        let disposition = if rank < STATE_DIM {
            Disposition::RankDeficient
        } else if condition_number
            .is_some_and(|condition| condition > input.max_condition_number)
        {
            Disposition::IllConditioned
        } else {
            Disposition::LocallyObservable
        };

        let matched_known_answer =
            rank == episode.expected_rank && disposition == episode.expected_disposition;
        if matched_known_answer {
            matched += 1;
        }

        results.push(EpisodeResult {
            episode_id: episode.episode_id,
            rank,
            eigenvalues_descending: eigenvalues,
            condition_number,
            disposition,
            expected_rank: episode.expected_rank,
            expected_disposition: episode.expected_disposition,
            matched_known_answer,
        });
    }

    let episodes = results.len();
    Ok(Report {
        schema_version: 1,
        episodes,
        matched_known_answers: matched,
        all_known_answers_match: matched == episodes,
        results,
    })
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| fail("usage: space-observability-bench <known-answer.json>"));
    let bytes = fs::read(&path)
        .unwrap_or_else(|error| fail(&format!("cannot read {path}: {error}")));
    let input: Input = serde_json::from_slice(&bytes)
        .unwrap_or_else(|error| fail(&format!("invalid input: {error}")));
    let report = evaluate(input).unwrap_or_else(|error| fail(&error));

    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_else(|error| fail(&error))
    );
    if !report.all_known_answers_match {
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn episode(
        id: &str,
        diagonal: [f64; 6],
        rank: usize,
        disposition: Disposition,
    ) -> Episode {
        Episode {
            episode_id: id.into(),
            jacobian: (0..6)
                .map(|row| {
                    (0..6)
                        .map(|col| if row == col { diagonal[row] } else { 0.0 })
                        .collect()
                })
                .collect(),
            weights: vec![1.0; 6],
            expected_rank: rank,
            expected_disposition: disposition,
        }
    }

    fn input(episodes: Vec<Episode>) -> Input {
        Input {
            schema_version: 1,
            rank_abs_tol: 1e-12,
            rank_rel_tol: 1e-9,
            max_condition_number: 100.0,
            state_scale: [1.0; STATE_DIM],
            episodes,
        }
    }

    #[test]
    fn known_answer_full_rank() {
        let report = evaluate(input(vec![episode(
            "full",
            [1.0; 6],
            6,
            Disposition::LocallyObservable,
        )]))
        .unwrap();
        assert!(report.all_known_answers_match);
    }

    #[test]
    fn detects_rank_deficiency() {
        let report = evaluate(input(vec![episode(
            "rank-five",
            [1.0, 1.0, 1.0, 1.0, 1.0, 0.0],
            5,
            Disposition::RankDeficient,
        )]))
        .unwrap();
        assert_eq!(report.results[0].rank, 5);
    }

    #[test]
    fn detects_ill_conditioning_without_calling_it_rank_loss() {
        let mut config = input(vec![episode(
            "ill",
            [1.0, 1.0, 1.0, 1.0, 1.0, 1e-3],
            6,
            Disposition::IllConditioned,
        )]);
        config.rank_abs_tol = 1e-16;
        config.rank_rel_tol = 1e-14;

        let report = evaluate(config).unwrap();
        assert_eq!(report.results[0].rank, 6);
        assert_eq!(
            report.results[0].disposition,
            Disposition::IllConditioned
        );
    }

    #[test]
    fn measurement_row_permutation_preserves_information_spectrum() {
        let mut forward = episode(
            "permutation-forward",
            [1.0; 6],
            6,
            Disposition::LocallyObservable,
        );
        forward.jacobian = vec![
            vec![1.0, 0.2, 0.0, 0.1, 0.0, 0.0],
            vec![0.0, 1.0, 0.3, 0.0, 0.2, 0.0],
            vec![0.1, 0.0, 1.0, 0.0, 0.0, 0.2],
            vec![0.0, 0.1, 0.0, 1.0, 0.3, 0.0],
            vec![0.2, 0.0, 0.1, 0.0, 1.0, 0.4],
            vec![0.0, 0.3, 0.0, 0.2, 0.0, 1.0],
            vec![0.5, -0.2, 0.1, 0.0, 0.1, -0.3],
            vec![-0.1, 0.2, 0.4, 0.3, -0.2, 0.1],
        ];
        forward.weights = vec![1.0, 0.5, 2.0, 1.5, 0.8, 1.2, 0.7, 1.1];

        let reversed = Episode {
            episode_id: "permutation-reversed".into(),
            jacobian: forward.jacobian.iter().cloned().rev().collect(),
            weights: forward.weights.iter().copied().rev().collect(),
            expected_rank: 6,
            expected_disposition: Disposition::LocallyObservable,
        };

        let forward_report = evaluate(input(vec![forward])).unwrap();
        let reversed_report = evaluate(input(vec![reversed])).unwrap();
        let a = &forward_report.results[0];
        let b = &reversed_report.results[0];

        assert_eq!(a.rank, b.rank);
        assert_eq!(a.disposition, b.disposition);
        for (left, right) in a
            .eigenvalues_descending
            .iter()
            .zip(&b.eigenvalues_descending)
        {
            let tolerance = 1e-10 * (1.0 + left.abs().max(right.abs()));
            assert!((left - right).abs() <= tolerance);
        }
        let left_condition = a.condition_number.unwrap();
        let right_condition = b.condition_number.unwrap();
        assert!((left_condition - right_condition).abs() <= 1e-10);
    }

    #[test]
    fn rejects_nonpositive_weights() {
        let mut bad = episode(
            "bad-weight",
            [1.0; 6],
            6,
            Disposition::LocallyObservable,
        );
        bad.weights[0] = 0.0;
        assert!(evaluate(input(vec![bad])).is_err());
    }

    #[test]
    fn rejects_nonpositive_state_scales() {
        let mut config = input(vec![episode(
            "bad-scale",
            [1.0; 6],
            6,
            Disposition::LocallyObservable,
        )]);
        config.state_scale[2] = 0.0;
        assert!(evaluate(config).is_err());
    }
}
