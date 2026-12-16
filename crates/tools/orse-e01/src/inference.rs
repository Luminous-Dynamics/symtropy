//! Small Bayesian evidence-aggregation baselines for ORSE E01.
//!
//! These functions assume the exact synthetic E01 error model:
//! Y_i = X XOR G_group(i) XOR L_i, with independent group and local
//! Bernoulli noise. They are not general-purpose sensor-fusion methods.
//! All probabilities are conditional on this declared model.

const PARTITIONS: [[u8; 3]; 5] = [
    [0, 1, 2], // all independent
    [0, 0, 1], // A and B share
    [0, 1, 0], // A and C share
    [0, 1, 1], // B and C share
    [0, 0, 0], // all share
];

fn observation_likelihood_given_group_flip(
    observations: [bool; 3],
    group: u8,
    source_groups: [u8; 3],
    latent: bool,
    group_flipped: bool,
    local_error_probability: f64,
) -> f64 {
    let mut likelihood = 1.0;
    for observer in 0..3 {
        if source_groups[observer] != group {
            continue;
        }
        let expected = latent ^ group_flipped;
        let is_correct = observations[observer] == expected;
        likelihood *= if is_correct {
            1.0 - local_error_probability
        } else {
            local_error_probability
        };
    }
    likelihood
}

/// Posterior P(X=1 | observations) when the grouping is known.
///
/// The prior P(X=1)=0.5 is fixed for this per-tick measurement benchmark.
/// Group-noise variables are independent across distinct group IDs.
pub fn posterior_known_partition(
    observations: [bool; 3],
    source_groups: [u8; 3],
    group_error_probability: f64,
    local_error_probability: f64,
) -> f64 {
    assert!((0.0..=1.0).contains(&group_error_probability));
    assert!((0.0..=1.0).contains(&local_error_probability));

    let mut likelihood_x0 = 1.0;
    let mut likelihood_x1 = 1.0;

    for observer in 0..3 {
        let group = source_groups[observer];
        if source_groups[..observer].contains(&group) {
            continue;
        }

        let no_flip_x0 = observation_likelihood_given_group_flip(
            observations,
            group,
            source_groups,
            false,
            false,
            local_error_probability,
        );
        let flip_x0 = observation_likelihood_given_group_flip(
            observations,
            group,
            source_groups,
            false,
            true,
            local_error_probability,
        );
        let no_flip_x1 = observation_likelihood_given_group_flip(
            observations,
            group,
            source_groups,
            true,
            false,
            local_error_probability,
        );
        let flip_x1 = observation_likelihood_given_group_flip(
            observations,
            group,
            source_groups,
            true,
            true,
            local_error_probability,
        );

        likelihood_x0 *=
            (1.0 - group_error_probability) * no_flip_x0
                + group_error_probability * flip_x0;
        likelihood_x1 *=
            (1.0 - group_error_probability) * no_flip_x1
                + group_error_probability * flip_x1;
    }

    let denominator = likelihood_x0 + likelihood_x1;
    if denominator == 0.0 {
        // This can occur only in a degenerate deterministic-noise model
        // inconsistent with both latent values. Fail closed.
        return f64::NAN;
    }

    likelihood_x1 / denominator
}

/// Naive Bayes baseline: treats each observer as an independent channel.
///
/// It collapses the two-stage E01 sensor model into its marginal bit-error
/// probability. This is correct only when the observers have distinct,
/// independent source-group errors.
pub fn posterior_naive_independence(
    observations: [bool; 3],
    group_error_probability: f64,
    local_error_probability: f64,
) -> f64 {
    let marginal_error = group_error_probability
        + local_error_probability
        - 2.0 * group_error_probability * local_error_probability;
    let groups = [0, 1, 2];
    posterior_known_partition(
        observations,
        groups,
        0.0,
        marginal_error,
    )
}

/// Identified set of posteriors when the three-source partition is unknown.
///
/// This is a sensitivity envelope over the five possible set partitions of
/// three sources. It is not a Bayesian posterior over partitions: no prior
/// over source structures is imposed.
pub fn posterior_bounds_unknown_lineage(
    observations: [bool; 3],
    group_error_probability: f64,
    local_error_probability: f64,
) -> (f64, f64) {
    let mut lower = f64::INFINITY;
    let mut upper = f64::NEG_INFINITY;

    for partition in PARTITIONS {
        let posterior = posterior_known_partition(
            observations,
            partition,
            group_error_probability,
            local_error_probability,
        );
        lower = lower.min(posterior);
        upper = upper.max(posterior);
    }

    (lower, upper)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PG: f64 = 0.10;
    const PL: f64 = 0.02;

    #[test]
    fn independent_naive_bayes_matches_known_independent_partition() {
        for pattern in 0_u8..8 {
            let observations = [
                pattern & 1 != 0,
                pattern & 2 != 0,
                pattern & 4 != 0,
            ];
            let naive = posterior_naive_independence(observations, PG, PL);
            let grouped = posterior_known_partition(observations, [0, 1, 2], PG, PL);
            assert!((naive - grouped).abs() < 1e-12, "{pattern}: {naive} != {grouped}");
        }
    }

    #[test]
    fn naive_independence_overcounts_a_shared_ab_source() {
        // A and B agree, while C disagrees. The naive model incorrectly counts
        // A and B as two independent confirmations.
        let observations = [true, true, false];
        let naive = posterior_naive_independence(observations, PG, PL);
        let lineage_aware =
            posterior_known_partition(observations, [0, 0, 1], PG, PL);

        assert!((naive - 0.5).abs() > (lineage_aware - 0.5).abs());
    }

    #[test]
    fn unknown_lineage_envelope_contains_each_candidate_partition() {
        for pattern in 0_u8..8 {
            let observations = [
                pattern & 1 != 0,
                pattern & 2 != 0,
                pattern & 4 != 0,
            ];
            let (lower, upper) =
                posterior_bounds_unknown_lineage(observations, PG, PL);
            assert!(lower.is_finite() && upper.is_finite());
            assert!(lower <= upper);

            for partition in PARTITIONS {
                let posterior =
                    posterior_known_partition(observations, partition, PG, PL);
                assert!(posterior >= lower - 1e-12);
                assert!(posterior <= upper + 1e-12);
            }
        }
    }

    #[test]
    fn partition_labels_are_names_not_semantics() {
        let observations = [true, true, false];
        let first = posterior_known_partition(observations, [0, 0, 1], PG, PL);
        let relabeled = posterior_known_partition(observations, [7, 7, 3], PG, PL);
        assert!((first - relabeled).abs() < 1e-12);
    }

    #[test]
    fn observer_permutation_preserves_the_mapped_posterior() {
        let observations = [true, false, true];
        let first = posterior_known_partition(observations, [0, 0, 1], PG, PL);
        let permuted = posterior_known_partition(
            [false, true, true],
            [0, 1, 1],
            PG,
            PL,
        );
        assert!((first - permuted).abs() < 1e-12);
    }

    #[test]
    fn complementing_all_observations_complements_the_posterior() {
        for pattern in 0_u8..8 {
            let observations = [
                pattern & 1 != 0,
                pattern & 2 != 0,
                pattern & 4 != 0,
            ];
            let complement = observations.map(|value| !value);
            let posterior = posterior_known_partition(observations, [0, 0, 1], PG, PL);
            let complement_posterior =
                posterior_known_partition(complement, [0, 0, 1], PG, PL);
            assert!((posterior + complement_posterior - 1.0).abs() < 1e-12);
        }
    }
}
