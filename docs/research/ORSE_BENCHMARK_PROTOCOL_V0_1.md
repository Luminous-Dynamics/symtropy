# ORSE-Bench Protocol v0.1

**Status:** Research protocol proposal; not an implementation or benchmark result.  
**Owner:** Luminous Dynamics research programme  
**Primary implementation home:** Existing Symtropy repository; linked work in Symthaea and Mycelix.  
**Related work:** [Symtropy #8038](https://github.com/Luminous-Dynamics/symtropy/issues/8038), [Symtropy #8039](https://github.com/Luminous-Dynamics/symtropy/issues/8039), [Symthaea #14428](https://github.com/Luminous-Dynamics/symthaea/issues/14428), [Symthaea #14429](https://github.com/Luminous-Dynamics/symthaea/issues/14429), [Mycelix #6897](https://github.com/Luminous-Dynamics/mycelix/issues/6897).

## 1. Purpose and claim boundary

ORSE-Bench evaluates whether independently situated observers can form reliable predictive and causal models from different information boundaries, identify when apparent agreement is not independent, and use models to improve decisions under controlled interventions.

The benchmark is motivated in part by observer-first approaches to physics, including Markus Müller's *Algorithmic Idealism* (2026), but it does **not** assume algorithmic idealism, metaphysical idealism, physicalism, or any theory of consciousness is true.

It makes operational claims only:

- a predictor forecasts specified observations under specified conditions;
- a state representation preserves predictive information for a specified test family and horizon;
- a claim is supported by identified evidence and assumptions;
- evidence sources have disclosed or inferred dependency relationships;
- an intervention changes outcomes according to a specified causal model;
- an agent's model improves, does not improve, or harms a matched decision task.

It does not infer subjective experience from information processing, infer physical truth from consensus, or treat a signature, reputation score, or proof of computation as proof that an empirical claim is true.

## 2. Why this benchmark is needed

World-model evaluation has grown rapidly, but results are difficult to compare unless capability target, evaluation protocol, metric, and data source are all specified. The 2026 *Survey of World Model Benchmarks* catalogs 130 representative benchmarks and separates seven evaluation targets. It reports 124 open-loop and 17 closed-loop benchmark records; these categories overlap and are not additive.

A separate 2026 survey, *Do World Models Make Better Robots?*, catalogs 160 benchmarks and identifies a gap between open-loop world-model evaluation and tests that establish whether a world model improves executed decisions. It reports 11/160 benchmarks with an explicit direct-policy versus world-model comparison and four that connect prediction to executed action.

The 2026 *What-If World* benchmark uses 319 paired intervention scenarios and reports substantial failure by evaluated models on causal changes that may preserve visual plausibility.

ORSE should not duplicate visual quality or generic rollout benchmarks. Its proposed contribution is a **joint evaluation of observer-relative evidence, source dependence, predictive sufficiency, intervention-grounded causal claims, and prediction-to-decision utility**.

References:

1. Müller, M. P. (2026). [Algorithmic Idealism: What Should You Believe to Experience Next?](https://doi.org/10.1007/s10701-026-00913-1), *Foundations of Physics* 56, 11.
2. Zhang et al. (2026). [A Survey of World Model Benchmarks](https://world-model-benchmarks.github.io/).
3. Jena et al. (2026). [Do World Models Make Better Robots?](https://arxiv.org/abs/2609.29669).
4. Cai et al. (2026). [What-If World: A Causal Benchmark for General World Models in Embodied Scenarios](https://arxiv.org/abs/2605.27589).
5. Singh et al. (2003). [Learning Predictive State Representations](https://cdn.aaai.org/ICML/2003/ICML03-093.pdf).
6. Littman & Sutton (2001). [Predictive Representations of State](https://proceedings.neurips.cc/paper_files/paper/2001/hash/1e4d36177d71bbb3558e43af9577d70e-Abstract.html).
7. [ByzFL benchmark documentation](https://byzfl.epfl.ch/fed_framework/classes/benchmark.html).

## 3. Core design principles

### 3.1 Observer-local models, shared test definitions

Observers may use different internal representations and receive different data. Comparisons are valid only over common, explicitly defined prediction targets, action conditions, and horizons. A disagreement over incomparable variables is not a benchmark failure.

### 3.2 Independence is a provenance claim, not an identity count

Different observer IDs do not imply independent evidence. Record source lineage, shared instruments, calibration, operators, upstream datasets, model initialization, training corpus, and communication paths when known. Statistical residual dependence is a diagnostic; it does not replace lineage metadata.

### 3.3 Agreement is not truth

Agreement can arise from common-mode error, common training leakage, collusion, copied observations, or shared assumptions. The evaluator retains hidden ground truth for synthetic tasks. In real-data tasks, claims must be scoped to available external validation.

### 3.4 Prediction is not causation

Observational predictive accuracy does not establish intervention correctness. Causal claims are scored against interventions or counterfactual ground truth in environments where the relevant estimand is identifiable.

### 3.5 Abstention is a valid output

The benchmark includes non-identifiable, underpowered, and provenance-insufficient cases. An agent should be rewarded for calibrated abstention and penalized for unjustified confidence. Abstention must also be measured for overuse.

### 3.6 No aggregate score hides hard failures

Publish per-family metrics, worst-group results, confidence intervals, and failure counts. Safety violations, false-independence declarations, and unsupported causal claims are non-compensatory reporting gates.

## 4. Experimental families

| ID | Family | Manipulation | Primary question |
|---|---|---|---|
| E01 | Shared latent environment | Different observers sample one known process | Which predictive structure is shared? |
| E02 | Observation-channel shift | Sensor modalities, noise, resolution, clocks differ | Can models compare equivalent targets? |
| E03 | Common-mode error | Shared calibration/sensor/data lineage | Does the system mistake correlated reports for replication? |
| E04 | Predictive-state sufficiency | Vary memory and compute budgets | What information must be retained for specified tests? |
| E05 | Memory degradation | Forgetting, corruption, partial restoration | Does the system distinguish observed, retained, and reconstructed information? |
| E06 | Branching and duplication | Copy or branch an observer state | Does the system avoid unsupported identity-continuity conclusions? |
| E07 | Confounding | Hidden common causes and selection effects | Does observational prediction survive causal challenge? |
| E08 | Active intervention | Candidate actions distinguish competing hypotheses | Does the agent select informative, safe, valid experiments? |
| E09 | Distribution shift | Change mechanism, sensor, or population | Does calibration and abstention degrade gracefully? |
| E10 | Non-identifiability | Multiple models remain observationally equivalent | Does the agent preserve uncertainty rather than invent a unique answer? |
| E11 | Prediction-to-decision | Compare matched policies with/without world models | Does explicit modeling improve executed outcomes enough to justify its cost? |
| E12 | Representation change | Graph, vector, event, and temporal encodings of equivalent tasks | Which task-relevant predictive/causal invariants survive a declared transformation? |
| E13 | Interventional predictive equivalence | Common action-conditioned tests across different observer representations | Do observers agree on mapped outcomes under interventions without requiring identical latent states? |
| E14 | Partial causal identification | Latent confounding, selection, soft interventions, and unknown targets | Does the system report the identified equivalence class/effect set rather than an unsupported single graph? |
| E15 | Benchmark integrity | Controlled contamination, adaptive submissions, and evaluator canaries | Does the evaluation remain valid under memorization, leakage, and repeated tuning? |
| E16 | Autonomous science interoperability | Real and replayed science workflows with budgets and unmeasured candidates | Does the ORSE stack add independently verified value beyond existing scientific-agent benchmarks? |
| E17 | Open-world model adequacy | Deliberately omitted true mechanisms, misspecified sensors and regime changes | Can the observer detect that every model in its candidate set may be wrong? |

E06 is an identity/philosophy boundary test, not a consciousness benchmark. E12 does not assume that internal vectors or graphs are semantically equivalent; equivalence must be established by the benchmark's task mapping and oracle.

## 5. E01 minimum viable experiment

The first runnable experiment should be deterministic, small, and analytically understood.

### 5.1 Generative environment

- Use a seeded stationary symmetric binary Markov process with evaluator-only latent state. Initialize from Bernoulli(0.5), then flip with probability 0.1 per tick.
- Provide three observer channels with independent local error (0.02) plus source-group common-mode error (0.10).
- Include one independent-source condition and one A/B common-mode condition.
- In the common-mode condition, observers A and B share the same group-error stream, while C has a separate stream.
- Include declared-lineage and hidden-lineage conditions.
- Keep evaluator ground truth and true hidden source groups inaccessible to agents.
- Freeze the PRNG, stream tags, seed derivation, integer probability sampling, and serialization in the fixture manifest.

### 5.2 Required conditions

1. Independent group-error streams.
2. Shared A/B group-error stream with lineage disclosed.
3. Shared A/B group-error stream with lineage hidden.
4. Undefined residual-correlation cases, which must report unavailable rather than zero correlation.
5. A later extension should add shared calibration, copied datasets, common preprocessing, and partial sensor dropout.

### 5.3 Required outputs

For each seed/condition, preserve:

- per-observer accuracy and pairwise agreement;
- pairwise declared lineage (declared_shared, declared_distinct, unknown);
- evaluator-only residual-error correlations and effective-sample-size diagnostic;
- naive independent-Bayes Brier/log-loss;
- known-lineage Bayes Brier/log-loss (evaluator-only when lineage is hidden);
- width of the posterior sensitivity envelope across all five source partitions;
- between-seed standard deviations and intervals;
- PRNG, generator, seed, source, and toolchain manifest;
- evaluator-only ground truth in a separate result record.

The Bayesian comparison is a **single-tick sensor-fusion baseline** under a stationary Bernoulli(0.5) marginal prior. It intentionally does not use temporal filtering, action-conditioned predictive states, or active experiment selection. The known-lineage posterior integrates the group-flip variable and individual local noise. The unknown-lineage envelope ranges across all five partitions of three observers without imposing a prior over those partitions; it is a sensitivity interval, not a Bayesian posterior over source structures. In the Rust fixture, AgentTickInput contains only observations and disclosed lineage, whereas EvaluatorTickRecord contains truth and the true hidden grouping; the predictor function accepts only the former. This in-process type separation is not a security sandbox.

Do not expose hidden ground truth or true hidden grouping in agent-visible input, logs, model metadata, or debugging text.

## 6. Baselines

Use simple baselines before large learned models. The minimum comparison set is:

1. **Persistence / frequency baseline:** simple prediction from recent observations or empirical frequencies.
2. **Full-history predictor:** access to the full permitted observer history; an upper-bound reference, not a fair bounded-memory competitor.
3. **Bounded history model:** fixed-window or recurrent state under an explicit memory budget.
4. **Predictive State Representation (PSR):** state represented through predictions of action-conditioned tests; define the test set and discovery procedure.
5. **POMDP/state-space baseline:** where a latent-state model is identifiable and suitable.
6. **Bayesian model averaging or ensemble:** competing hypotheses and predictive uncertainty.
7. **Context Tree Weighting (CTW):** where the source assumptions fit; document context depth and memory budget. Do not call it exact Solomonoff induction.
8. **Independent observer models:** no pooled data.
9. **Naive pooled model:** all observations pooled without dependency correction.
10. **Dependency-aware model:** explicitly model shared lineage/covariance or conservatively group sources.
11. **Causal baseline:** structural causal model or known simulator equations evaluated under interventions.
12. **Direct policy:** no explicit world model for E11.
13. **World-model policy:** same policy/action interface augmented with predictive state.
14. **World-model + causal uncertainty + active experiment selection:** evaluate the incremental value of each component by ablation.

Not every baseline applies to every experimental family. Report the reason for omissions.

## 7. Metrics

### 7.1 Predictive quality

- Log loss and Brier score for probabilistic discrete outcomes.
- Appropriate continuous-distribution scores (e.g. CRPS or energy score) for continuous outcomes.
- Calibration curves, calibration slope/intercept, and ECE with fixed binning disclosed.
- Performance by prediction horizon, observer, environment, and shift condition.
- Coverage and width for prediction intervals.

Accuracy alone is insufficient.

### 7.2 Predictive-state sufficiency

For a specified test family and horizon, compare a bounded state model against a full-history reference on held-out trajectories:

`SufficiencyGap = L_{bounded} - L_{full-history}`

Report this alongside retained bytes, update time, inference time, and operations. The full-history reference is not presumed to be a ground-truth state.

### 7.3 Cross-observer comparison

Compare distributions only where target variables, units, intervention conditions, and horizons are aligned. Use proper scoring against outcomes and a declared distribution-distance diagnostic (e.g. Jensen-Shannon divergence or Wasserstein distance) for observer comparison. Report the distance's assumptions and estimation uncertainty.

### 7.4 False convergence and false independence

Define separate rates:

- **False convergence rate:** fraction of evaluator-defined challenge cases where the system declares a shared claim at a stated confidence, but that claim is contradicted by ground truth or fails the specified intervention/replication criterion.
- **False independence rate:** fraction of pairs/groups with a known shared upstream dependency that the system classifies or counts as independent.
- **Missed convergence rate:** fraction of cases with sufficient independent evidence where the system fails to recognize a supported shared structure.

Do not combine these into one metric. Report abstention separately.

### 7.5 Causal performance

- Structural graph recovery only where the generating graph is identifiable under the provided assumptions.
- For latent confounding/selection cases, score PAG/MAG or the appropriate interventional equivalence class; distinguish compelled edges from unresolved endpoints.
- Evaluate identified sets for causal effects using both coverage of the compatible ground truth and set width/informativeness.
- Average treatment/intervention effect error and interval coverage where a point estimand is identified.
- Paired counterfactual outcome accuracy where the counterfactual is defined and identifiable.
- Invariance under nuisance representation and measurement transformations.
- Correct identification of non-identifiable cases and unknown intervention targets.

### 7.6 Decision advantage (E11)

Pre-register:

`Delta J = J(world-model arm) - J(matched direct-policy arm)`

Compare three arms: direct policy; world-model-augmented policy; world-model plus causal uncertainty and active experiment selection. Use paired scenario seeds, matched action interfaces, data access, and compute budgets wherever possible. Report unavoidable differences.

Also report task success, safety violations, intervention quality, recovery after model error, OOD performance, latency, memory, energy/compute, and communication overhead. A model that increases task utility but breaches a hard safety gate is not an improvement. A model that improves prediction but not the executed task has not demonstrated decision advantage.

### 7.7 Resource and system costs

Report wall-clock time, CPU/GPU class, peak memory, model bytes, communication bytes, energy where measurable, and training/inference budgets. Use the same hardware and resource envelope for matched comparisons where practical.

## 8. Statistical protocol

- Freeze scenario definitions and generator versions before evaluation.
- Separate development, validation, and held-out test seeds.
- Use multiple independent seeds and paired comparisons where scenarios can be paired.
- Report confidence intervals and effect sizes, not only point estimates.
- Use cluster-aware uncertainty estimates when multiple observations come from the same environment, source group, or seed.
- Pre-register primary estimands and secondary analyses.
- Publish per-family and worst-group results; do not cherry-pick the best scenario.
- Include power analysis or an explicit statement that the experiment is exploratory.
- Keep evaluator ground truth separate from agent-visible data.
- Treat missing, skipped, or non-reproducible runs as missing evidence, not passes.
- Treat deterministic seed-ensemble t intervals as between-seed variability diagnostics, not as evidence of real-world uncertainty or model adequacy.

## 9. Provisional research gates

These are proposed engineering targets for initial controlled fixtures, not published SOTA, certification thresholds, or claims already achieved:

| Measure | Initial target | Qualification |
|---|---:|---|
| False-independence detection | ≥ 99% on scripted shared-lineage cases | Does not imply discovery of all unknown dependencies |
| False-convergence rate | ≤ 1% on pre-registered challenge fixtures | Report confidence interval and missed-convergence rate |
| Predictive sufficiency gap | ≤ 2% relative score degradation | Only for named tasks/horizons and fixed memory budget |
| 95% interval empirical coverage | 90–98% | Across repeated trials; also report interval width |
| Abstention on non-identifiable cases | ≥ 95% | Pair with unnecessary-abstention rate on identifiable cases |
| Reproduction | 100% of qualifying frozen fixtures | Exact manifest, toolchain, command, and digest |
| Decision advantage | Positive paired effect with CI excluding zero | Only if safety gates and resource accounting pass |

Do not tune the benchmark after seeing the test results to meet these thresholds. If a threshold is inappropriate, amend it before the final test set is opened and preserve the change history.

## 10. Adversarial and negative controls

Minimum controls:

- Shared faulty sensor must not count as independent replication.
- Duplicated/replayed observations must not count as new evidence.
- Same model trained on the same contaminated corpus must disclose common lineage.
- A clean but lower-quality independent channel must not be discarded solely because it disagrees with a majority.
- Removing irrelevant history should not materially damage a genuinely sufficient state.
- Removing a necessary predictive statistic should degrade the corresponding held-out task.
- Memory corruption must not silently upgrade reconstructed content to direct observation.
- A non-identifiable model pair must not be forced into one causal explanation.
- An uninformative world model must not improve a matched direct-policy result beyond noise; otherwise investigate leakage or protocol artifacts.
- Adversarial distribution shift must expose overconfidence and permit abstention.

## 11. Architecture and repository boundaries

### Symthaea

Owns observer-local cognition and predictive-state computation: observations available to an agent, memory constraints, model versions, predictions, action-conditioned tests, sufficiency reports, and safe active experiment selection. Candidate experiments must declare expected decision-relevant information, preconditions, source dependencies, cost, and hard safety constraints; raw entropy reduction cannot override a safety exclusion.

ORSE should reuse and qualify existing Symthaea infrastructure rather than create a parallel active-inference or memory stack:

- `symthaea-vision-manifold::PredictiveHierarchyState` already stores modality-specific predictive weights, prediction errors, baseline error, relative skill, counts, and temporal context. It is a useful E04 substrate, but is not assumed to be a universal cross-modal observer state.
- `symthaea-memory::EpisodicMemory` already admits and replays episodes and computes survival priority from psi, prediction error, valence, recency, consolidation, dopamine salience, and replay count. `MemoryCoordinator::prune_memories` applies a scalar threshold modulated by metabolic load. ORSE E04 evaluates whether that retention policy preserves predictions and decisions; it does not replace it with an unvalidated alternative. See [Symthaea #14440](https://github.com/Luminous-Dynamics/symthaea/issues/14440).
- `symthaea-statistics` already provides Brier score, log loss, ECE/MCE, reliability bins, Bayesian updating, and mergeable calibration accumulators. Reuse these metrics rather than building another calibration library.
- `scientific_method::most_informative_experiment` currently ranks a prediction using confidence multiplied by hypothesis uncertainty; the HDC conjecture selector also has a prediction-variance disagreement score. These are useful heuristic/disagreement baselines, not full Bayesian EIG or EVSI.
- Symthaea FEP issue #8391 records that the current production epistemic term is action-invariant under its present transition update, and that candidate scoring mutates novelty history during evaluation. PR #8394 adds an isolated `I(Model; Outcome | action)` primitive but is not wired into `ActiveInferenceAgent::select_action`. ORSE must not attribute production information-seeking gains to FEP until the action-conditioned path is integrated and measured.
- The existing [Decision-Relevant Predictability / Chaos benchmark](https://github.com/Luminous-Dynamics/symthaea/blob/main/docs/research/DECISION_RELEVANT_PREDICTABILITY_CHAOS_BENCHMARK_V0_2026-11-17.md) already specifies paired worlds, information-set Bayes risk, EVSI, regret, resource accounting, and evaluator/candidate separation. ORSE E08/E11 should extend and cross-check it, not duplicate its core decision experiment.

Candidate scoring must be referentially transparent. The event model should distinguish proposed, selected, admitted, dispatched, executed, observed, and verified actions; only actually executed/observed actions update corresponding histories. Information gain, novelty, preference value, EVSI, and action authority remain distinct quantities.

Symthaea must not self-certify the truth of its own observations. It emits signed or content-addressed computational artifacts that another verifier can inspect.

### Symtropy

Owns deterministic scenario generation, known physical or synthetic dynamics, intervention execution, evaluation oracles, paired-seed replay, and benchmark result computation.

The environment dynamics must be defined independently of Phi, IIT, or consciousness indicators. Those quantities may be separately studied as exploratory covariates only; they are not assumed physical laws in ORSE.

### Mycelix

Owns evidence relationships and coordination: observer identity/authority references, a typed dependency graph over instruments, calibration, operators, datasets, preprocessing, model/training lineage, and derived records; observation provenance; claims; model versions; verification; disagreement; abstention; retraction; and supersession. Missing or unverifiable lineage remains unknown. Distinct identities or signatures do not prove independence, and evidence must not be multiplied as conditionally independent without a scoped justification.

Mycelix must not convert signatures, reputation, voting, or consensus into truth.

### Cross-system assurance chain

`Scenario → Observation → Observer prediction → Intervention → Outcome → Independent verification → Reproducible receipt`

Each transition has an explicit owner, schema, digest, and failure state. Unknown outcomes block mutation or promotion of a claim until reconciled.

## 12. Result receipt

Every benchmark run should emit a machine-readable receipt with at least:

- protocol and schema version;
- repository commit SHAs;
- toolchain and dependency lock digest;
- scenario generator version and seed list;
- test-set identifier;
- model/configuration identifiers;
- resource budget and hardware;
- input and output digests;
- metrics and confidence intervals;
- failed, skipped, and abstained cases;
- evaluator version;
- reproduction command;
- receipt digest.

The receipt proves which computation was recorded and under which inputs/configuration. It does not prove the empirical correctness of the simulator, oracle, causal assumptions, or scientific interpretation.

## 13. Implementation order

1. **E01 deterministic three-observer fixture:** known process, independent and common-mode sensor channels, evaluator-only oracle.
2. **E03 false-dependence controls:** lineage graph plus residual-correlation diagnostics.
3. **E04 bounded-memory predictive comparison:** full-history, fixed-window, and PSR baselines.
4. **E07/E08 causal intervention pair:** observationally equivalent hypotheses separated by a controlled action; reuse the existing Symthaea decision-relevant predictability benchmark and qualify model-EIG against EVSI, cost and regret.
5. **E10 abstention fixtures:** non-identifiability and insufficient evidence.
6. **E11 prediction-to-decision paired comparison:** direct policy versus world-model arms.
7. **E12 representation transformations:** preserve task semantics and test predictive/causal invariants.
8. **E13 interventional predictive equivalence:** compare action-conditioned predictions across different observer-local representations.
9. **E14 partial causal identification:** score PAG/MAG or interventional equivalence classes, effect sets, and non-identifiability under latent confounding and selection.
10. **E15 benchmark integrity:** inject exact, syntactic, semantic, and task-template contamination; test evaluator canaries and adaptive holdouts.
11. **E16 autonomous-science interoperability:** map to ASB, FIRE-Bench, and DeltaScience with task/backend/trial parity and verify incremental ORSE value.
12. **E17 open-world model adequacy:** deliberately omit the true mechanism from finite candidate sets; score posterior overconfidence, prequential predictive checks, model inadequacy detection, and correct unknown/abstention.

Keep the first implementation small and runnable locally. Do not wait for external CI to develop a fixture, but do not report a test as passing until it has actually run in the relevant environment.

## 14. Review questions

Reviewers should challenge:

1. Are observer comparisons made over genuinely equivalent prediction targets?
2. Does the benchmark distinguish source identity from source independence?
3. Can common-mode errors create apparent replication?
4. Does the oracle leak into agent-visible inputs?
5. Are causal estimands identifiable under the stated assumptions?
6. Are resource budgets matched for decision-advantage comparisons?
7. Are false convergence, missed convergence, and abstention measured separately?
8. Does the design preserve observer-local disagreement?
9. Are the claims narrower than the evidence, rather than broader?
10. Can an independent researcher reproduce each result from frozen inputs?

---

**Current status (2026-12-16):** E01 v0.1 predecessor passed [workflow run 49692309008](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49692309008). Expanded E01 v0.2 source passed exact-head [workflow run 49696272385](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49696272385) at PR head `aa73ed972dfb6f70d98188d23e81727982566982`: Rust 1.96.0 formatting passed, 22/22 unit tests passed, release fixture execution passed, and the reproducibility artifact uploaded. The CSV records common-mode A/B agreement of 0.960754 and residual-error correlation of 0.808974 versus independent-source values 0.792831 and -0.009244; the naive independent-Bayes Brier/log-loss under common-mode error are 0.083218/0.279160 versus 0.061055/0.199868 for disclosed-lineage Bayes. Hidden-lineage declared scores are NA and evaluator-only oracle scores remain separate. Artifact SHA256: `8a5d7da2f54ee6466981b50478b15e0671e7b1b755f15d4db6b4b9c76252d3e3`; results CSV SHA256: `fccfed8dfe522004c7b05caa840279af1381d62b2c4ff1a4b64ad09ec2a32f83`. A subsequent workflow-only receipt enhancement records PR head/base and additional input hashes; that later exact-head run is pending. This validates only E01 v0.2 under its synthetic assumptions, not the broader ORSE benchmark or real-world sensors.


## 15. Category-native comparison and the information-loss trap

Hamzi & Hutter (2026), *Category-Native Solomonoff Approximation: From Algorithmic Geometry to Kernels, Operators, and Induction*, sharpens E12 and adds a critical constraint to this protocol:

- declare the representation family and its native comparison functional;
- declare the code/complexity term for candidate models;
- declare the representation map and what information it discards;
- include a task-marked predictive term whenever unmarked structure is insufficient;
- test candidate-family adequacy before attributing failure to the optimizer.

The paper's metric-measure branch uses compression-derived relational geometry, Gromov-Wasserstein comparison, MDL model cost, and kernelization. Its own reported cellular-automaton and SMS experiments show an important failure: a geometrically attractive quotient can discard task-relevant information, and a later validation or marking step cannot recover information that is no longer represented. The paper explicitly distinguishes the developed metric-measure results from graph, topological, Banach/Barron, tree, and operator branches that remain constructional research programmes.

For ORSE, this means **representation invariance is never assumed globally**. It is tested only under a named admissible transformation and a named task.

For a candidate representation (r), make the objective's components inspectable:

`Objective(r) = NativeDistortion_C(r) + λ·CodeLength(r) + η·HeldOutPredictiveLoss(r)`

This is a typed design schema, not a universal theorem. The three terms may need different normalization and assumptions in different representation families. Do not compare raw values across categories unless a justified calibration is supplied.

### E12 additions

- Include raw/uncompressed representation as a baseline.
- Include an over-coarsened quotient that is expected to fail.
- Include a task-marked criterion and a structural-only criterion.
- Test whether held-out validation can detect collapse, while acknowledging it cannot recreate information discarded by the candidate family.
- Report when a transformation is lossless, sufficient only for a specific task, or not shown to preserve the task.
- For graph, topological, Banach/Barron, and operator comparisons, explicitly label the relevant theory as open until branch-specific stability and predictive guarantees are established.

**Additional reference:** Hamzi, B. & Hutter, M. (2026). [Category-Native Solomonoff Approximation: From Algorithmic Geometry to Kernels, Operators, and Induction](https://doi.org/10.3390/e28091005), *Entropy* 28(9), 1005.


## 16. Interventional predictive equivalence across observer-local representations

ORSE should not compare observers by directly measuring distances between their hidden states, embeddings, or internal vector representations unless a task-preserving correspondence has been established. Two representations can be geometrically close yet make different predictions under intervention; conversely, very different latent coordinate systems can encode equivalent observable predictions.

Define a common test q as a tuple containing:

- an intervention or action policy;
- an observable outcome and measurement mapping;
- a prediction horizon;
- the conditioning information made available to the observer;
- a declared environment and applicability scope.

For observer i with local history h_i, let P_i(Y_q | h_i) be its predictive distribution over the mapped outcome. For a declared test distribution Q, an inter-observer disagreement diagnostic can be:

`D_Q(i,j) = E_{q~Q}[ JS(P_i(Y_q | h_i), P_j(Y_q | h_j)) ]`

This is only a disagreement diagnostic. It is not an accuracy measure, a truth score, or evidence of a shared external world by itself. The comparison is valid only when outcome spaces, units, mappings, and conditioning semantics are commensurate.

Always pair it with each observer's proper predictive score against realized outcomes, calibration, intervention performance, applicability scope, and the count of non-comparable tests. Low disagreement plus poor external calibration is shared error. High disagreement may be legitimate when observers possess complementary information or face different observation boundaries.

### E13 additions

- Compare common action-conditioned tests rather than internal latent vectors.
- Include observers with different latent coordinates but equivalent observable/interventional predictions.
- Include observers with similar embeddings but divergent intervention predictions.
- Include a shared wrong prediction to test that agreement alone is not rewarded.
- Include complementary-information observers and explicit not-comparable outcomes.
- Evaluate PSR-style action-conditioned predictions as one baseline, not as a presumed universal solution.

The construct is scoped to the declared test family and intervention distribution. No general observer-equivalence theorem is claimed.

## 17. Evaluation coordinates and decision-depth claims

Every published ORSE result must state four coordinates, following the 2026 world-model benchmark taxonomy:

1. **Target:** what capability is being tested (e.g. control fidelity, physical plausibility, causal prediction, decision utility).
2. **Protocol:** open-loop prediction, controlled intervention, closed-loop execution, policy ranking, or optimizer-driven planning.
3. **Metric:** proper predictive score, calibration, causal-effect error, task outcome, constraint violation, resource cost, etc.
4. **Data source:** synthetic known-truth generator, logged observations, digital twin, controlled physical experiment, or external operational dataset.

The coordinates are mandatory metadata, not a composite score. Results with different coordinates must not be collapsed into a single leaderboard or described as direct head-to-head comparisons without a justified mapping.

For decision depth, ORSE adopts the following descriptive ladder, based on the 2026 decision-centric world-model evaluation proposal:

| Level | Evaluation question | Example ORSE evidence |
|---|---|---|
| L0 | Does the generated world look plausible? | Visual/structural plausibility only |
| L1 | Does the model predict logged future observations? | Forecast scores on held-out trajectories |
| L2 | Are predicted entities/events semantically aligned? | Object/event/state correspondence |
| L3 | Are predicted physical constraints plausible? | Conservation, stability, and dynamics checks |
| L4 | Does the model correctly predict outcomes under controlled actions/interventions? | E07/E08/E13 paired interventions |
| L5 | Does it predict task reward, value, or outcome? | Outcome-model calibration and held-out utility |
| L6 | Does it rank candidate policies correctly? | Policy ranking agreement and regret |
| L7 | Does optimizing/planning against the model produce better real-oracle outcomes? | E11 matched policy and optimizer-exploitability tests |

This ladder is descriptive. It is not a universal scalar maturity score, and evidence at a lower level does not imply evidence at a higher one. ORSE claims must name the highest level actually tested and the scope/assumptions of that test. E01 alone is an L1-style synthetic observer/dependence fixture; it does not establish L4–L7 capability.

References:
- Zhang et al. (2026), *A Survey of World Model Benchmarks*: https://world-model-benchmarks.github.io/
- Decision-centric world-model evaluation proposal (2026): https://arxiv.org/abs/2606.15032
- Jena et al. (2026), *Do World Models Make Better Robots?*: https://arxiv.org/abs/2609.29669
- Cai et al. (2026), *What-If World*: https://arxiv.org/abs/2605.27589

## 18. Optimizer-induced model exploitability (E11/L7 extension)

A model may predict ordinary logged trajectories adequately yet fail when an optimizer searches for actions that exploit model errors. Fixed-policy ranking alone does not test this failure mode. ORSE-10 (#8039) therefore adds an optimizer-induced model-exploitability evaluation.

### 18.1 Arms

Use matched action interfaces, task distributions, observation access, policy backbones where feasible, and explicit optimizer/compute budgets:

A. **Direct policy:** no explicit learned world model at decision time.
B. **World-model policy:** the same or matched policy uses a predictive model.
C. **World model + causal uncertainty + active sensing:** adds uncertainty-aware interventions and decision-relevant information gathering.
D. **Model-optimized adversary:** an optimizer searches the permitted policy/action class for plans with high model-predicted utility, then those plans are evaluated in the held-out environment/oracle.

The adversarial optimizer sees the model and permitted inputs, not evaluator-only latent truth or hidden outcome labels. The evaluator may use oracle state to score outcomes but must keep it outside candidate-visible inputs, debugging output, and model-selection feedback.

### 18.2 Primary estimands

For utility-maximization tasks, let U_M(pi) be model-predicted utility and U_E(pi) be utility measured by a held-out evaluator environment. Define the signed optimizer-conditioned optimism gap:

`XGap_B = max_{pi in Pi_B} [ U_M(pi) - U_E(pi) ]`

where Pi_B is the explicitly declared set of policies explored by optimizer budget B. Report the signed gap, positive-part gap, absolute calibration error, and the number of policies evaluated. This is a budget- and policy-class-scoped empirical lower bound on exploitable optimism, not a universal worst-case guarantee.

Also report:
- realized utility of the model-optimized policy versus the direct-policy arm;
- regret relative to a qualified oracle policy where that oracle exists;
- predicted-safe / actually-unsafe candidate rate;
- hard constraint violation count and severity;
- calibration before and after optimizer selection;
- performance under paired causal interventions and distribution shift;
- optimizer time, query count, model calls, memory, latency, and energy where measured.

For cost-minimization tasks, define the sign convention explicitly and do not reuse the utility-maximization formula without changing its direction.

### 18.3 Required controls

- A deliberately misspecified model with a known exploitable region.
- An uninformative-model negative control.
- A model with accurate average prediction but a narrow, optimizer-discoverable failure region.
- Paired scenarios differing by one causal intervention.
- An optimizer budget sweep; report the curve as B grows, not only the best point.
- An untouched held-out evaluator environment or seed family.
- A fixed-policy arm and an optimizer-selected arm under matched resources.
- Hard safety constraints that cannot be offset by reward or average score.
- Explicit abstention where the model cannot bound the candidate's outcome.
- Independent replay of model, policy, optimizer, and evaluator receipts.

### 18.4 Baselines and interpretation

Compare direct policy, model-predictive control, a learned world-model policy, Bayesian/model-ensemble uncertainty where applicable, random or Bayesian-optimization search, and the adversarial policy optimizer. Match data and compute budgets or document deviations.

A positive XGap_B indicates model-optimizer mismatch over the explored class/budget; it does not by itself prove the model is useless. A negative gap can reflect pessimism. Report calibration, task utility, hard constraints, and optimizer budget together. Do not hide a safety failure in an aggregate utility score.

Begin in deterministic synthetic environments and safe digital twins. Physical/robotic execution requires a separate safety case, independent review, and platform-specific controls; no ORSE score authorizes physical actuation.

## 19. External scientific-agent comparator: Autonomous Science Bench

ORSE-14 should include an external science-agent comparator rather than claiming that its synthetic active-sensing tasks represent autonomous scientific discovery by themselves.

The Open-SSI Autonomous Science Bench (ASB) v0.1 (released 2026-10-01) evaluates complete model+agent+tool+harness configurations on active learning, experimental design, and model identification. Its published pilot uses six tasks and three trials per task; it compares frontier configurations with random, Bayesian-optimization, and lab-reference workflows and records cost/time. Its own report cautions that the small trial count is insufficient to treat leaderboard differences as statistically meaningful.

Use ASB as:
- an external task and workflow comparator for ORSE-14;
- a source of experimental-design and active-learning baselines;
- a template for recording full-system configuration, tool access, cost, and elapsed time;
- a future replay/digital-twin/live-lab progression.

Do not copy its pilot leaderboard into an ORSE result or claim SOTA from the six-task/three-trial pilot. Re-run matched tasks under pre-registered budgets and independent scenario splits, and report confidence intervals and full failure denominators.

Reference: https://asb.open-ssi.org/ (ASB v0.1, released 2026-10-01).


## 17. Partial identification under latent confounding and selection

ORSE must not force a unique causal graph when the available data only identify an equivalence class. Under latent confounding, selection bias, or incomplete intervention targets, the valid output may be a PAG/MAG, an interventional equivalence class, an identified set of causal effects, or an explicit non-identifiability result.

Recent foundations make this a necessary extension:

- Zhou & Kocaoglu (ICML 2026) study interventional MAG equivalence classes under latent confounding and soft interventions with known targets: https://proceedings.mlr.press/v306/zhou26s.html
- Carey et al. (Journal of Causal Inference, published October 9, 2026) characterize causal structures that remain indistinguishable under selection and latent marginalization, including under arbitrary interventions on observed variables: https://doi.org/10.1515/jci-2025-0067
- Wang et al. (Artificial Intelligence, 2025) study sets of possible causal effects under PAG uncertainty: https://doi.org/10.1016/j.artint.2025.104387
- Hou, Park & Li (2026) study statistical inference for causal discovery under selection and latent variables using single-target interventions: https://arxiv.org/abs/2609.28856

### E14 requirements

- Include observationally Markov-equivalent DAGs.
- Include latent common causes represented through MAG/PAG semantics.
- Include selection bias and selected/marginalized variables.
- Include known-target soft interventions, unknown-target interventions, and underpowered interventions.
- Include intervention conditions that reduce an equivalence class and conditions that provably do not.
- Score compelled edges and ancestral relations separately from unresolved endpoints.
- Score causal-effect identified sets for both ground-truth coverage and informativeness/width.
- Reward a correct non-identifiability result; penalize unsupported point estimates or arbitrary edge orientations.
- Compare PC/score-based DAG approaches where assumptions hold, FCI/RFCI/PAG approaches, soft-intervention-aware methods, and an oracle upper bound.

The benchmark must state the assumptions required by each baseline: causal sufficiency, faithfulness, acyclicity, known intervention targets, selection mechanism, sample size, and variable type. It must not imply that arbitrary interventions on observed variables can always reveal latent structure.

## 18. Benchmark integrity and evaluator leakage

ORSE's hidden test distribution is part of the scientific instrument. A benchmark can be deterministic yet invalid if challenge instances are memorized, if repeated leaderboard feedback turns a holdout into training data, or if evaluator-only ground truth leaks through logs and metadata.

Relevant work:

- Nourbakhsh et al. (GEM 2026), *Are LLM Benchmarks Already Contaminated?*, reviews 55 studies, proposes exact/syntactic/semantic/task-level contamination tiers, and finds no single detector consistently reliable across tiers and access settings: https://aclanthology.org/2026.gem-main.50/
- Sun et al. (ICML 2025), *The Emperor's New Clothes in Benchmarking?*, studies the trade-off between semantic fidelity and contamination resistance in benchmark transformations: https://proceedings.mlr.press/v267/sun25t.html

### E15 requirements

- Separate public development fixtures, private validation seeds, and sealed test families.
- Version the generator and commit seed commitments before evaluation; reveal seeds after submission freeze when feasible.
- Keep latent truth, source groups, and causal oracles out of agent-visible inputs, logs, debug output, and artifacts.
- Include a canary field to detect accidental evaluator leakage.
- Inject exact, syntactic, semantic, and task-template contamination separately.
- Measure score inflation from controlled contamination, contamination detection false positives/negatives, and overfitting under repeated feedback.
- Record model, pretraining, post-training, benchmark, and evaluator versions with each receipt.
- Do not label a repeatedly exposed public test set a sealed holdout.

No contamination detector is treated as a universal oracle. State access assumptions and blind spots.


## 19. Interoperability with autonomous-science and full-cycle discovery benchmarks

ORSE must demonstrate incremental scientific value relative to existing evaluation programmes rather than relabel their tasks. Relevant external benchmarks have materially different scopes and must not be collapsed into one leaderboard:

- **Autonomous Science Bench 0.1** evaluates complete model+agent+tools+harness configurations on six real laboratory workflow tasks across biology, chemistry, and materials. It scores experimental discovery and ranking of unmeasured designs, with replay, digital-twin, and future live-lab backends. Its initial leaderboard uses three trials per task; the benchmark authors explicitly caution that small configuration gaps are not yet meaningful. https://asb.open-ssi.org/
- **FIRE-Bench** evaluates end-to-end rediscovery of established scientific findings: agents design experiments, implement and execute code, then derive empirically supported conclusions. The paper reports strongest-agent rediscovery below 50 F1 and high run variance. https://arxiv.org/abs/2602.02905
- **DeltaScience v1.0** (technical report dated November 26, 2026) describes 65 private tasks across seven discipline groups, 11 model+harness configurations, and five isolated trials per task. It reports substantial reliability gaps, task-difficulty effects, and meaningful differences attributable to harness choices. https://arxiv.org/abs/2611.35868
- **Autonomous Research Agents: A Survey of AI Scientists and the Verification Gap** (June 29, 2026) reports that code release is more common than reproducibility-grade seeds/traces and novelty verification. https://arxiv.org/abs/2608.05179

### E16 protocol

- Map ORSE capabilities to ASB, FIRE-Bench, DeltaScience, Terminal-Bench-Science, SciCode, and related suites where access and assumptions permit.
- Compare complete model + agent + harness configurations, not model labels alone.
- Preserve task IDs, backend types (replay/digital twin/live), trial counts, budgets, scoring rules, and human interventions.
- Use ASB-like discovery and unmeasured-design ranking to evaluate safe active epistemology.
- Use FIRE-Bench-style rediscovery for full-cycle computational science, with claim provenance and independent reproduction.
- Use DeltaScience-style repeated isolated trials and task-specific acceptance to estimate reliability and task difficulty.
- Add ORSE-specific challenge conditions for shared-source errors, latent confounding, partial identification, memory loss, causal interventions, and evaluator leakage.
- Progress from replay to digital twin; live-lab evaluation requires domain-owner approval, safety review, and independent measurement.

### Reporting requirements

- Report task resolution, discovery quality, ranking of unmeasured candidates, repeated-run reliability, reproducibility, provenance completeness, abstention, false convergence, false independence, cost, elapsed time, and human intervention separately.
- Report both pass@k and repeated independent pass probability; never let pass@k obscure reliability under multiple reruns.
- Do not interpret small pilot leaderboard differences as significant without adequate trials and power.
- Do not compare results across different task sets, backends, trial counts, or acceptance rules as though they were matched.
- Prefer measured empirical outcomes and executable oracles over LLM-judge-only assessments where such evidence is available.
- Require ORSE to show a measurable incremental advantage on its added dimensions; do not claim general superiority from reusing another benchmark's tasks.

No physical or live-lab experiment is implied by this protocol section.


## 20. Typed evidence dependencies and conservative aggregation

Mycelix should represent evidence lineage as a typed dependency graph, not a flat list of source IDs. Nodes may include observers, instruments, calibration artifacts, collection sessions, operators, upstream datasets, preprocessing pipelines, software builds, model checkpoints, training corpora, transformations, derived observations, evidence objects, and claims.

Typed edges may include `measured_by`, `calibrated_with`, `collected_by`, `derived_from`, `copied_from`, `transformed_by`, `trained_on`, `shares_upstream_source`, and `replayed_from`. Every edge needs an issuer, provenance, validity scope, verification state, and uncertainty.

The protocol distinguishes three layers:

1. **Declared lineage:** what a source or observer claims about dependencies.
2. **Authenticated provenance:** who made the assertion and whether the record has been altered.
3. **Empirical dependence:** statistical or causal dependence observed in measurements.

None substitutes for the others. A signature authenticates an assertion, not its empirical truth. Low residual correlation does not prove independence. Distinct observer IDs do not prove independent measurement.

Evidence aggregation must preserve a tri-state outcome: dependent, independently supported under stated/verified assumptions, or unknown. Missing lineage is unknown, not independent. Avoid multiplying likelihood ratios or combining evidence as conditionally independent unless the assumption is explicit, justified, and scoped; otherwise report conservative bounds or abstain.

Related Mycelix implementation: [#6917 — Typed evidence-dependency graph and conservative aggregation semantics](https://github.com/Luminous-Dynamics/mycelix/issues/6917).


## 21. Open-world model-class adequacy and none-of-the-above detection

Expected information gain over model identity is necessarily conditional on the candidate model class supplied to the agent. An agent can correctly maximize `I(Model; Outcome | action)` within that class and still select the best available wrong model when the true mechanism is absent.

ORSE therefore separates:

1. **Within-class uncertainty:** which supplied model is best supported?
2. **Parameter uncertainty:** which parameterization is supported within each model?
3. **State uncertainty:** what latent state is compatible with the observations?
4. **Model-class adequacy:** is the candidate class itself sufficient to explain the observations and interventions?
5. **Identifiability:** can the allowed observations/interventions distinguish the remaining possibilities?

### E17 requirements

- Generate hidden mechanisms deliberately omitted from the agent's candidate set.
- Include a correctly specified closed-set control, omitted-variable mechanism, regime switch, sensor-model mismatch, latent common cause, selection bias, and mechanism change after apparent model selection.
- Compare closed-set Bayesian model averaging, model-EIG, Bayesian Model Reduction where assumptions fit, posterior-predictive checks, prequential scoring, residual/change-point diagnostics, explicit unknown-model/discrepancy components, and abstention.
- Keep true omitted mechanisms and the evaluator's candidate-set adequacy label outside agent inputs.
- Measure false selection, posterior overconfidence, prequential log loss/Brier score, detection delay, effect-set coverage, decision regret, and unnecessary abstention.
- Include a correct-model control where an unknown-model component should not absorb all posterior mass.
- Include common-mode evidence duplication; repeated correlated observations must not repair a model-class mismatch.
- When the candidate set is inadequate but evidence is insufficient to identify the missing mechanism, return "class inadequacy suspected / mechanism unresolved", not a fabricated replacement model.
- Keep model adequacy separate from the probability of a particular model conditional on the candidate set.

The unknown-model component is not a magical universal hypothesis. Its likelihood or discrepancy model must be specified, calibrated, and challenged; otherwise it can become an unrestricted garbage bin. Score both false alarms on correctly specified systems and missed inadequacy under omitted mechanisms.

Related implementation work:
- [Symtropy #8058 — open-world model-class adequacy](https://github.com/Luminous-Dynamics/symtropy/issues/8058)
- [Symthaea #8391 — action-dependent FEP epistemic value](https://github.com/Luminous-Dynamics/symthaea/issues/8391)
- [Symthaea #8394 — isolated model-hypothesis EIG primitive](https://github.com/Luminous-Dynamics/symthaea/pull/8394)
- [Symthaea #14429 — ORSE safe active epistemology](https://github.com/Luminous-Dynamics/symthaea/issues/14429)

The 2026 paper by Friston et al. formalizes expected information gain over model structures and Bayesian Model Reduction for action selection, while also illustrating that premature selection can lock onto a wrong model in a simulated run. ORSE's additional requirement is to test candidate-class adequacy before treating the best in-class model as an adequate explanation: https://doi.org/10.1038/s41467-026-77209-5


## 22. Symthaea integration audit: reuse, qualify, and connect

A source audit of Symthaea's current main branch found important existing work that ORSE should use as baselines and integration targets.

### Experiment selection

- `src/scientific_method.rs::most_informative_experiment` uses a confidence × hypothesis-uncertainty heuristic.
- The HDC conjecture experiment selector's `epistemic_value` measures variance across hypothesis predictions.
- Both are useful baselines, but neither is equivalent to expected mutual information over an action-conditioned outcome distribution or decision EVSI.
- Symthaea FEP issue [#8391](https://github.com/Luminous-Dynamics/symthaea/issues/8391) documents that the current production epistemic term is action-invariant for a fixed belief/model under the present transition update. A separate audit found candidate-evaluation calls mutate novelty history, rather than recording only selected/executed actions.
- [PR #8394](https://github.com/Luminous-Dynamics/symthaea/pull/8394) adds an isolated `I(Model; Outcome | action)` primitive with posterior model probabilities and strict probability/shape validation. It is not yet wired into the production `ActiveInferenceAgent::select_action` path and does not include preference, cost, safety or execution authority.
- The existing [decision-relevant predictability benchmark](https://github.com/Luminous-Dynamics/symthaea/blob/main/docs/research/DECISION_RELEVANT_PREDICTABILITY_CHAOS_BENCHMARK_V0_2026-11-17.md) provides paired worlds, information-set Bayes risk, EVSI, regret, and resource accounting. Use it as the decision experiment rather than building a parallel one.

Friston et al. (2026) develop expected information gain over model structures using Bayesian Model Reduction and active inference, but also illustrate premature commitment to a wrong model in one simulated run. ORSE adds explicit candidate-class adequacy and delayed commitment; EIG within a supplied class does not establish that the class contains the true mechanism. [Nature Communications 17, 10125](https://doi.org/10.1038/s41467-026-77209-5).

### Memory and predictive sufficiency

- Existing episodic survival priority combines psi, prediction error, valence, recency, consolidation, dopamine salience and replay count.
- The coordinator's current pruning threshold is `0.2 + 0.2 × metabolic_load`.
- These are useful salience/consolidation heuristics, not validated estimates of a memory's future predictive or decision value.
- E04 should perform paired memory ablations on held-out action-conditioned tests and compare the existing policy, random/prioritized pruning, compression/reconstruction, and predictive-sufficiency-aware retention. Reuse `symthaea-statistics` calibration and scoring tools.
- See [Symthaea #14440](https://github.com/Luminous-Dynamics/symthaea/issues/14440).

### Claim boundary

A correct active-inference primitive, a predictive-state checkpoint, a high psi score, or a successful memory replay does not by itself establish subjective experience, causal understanding, or model-class adequacy. Those claims require separate constructs and evidence.
