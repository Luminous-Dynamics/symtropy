# Spacecraft selective pose risk / catastrophic flip benchmark v0.1

Status: executable evaluator and synthetic known-answer fixture; no HIL/physical/flight qualification.

Related: [issue #7976](https://github.com/Luminous-Dynamics/symtropy/issues/7976), [CFI-Space](https://github.com/Luminous-Dynamics/symtropy/pull/7829), [observability witness](https://github.com/Luminous-Dynamics/symtropy/pull/7967), [ECLIPSE paired evaluator](https://github.com/Luminous-Dynamics/symtropy/pull/7969).

## Why this is a separate benchmark

Mean pose error can hide a small number of globally wrong but plausible orientations. A symmetric target may admit mirrored correspondences; a candidate can obtain a low average keypoint residual and still output a 180° flip. Confidence-based abstention can reduce accepted risk, but only by exposing its coverage cost. Therefore this benchmark keeps:
- raw proposed-pose error;
- actual operational acceptance;
- confidence-only counterfactual acceptance;
- catastrophic flip risk;
- calibration (only under declared probabilistic semantics);
- coverage and resource cost
as separate axes.

## Inputs and custody

The candidate file contains one proposal record per candidate frame, explicit Accept/Abstain disposition, optional pose, confidence score and optional latency/energy. The evaluator file contains hidden truth pose, exact frame identity and source digest, independent-unit identity, dataset revision, rights record, task tolerances and a fixed confidence-threshold schedule. The scorer joins all episode, frame, sequence, timestamp, source digest, bundle digest and dataset identities. It does not accept candidate-supplied thresholds or ground truth.

Confidence is a Q16.16 value in [0,1]. It is evaluated as probability only when the candidate explicitly declares `probability_of_joint_pose_within_tolerance`. `uncalibrated_rank_score` permits ranking/coverage analysis but suppresses Brier and calibration reporting. No confidence semantics suppresses the confidence curve rather than guessing a meaning.

## Error definitions

Rotation error is the SO(3) geodesic angle:
[
e_R = 2cos^{-1}(|q^*_{truth} cdot q_{pred}|).
]
Translation error is Euclidean position error. A proposal is within task tolerance only when both evaluator limits are met. A catastrophic flip is a separate evaluator-defined rotation threshold; this is not inferred from the task tolerance.

## Operational versus confidence-only risk

Operational coverage uses only rows explicitly marked `Accept` with a pose. Operational selective risk is the fraction of those accepts outside the joint task tolerance. Operational catastrophic rate counts catastrophic flips among actual accepts.

The risk-coverage curve is counterfactual: at each frozen confidence threshold, it includes every pose proposal meeting the threshold, including candidate rows marked `Abstain`. This asks what risk a confidence gate alone would retain. It does not change operational decisions, and is not an estimate of a different system's deployed behavior unless that gate is actually used.

Coverage denominator is every evaluator frame, including missing proposals and abstentions. The report exposes counts and missing proposals so selective metrics cannot hide missing coverage. Every confidence cut also receives deterministic cluster-bootstrap intervals for coverage, selective risk and catastrophic rate. Zero-gated clusters remain in coverage; their undefined per-cluster selective risk is not imputed as zero.

## Clustering / uncertainty

The unit of resampling is `(target, session, trajectory, sensor rig)`. Each unit first contributes its own coverage/risk/catastrophic rates; then a deterministic 10,000 replicate cluster bootstrap samples independent units. Frames are never bootstrapped as independent observations. The fixture's 14 units are synthetic, so its interval is an executable known answer, not an empirical population estimate.

## Frozen controls

The 14-trajectory/56-frame fixture contains:
- 14 high-confidence 180° symmetry flips, only two of which the operational policy accepts;
- a 0.95 confidence threshold that nevertheless retains all 14 flips;
- seven additional out-of-tolerance but non-catastrophic 15° estimates;
- one missing pose proposal;
- ordinary 1° and 2° proposals;
- exact per-frame and per-episode digest joins.

Negative and metamorphic tests reject altered source/episode/frame identity, malformed quaternions, confidence overflow, probability declarations missing confidence, and candidate decisions that attempt to rewrite the confidence-only counterfactual curve. A rank-score declaration suppresses probability calibration.

## Required future extensions

1. Replace synthetic digest tokens with evaluator-acquired raw sensor frame hashes and protected provenance.
2. Add target-level symmetry groups and explicit pose-equivalence classes; evaluator must decide whether a 180° alias is truly catastrophic for each spacecraft/task.
3. Add risk-control methods (e.g. conformal/selective classification) calibrated on independent target/session units, with finite-sample coverage guarantees stated under their assumptions.
4. Add confidence distribution shift, lighting intervention, unseen target/family and calibration-drift stress.
5. Report risk-versus-coverage curves with cluster confidence intervals by subgroup, not just global aggregates.
6. Join HIL and operational relative-navigation outcomes in separate task lanes.
7. Benchmark end-to-end crop-to-pose-to-gate-to-receipt latency/power on the same Jetson/flight-like hardware as the matched baselines.

No cross-lane SOTA conclusion is valid without matched inputs, splits, target knowledge, crop protocol, hardware and full pipeline boundaries.
