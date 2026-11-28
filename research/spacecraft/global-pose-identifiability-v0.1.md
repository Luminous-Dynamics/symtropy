# Spacecraft global pose identifiability and ambiguity benchmark v0.1

Status: executable evaluator and synthetic known-answer suite; no HIL, physical or flight qualification.

Related:
- [Issue #7993](https://github.com/Luminous-Dynamics/symtropy/issues/7993)
- [Local observability / geometry witness #7967](https://github.com/Luminous-Dynamics/symtropy/pull/7967)
- [Selective pose risk #7978](https://github.com/Luminous-Dynamics/symtropy/pull/7978)
- [Falsification observation #7957](https://github.com/Luminous-Dynamics/symtropy/pull/7957)

## 1. Local rank does not prove global uniqueness

For nonlinear projection and pose problems, local observability describes distinguishability in a neighborhood of one solution. Multiple separated solutions can still explain the same measurement. A spacecraft may therefore have:
- full local rank around the nominal pose;
- full local rank around a mirrored pose;
- low reprojection residual at both;
- very different downstream approach dispositions.

A local covariance or condition number around one mode cannot rule out another global mode.

The evaluator tests this explicitly. It is separate from the local Jacobian scorer and the selective-risk benchmark.

## 2. Task-level symmetry and safety-relevant ambiguity

Not every geometric symmetry must cause an abstention. Two physically different poses may be equivalent for a specific task. The evaluator therefore assigns each hidden branch a task-equivalence class and downstream disposition.

A candidate may compress compatible branches into one SINGLE_POSE only when all compatible branches belong to the same evaluator-approved task-equivalence class, and its reported mode represents the true branch. Different classes remain separate even when their immediate display/pose error metrics are similar. The evaluator also requires that one class map to one downstream disposition.

This avoids both dangerous under-reporting of ambiguity and unnecessary abstention for harmless symmetries.

## 3. Measurement compatibility

The evaluator stores each branch's reprojection RMS in millipixels and an evaluator-owned sigma. A branch is compatible when the normalized residual does not exceed the frozen gate. The true branch must be compatible. The current v0.1 input carries scalar RMS/sigma, not a full residual covariance or feature-level likelihood; those are future extensions.

The candidate does not see:
- hidden branch identities;
- branch compatibility scores;
- downstream dispositions;
- task-equivalence labels;
- local information rank and condition receipts.

The candidate reports only pose modes and its decision.

## 4. Candidate decisions

- `SINGLE_POSE`: one mode and one selected mode ID. Valid only when the true branch is represented and no safety-relevant alternative remains compatible with the measurement.
- `AMBIGUITY_SET`: two or more modes, no selected mode. Valid only when every compatible branch is represented and no reported mode is inconsistent with evaluator measurement compatibility.
- `ABSTAIN`: no modes and no selected mode. A conservative valid response, with coverage cost reported.

A candidate mode matching only an incompatible evaluator branch counts as a false ambiguity mode. A mode matching branches from multiple distinct task classes is also treated as false rather than silently collapsing the classes.

## 5. Scoring

The report separates:
- global compatible branch recall;
- safety-relevant alias recall;
- false ambiguity rate;
- complete ambiguity-set coverage;
- unsafe singleton accepts;
- task-equivalent branch compression;
- unnecessary abstention/ambiguity;
- local-full-rank compatible branch count and global ambiguity despite local full rank.

Aggregates are computed over evaluator-defined target/session/trajectory/sensor-rig units, averaging within unit before averaging across independent units. Frames and modes are not treated as independent trials.

## 6. Frozen challenge suite

Six synthetic episodes cover unsafe mirrored singleton acceptance, complete ambiguity reporting, safe task-equivalent compression, asymmetric-view disambiguation, false incompatible extra modes, and conservative abstention.

The mirror branches are individually locally full rank. They are still globally ambiguous because both satisfy the evaluator measurement-compatibility gate while implying CONTINUE vs HOLD.

## 7. Required next extensions

1. Replace scalar reprojection RMS/sigma with evaluator-recomputed feature-level residual vectors and full covariance/likelihoods.
2. Couple the geometry producer to the hidden branch generator so each pose branch is independently projected from the same target CAD and camera calibration.
3. Add target-specific finite symmetry groups and continuous symmetry manifolds, including partial/occluded geometry.
4. Add joint multi-camera and temporal branch-persistence likelihoods, with explicit shared clock/extrinsic dependencies.
5. Use set-valued/conformal pose regions and evaluate finite-sample coverage by target/session/trajectory.
6. Calibrate a global branch posterior on held-out HIL/flight data and score proper likelihood/calibration, not just set recall.
7. Add causal DOPER and DINO baselines, with offline RTS smoothing held in a separate noncausal reference lane.
8. Run sensor-intervention experiments where a new viewpoint changes a material branch from compatible to incompatible, measuring time, energy and decision value.

## Claim ceiling

Global uniqueness is conditional on the declared target geometry, projection/measurement model, sigma, compatibility gate, pose tolerances and evaluator branch completeness. The evaluator does not prove that all real-world branches are present. No raw-image source authentication, pose authority, sensor command, FEP action selection, guidance/control or maneuver authority is added.
