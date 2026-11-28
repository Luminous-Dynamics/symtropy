# ECLIPSE Paired Illumination Causal Robustness v0.1

Status: research specification; dataset access and licensing not yet verified.

Issue: [#7968](https://github.com/Luminous-Dynamics/symtropy/issues/7968)

## 1. Research question

When the physical trajectory is held fixed and illumination alone changes, which parts of a spacecraft perception/autonomy stack remain invariant, which degrade, and does the system detect degradation before it produces an unsafe pose or disposition?

ECLIPSE is especially valuable because its published dataset description identifies 14 approach trajectories replayed under four controlled lighting conditions, with labelled HIL evaluation. This is a matched intervention design, not merely a larger collection of difficult images.

## 2. Access and rights gate

Before data ingestion or derived-artifact publication:
- obtain dataset access through the provider's stated process;
- verify dataset, annotation, model and derived-output license terms;
- record permitted research, redistribution and commercial-use scope;
- do not mirror restricted imagery or labels into public fixtures;
- use synthetic known-answer fixtures until access and rights are established.

## 3. Matched experimental unit

Primary unit: trajectory × sensor rig × target/model revision.

Each unit contains matched lighting interventions. All lighting variants of one trajectory remain in the same split. Never randomly split frames or variants across train/calibration/confirmatory/holdout sets.

For each paired unit, bind:
- trajectory identity and time alignment;
- physical pose reference and annotation provenance;
- lighting condition and transition schedule;
- target geometry and coordinate conventions;
- sensor, clock, intrinsics/extrinsics and preprocessing digests;
- model/profile revision and compute envelope.

## 4. Required comparison arms

1. RGB-only pose estimator.
2. Event-only estimator where the data supports a valid event stream.
3. UE-Pose-style uncertainty-aware RGB/event fusion.
4. Physics-aware local reliability routing.
5. Classical keypoint/PnP and temporal geometry.
6. Factorized hybrid orientation + geometric translation (#7924).
7. Symtropy dependency and observability gates.
8. Symthaea observer-only temporal witness (#7943).
9. Fixed schedule, random, EVSI and falsification-oriented active observation (#7880/#7956).

All arms receive identical splits, input opportunities, deadlines and resource budgets. Published results are references, not matched reproduction results.

## 5. Measurements

Report per trajectory and lighting intervention:
- translation and SO(3) error, median/P95/P99 and mission-tolerance success;
- keypoint localization, visibility, topology and correspondence integrity;
- uncertainty coverage, sharpness and silent misses;
- observability spectrum and weakest direction;
- fault detection, false alarms, abstention, recovery time and time above unsafe tolerance;
- temporal observer forecast skill versus persistence and surprise;
- end-to-end p50/p95/p99 latency, energy, memory and model size.

Use paired trajectory-level effect estimates and confidence intervals. Frames are repeated measures, not independent samples.

## 6. Counterfactual challenge matrix

- Illumination-only change with stipulated fixed physical state.
- Glare, blooming and saturation that remove keypoints.
- Low-light conditions that reduce event activity.
- Lighting transitions causing high appearance surprise without geometric change.
- Shared optical-path degradation affecting RGB and event evidence.
- Illumination coupled with occlusion or specular geometry.
- Clock/calibration fault superimposed on the same lighting sequence.
- Matched clean/fault siblings with hidden evaluator fault labels.

## 7. Required metamorphic controls

- A stipulated illumination-only transform must not change physical pose labels.
- Any known label change must be explained by an explicit intervention, not silently inherited from an image translator.
- Temporal alignment across lighting variants must be checked against the declared trajectory clock.
- Candidate/evaluator separation must prevent intervention labels leaking into candidate inputs.
- Repeated frames and lighting siblings cannot inflate independent-unit denominators.
- A high surprise score alone cannot be counted as a physical-motion detection.
- Missing event activity is not evidence of a stationary target without an observability argument.

## 8. Proposed targets

Research targets, not achieved results or mission requirements:
- 100% deterministic invariance on synthetic illumination-only metamorphic controls where physical geometry is stipulated unchanged.
- Zero false physical-motion claims in deterministic illumination-only controls.
- At least 95% detection of preregistered critical sensor degradation at <=1% false alarms on a confirmatory split, subject to adequate independent-unit counts.
- Paired degradation and recovery curves for every lighting transition.
- No sequence-level silent-miss subgroup hidden by aggregate frame metrics.

## 9. Execution sequence

1. Verify dataset access, license, annotation semantics and publication rights.
2. Create trajectory-paired candidate manifest and evaluator-only intervention ledger.
3. Add deterministic synthetic controls and scorer.
4. Reproduce matched baseline arms.
5. Run the provider-permitted HIL evaluation.
6. Publish paired effects, uncertainty intervals and resource Pareto frontiers.

## 10. Claim ceiling

Results establish robustness only across the declared laboratory lighting interventions and evaluated sensor configuration. They do not establish arbitrary orbital illumination robustness, sensor independence in flight hardware, physical qualification, flight readiness or mission safety.


## 11. Executable paired evaluator v0.1

The research branch now includes a Rust paired-intervention evaluator. It is deliberately separate from any pose estimator and accepts evaluator-side ground-truth poses plus candidate outputs or explicit abstentions. It requires exactly 14 independent trajectory IDs, four declared (opaque) lighting-condition IDs per trajectory, identical frame ID sequences, and invariant reference poses across lighting siblings. It rejects changed labels under an illumination-only intervention.

The evaluator reports per-condition coverage, mean and P95 trajectory-mean translation/rotation error, optional measured latency/energy, and all six pairwise lighting contrasts. Pairwise accuracy deltas are computed on jointly estimated frame siblings, averaged within trajectory, then bootstrapped at the trajectory level with a deterministic 10,000-replicate schedule. Jointly scored frame/trajectory counts are exposed, and coverage is never folded into accuracy as if abstentions were zero-error predictions.

The checked-in 14-trajectory fixture is synthetic known-answer data only. It is not ECLIPSE HIL data, is not a baseline reproduction, and does not establish any real lighting robustness. A separate access/license and evaluator-label custody record is required before real ECLIPSE ingestion.
