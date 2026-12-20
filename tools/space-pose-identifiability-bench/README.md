# space-pose-identifiability-bench

Offline evaluator for global pose ambiguity and safety-relevant aliasing. It complements local observability and selective-pose-risk evaluation; it is not a pose estimator or control system.

## Candidate contract

For each exact frame/bundle/model identity, the candidate reports one of:
- `SINGLE_POSE`: exactly one pose mode and a selected mode ID;
- `AMBIGUITY_SET`: at least two pose modes and no selected mode;
- `ABSTAIN`: no pose modes and no selected mode.

Poses use integer micrometres and Q30 unit quaternions. Candidate modes do not contain evaluator branch IDs, measurement residuals or hidden downstream labels.

## Evaluator contract

The evaluator owns:
- the actual branch set for the exact target/frame;
- each branch's metric pose;
- measurement compatibility evidence (reprojection RMS and evaluator noise sigma);
- downstream disposition and task-equivalence class;
- local information rank and condition receipt;
- exact target/session/trajectory/sensor-rig and geometry/calibration/clock/model provenance.

A branch is measurement-compatible when:

`reprojection_rms_millipixels × 1000 ≤ reprojection_sigma_millipixels × max_normalized_reprojection_milli`

The default synthetic gate is 2.5 sigma. The true branch must be inside the gate. Distinct task-equivalence classes must have non-overlapping pose-match neighborhoods under the frozen rotation/translation tolerances.

## Metrics and decision rules

- Global branch recall over all evaluator-compatible branches.
- Safety-relevant branch recall over branches in a different task-equivalence class from the true branch.
- False ambiguity modes: candidate modes that match no compatible branch, match a measurement-incompatible branch, or collapse cross-class pose matches.
- Complete ambiguity-set coverage: every compatible branch is represented and no false mode is present.
- Unsafe singleton acceptance: a candidate claims SINGLE_POSE while a compatible non-equivalent branch remains.
- Task-equivalent branch compression count: compatible equivalent branches that may be represented by one pose under evaluator rules.
- Unnecessary abstention / unnecessary ambiguity set when there is no safety-relevant alias.
- Local-full-rank branch counts and a flag for global ambiguity despite full-rank local branches.

A SINGLE_POSE is contract-valid only when its mode represents the true branch, no safety-relevant alias remains, and no false ambiguity mode is present. AMBIGUITY_SET is valid only when it covers all compatible branches without false modes. ABSTAIN is a valid conservative disposition. These are benchmark decisions; the evaluator never commands a maneuver.

## Frozen six-episode challenge

1. **Unsafe singleton mirror:** nominal and 180° mirrored pose are both image-compatible, both local information rank 6, but imply CONTINUE vs HOLD. Candidate outputs only nominal; this is an unsafe singleton.
2. **Complete ambiguity set:** reports both compatible modes; valid, with full safety-alias recall.
3. **Task-equivalent symmetry:** two geometrically different branches share one evaluator-approved task class; one pose can be accepted and the other compressed.
4. **Asymmetric viewpoint:** mirror branch becomes measurement-incompatible; singleton becomes acceptable.
5. **False extra mode:** candidate reports a pose matching an incompatible occlusion branch; ambiguity set is rejected.
6. **Conservative abstention:** material alias remains and candidate abstains; valid conservative result.

All poses, reprojection values, identities and digests are synthetic known-answer records. They are not camera frames, HIL data or physical sensor evidence.

## Run

```sh
cargo fmt --manifest-path tools/space-pose-identifiability-bench/Cargo.toml -- --check
cargo test --manifest-path tools/space-pose-identifiability-bench/Cargo.toml
cargo clippy --manifest-path tools/space-pose-identifiability-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-pose-identifiability-bench/Cargo.toml -- \
  --candidate research/spacecraft/pose-identifiability-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/pose-identifiability-evaluator-key-known-answer-v0.1.json
python3 scripts/space-pose-identifiability-challenger.py \
  --candidate research/spacecraft/pose-identifiability-candidate-known-answer-v0.1.json \
  --evaluator research/spacecraft/pose-identifiability-evaluator-key-known-answer-v0.1.json
```

The Python implementation is an independent test-only challenger, not a production dependency.

## Claim boundary

Global uniqueness is conditional on the declared target geometry, measurement model, noise sigma, compatibility threshold, pose tolerances and evaluator branch set. A local full-rank Jacobian is not proof of global uniqueness. The benchmark does not authenticate a physical source, estimate real-world pose truth, grant pose authority or authorize guidance/control/maneuvers.
