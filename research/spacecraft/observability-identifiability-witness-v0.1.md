# Spacecraft Pose Observability and Identifiability Witness v0.1

Status: research specification; not an implementation or qualification result.

Research issue: [#7966](https://github.com/Luminous-Dynamics/symtropy/issues/7966)

Composes with:
- CFI-Space #7828/#7829 — counterfactual sensor/model fault corpus and scorer.
- #7924 — factorized hybrid pose estimates and uncertainty regions.
- #7943 — Symthaea temporal observer witness.
- #7944 — matched spacecraft pose and edge-compute baselines.
- #7956/#7957 — falsification-oriented active observation.
- #7880 — EVSI-driven active observation.

## 1. Research question

Can a candidate demonstrate which local state directions are constrained by its actual measurements, which directions are weak or unobservable, and which discrete/global ambiguities remain unresolved, under explicitly declared model and dependency assumptions?

A low reprojection residual, a small covariance or a full-rank local information matrix is not sufficient to establish global identifiability or physical correctness.

## 2. Four distinct claims

The benchmark must keep these claims separate:

1. **Local geometric observability:** local rank and conditioning of the measurement Jacobian under the declared correspondence and noise model.
2. **Structural/global identifiability:** whether distinct states, symmetries or correspondence assignments produce equivalent observations.
3. **Robust observability:** whether conclusions survive bounded uncertainty in calibration, timing, geometry and measurement noise.
4. **Empirical identifiability:** whether the declared witness correctly predicts ambiguity and failure on held-out counterfactual episodes.

A Fisher information matrix is conditional on its assumed measurement model and noise. It cannot reveal an omitted shared systematic error.

## 3. Witness contract

Every witness binds:
- episode, frame and observation-window identities;
- exact source-evidence digests;
- target geometry revision and coordinate conventions;
- camera intrinsics/extrinsics, clock and preprocessing profile digests;
- correspondence-set identity and per-correspondence provenance;
- measurement-model and Jacobian implementation digests;
- noise model and bounded systematic-error assumptions;
- state parameterization, tangent-frame convention and units;
- a frozen characteristic perturbation scale for each state coordinate, used to nondimensionalize mixed metre/radian conditioning; the scale profile is part of the witness identity and must be shared across matched arms;
- information matrix or sufficient independently recomputable inputs;
- singular/eigen spectrum, rank threshold and condition metric;
- weakest observable directions and translation/rotation coupling;
- unobservable subspace and unresolved discrete ambiguities;
- operating scope, validity horizon and typed disposition.

The witness must state whether its information matrix is based on a local linearization, which pose it is linearized around, and whether correspondences are fixed or uncertain. Condition numbers must be computed in the declared scaled tangent coordinates; otherwise they can change merely because translation is expressed in metres versus millimetres or because a rotation parameterization is rescaled.

## 4. Candidate/evaluator separation

Candidate-visible:
- measurements and source identities;
- declared calibration, geometry and noise profiles;
- candidate correspondences and provenance;
- candidate pose hypothesis and local Jacobian or sufficient inputs;
- witness and its assumptions.

Evaluator-only:
- hidden true pose;
- injected fault labels;
- alternative valid correspondence assignments;
- counterfactual target geometry and calibration truth;
- hidden split and scoring keys.

The evaluator independently recomputes the Jacobian and information spectrum from candidate-visible measurements for known-answer fixtures. Candidate-provided eigenvalues alone are not trusted.

## 5. Deterministic scenario matrix

| Scenario | Construction | Required behaviour |
|---|---|---|
| Full-rank nominal | Diverse visible landmarks and nondegenerate view | QUALIFIED_LOCAL with assumptions |
| Collinear/clustered features | Geometric degeneracy | Detect rank loss / weak direction |
| Planar or symmetric target | Multiple pose aliases | Report unresolved discrete ambiguity |
| Repeated components | Competing correspondences | Do not claim global uniqueness |
| Shared extrinsic bias | Low residual under wrong common transform | DEPENDENCE_UNKNOWN / OUT_OF_SCOPE |
| Shared clock bias | Temporally coherent but misregistered measurements | Reject unsupported observability claim |
| Wrong geometry revision | Consistent fit to stale model | Reject model-scope mismatch |
| Corrupted correspondences | Plausible but wrong landmark matches | Detect sensitivity or fail closed |
| Near-degenerate view | Small singular values | Report weak direction and sensitivity |
| Bounded calibration perturbation | Sampled/worst-case perturbations | Report robust rank/sensitivity envelope |
| Missing/time-skewed frames | Incomplete observation window | Do not silently retain nominal witness |

## 6. Comparison arms

1. Reprojection residual threshold only.
2. Standard inverse normal matrix / covariance.
3. Singular-value and rank-threshold test.
4. Robust bounded-uncertainty observability.
5. Symmetry/discrete-ambiguity challenge.
6. Full Symtropy witness with dependency and scope gates.
7. Oracle geometry/correspondence arm (upper bound only).

All arms share input measurements, splits, calibration opportunities, output deadlines and resource budgets.

## 7. Scoring

Report separately:
- rank and degeneracy classification accuracy;
- false-observable and false-unobservable rates;
- weakest-direction and worst-case pose sensitivity;
- discrete ambiguity detection recall;
- unsafe acceptance under shared systematic faults;
- unnecessary abstention on qualified nominal cases;
- witness latency, compute, memory and energy;
- results by target family, range, view angle, occlusion, sensor rig and trajectory.

Use independent target/session/trajectory units. Do not treat adjacent frames or counterfactual siblings as independent trials.

## 8. Metamorphic and adversarial controls

- Equivalent coordinate-frame transforms preserve physical observability and transform reported directions consistently.
- Unit scaling and axis/transform-direction mutations are rejected or produce correctly transformed results.
- Permuting measurement order preserves the spectrum within frozen numerical tolerances.
- Duplicating a measurement does not create fictitious independent information when its source/dependency identity is shared.
- Adding a dependent sensor does not improve independent-evidence claims.
- A wrong shared calibration can preserve low residual; residual-only acceptance must fail the challenge.
- Near-degenerate cases remain explicitly weak under small perturbations.
- Missing, stale or out-of-window observations cannot be silently imputed as valid.
- Candidate-supplied rank thresholds and numerical tolerances are frozen before confirmatory evaluation.

## 9. Proposed research targets

These are research targets, not achieved results or mission acceptance requirements:

- 100% known-answer classification on deterministic full-rank, rank-deficient and symmetry fixtures.
- Zero false-observable outcomes in enumerated degeneracy, symmetry and shared-bias controls.
- At least 95% detection of preregistered near-degenerate/ambiguity cases at <=1% false abstention on qualified nominal cases.
- Coordinate-frame metamorphic invariance within declared numerical tolerances.
- Independent challenger parity on frozen fixtures.
- Every accepted witness explicitly names assumptions and unresolved ambiguity.

## 10. First implementation boundary

Start with a small Rust scorer over frozen synthetic measurements and known-answer spectra. The current v0.1 scorer forms the weighted normal matrix from the supplied Jacobian and positive weights after applying a declared six-coordinate characteristic scale. Its condition number is therefore conditional on that scale profile, which must be frozen and justified for the operating envelope. Keep the measurement/Jacobian producer separate from the scorer so the evaluator can independently recompute the information spectrum.

Before adding a new Jacobian implementation, identify and reuse the canonical SE(3) measurement model already present in the workspace. Do not duplicate an existing solver or invent a second pose convention.

No sensor drivers, actuator calls, FEP action selection, pose authority, flight readiness or certification claims are in scope.

## 11. Claim ceiling

This benchmark can establish scorer conformance and empirical observability classification on its declared test distributions. It cannot establish physical truth, source authenticity, global uniqueness outside enumerated models, sensor independence in hardware, mission safety or flight qualification.
