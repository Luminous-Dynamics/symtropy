# space-pose-risk-bench

A separate evaluator for catastrophic pose flips, selective risk and coverage. Candidate-visible pose proposals and confidence receipts are joined to evaluator-only ground truth and thresholds. This is a research evaluator, not a flight qualification tool.

## Two different acceptance views

1. **Operational acceptance** follows the candidate's explicit `Accept` / `Abstain` decision. It reports operational coverage, selective risk and catastrophic false accepts.
2. **Confidence-only counterfactual risk/coverage** sweeps a frozen list of confidence thresholds over every pose proposal, including proposals that the candidate operationally abstained on. This reveals whether a confidence threshold alone would have retained a dangerous pose. It does not change the candidate's operational decision.

The two views must not be conflated. An abstained proposal may have a valid pose estimate and confidence receipt for audit, but it is not an operationally accepted pose.

## Metrics

- SO(3) geodesic rotation error and Euclidean translation error.
- Joint task-tolerance risk (rotation AND translation).
- A separate evaluator-defined catastrophic orientation-flip threshold.
- Full fixed-threshold confidence risk/coverage curve with accepted counts, task risk, catastrophic flips, mean/P95 rotation error and mean translation error.
- Brier score and ten-bin expected calibration error **only** when the candidate explicitly declares confidence as probability of joint pose meeting evaluator tolerance. An uncalibrated rank score never receives probability calibration metrics.
- At every confidence threshold, trajectory-clustered 95% percentile intervals for coverage, selective risk and catastrophic-flip rate. Units with zero gated proposals remain in coverage intervals; selective-risk intervals are undefined for those units.
- Per-independent-unit bootstrap (10,000 deterministic cluster replicates) over target/session/trajectory/sensor-rig units. Frames remain repeated measures.
- Full-frame latency/energy summary, when declared and measured.

No one-number composite collapses pose quality, false-safe risk, coverage, calibration and resources.

## Frozen fixture

The 14-trajectory synthetic fixture contains 56 frames:
- 55 pose proposals and one missing proposal;
- 36 operational accepts;
- two accepted 180° symmetric-pose flips;
- 14 high-confidence mirrored-pose proposals at the 0.95 gate (12 are operationally abstained, two are accepted);
- seven additional 15° errors, plus ordinary in-tolerance proposals.

The 0.95 confidence gate therefore retains 28 proposals and all 14 mirror-flip proposals. Operational policy accepts only two of those flips. This is intentional: the fixture tests whether reporting distinguishes candidate abstention from confidence-threshold counterfactual risk.

All values, source digests and evaluator labels are synthetic. The fixture does not reproduce SPEED+ or ECLIPSE frames and is not an SOTA result.

## Reproduction

```sh
cargo fmt --manifest-path tools/space-pose-risk-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-pose-risk-bench/Cargo.toml
cargo clippy --manifest-path tools/space-pose-risk-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-pose-risk-bench/Cargo.toml -- \
  --candidate research/spacecraft/pose-risk-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/pose-risk-evaluator-key-known-answer-v0.1.json
python3 scripts/space-pose-risk-challenger.py \
  --candidate research/spacecraft/pose-risk-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/pose-risk-evaluator-key-known-answer-v0.1.json
```

The Python challenger is a test-only independent implementation for receipt parity; it is not a production or runtime dependency.

## Claim boundary

No pose probability is calibrated without the explicit probability semantics field. No sensor authenticity, physical truth, maneuver authority, HIL readiness, SOTA superiority or flight safety is claimed. A deterministic zero-false-accept target is an adversarial benchmark goal, not a guarantee about operational risk.
