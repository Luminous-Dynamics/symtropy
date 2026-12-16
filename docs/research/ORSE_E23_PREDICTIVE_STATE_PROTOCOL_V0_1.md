# ORSE E23 — Decision-sufficient predictive-state compilation v0.1

**Status:** v0.1 Rust evaluator and frozen synthetic fixture validated at exact head; broader workspace CI and external transfer reported separately; production integration pending.  
**Tracking:** [Symtropy #8078](https://github.com/Luminous-Dynamics/symtropy/issues/8078).  
**Production ownership:** Symthaea owns any live predictive-state compiler; Symtropy owns the evaluator, frozen worlds, independent oracle and receipts.  
**Related:** ORSE E04 [PR #8061](https://github.com/Luminous-Dynamics/symtropy/pull/8061), Symthaea production adapter [PR #14450](https://github.com/Luminous-Dynamics/symthaea/pull/14450), Mycelix evidence lineage [#6917](https://github.com/Luminous-Dynamics/mycelix/issues/6917).

## 1. Research question

Can a compact state compiled from a long episode history preserve the conditional predictions and decision quantities needed for future tasks, while retaining traceable evidence pointers and limiting interference from subsequent updates?

For history H_t, candidate action/test a, horizon h, and future observation/outcome Y, the target is:

P(Y_{t+1:t+h} | H_t, do(a)).

A representation Z_t=f(H_t) is task-sufficient only relative to a declared test family T, action set A, horizon set H, environment regimes R, and loss L. It need not reconstruct the full history. It must preserve the quantities needed for the declared forecast and decision tasks:

- **Filtering sufficiency:** enough information to estimate the current task-relevant latent state.
- **Action-conditioned predictive sufficiency:** enough information to forecast outcomes under candidate actions, including action sequences and delayed effects.
- **Decision sufficiency:** enough information to compare expected utility, costs, risk, constraints and abstention.

This is an engineering construct inspired by observer-relative prediction. It does not validate algorithmic idealism or make a metaphysical claim.

## 2. Paradigm shift

E04 treats memory as a bounded subset-selection problem: which individual episodes should survive? E23 asks a different question: what is the smallest state that preserves the future-observation distribution and the decisions that depend on it?

The object being compressed is not the transcript itself. It is the predictive information carried by the transcript for a declared family of future experiments.

This introduces an explicit separation:

1. **History:** immutable event/episode log.
2. **Compiled state:** derived predictive representation with schema/version.
3. **Evidence pointers:** exact source IDs and dependencies supporting state fields.
4. **Query/action contract:** which forecasts and decisions the state promises to preserve.
5. **Independent evaluator:** computes held-out outcomes and task regret without exposing them to the compiler.

No one scalar such as compression ratio, salience, embedding similarity, or state-quality score can substitute for external predictive validity.

## 2.1 Relation to algorithmic idealism (and the boundary)

Müller's published paper, [*Algorithmic Idealism: What Should You Believe to Experience Next?*](https://link.springer.com/article/10.1007/s10701-026-00913-1), starts from two postulates: a momentary observer is characterized by an abstract self-state, and the likelihood of its next self-state is determined by a universal method of induction. In the paper's bit-model formalization, the next state appends a bit and Solomonoff algorithmic probability supplies the next-bit likelihood. An apparently external, law-governed world is then an approximate predictive description that can emerge for an observer whose state contains sufficient regularity.

The paper also explicitly identifies forgetting as an open formal problem: the bit model preserves the complete prefix and therefore does not forget; a more realistic formalization must mathematically show that enough memory survives for the observer to keep identifying a good explanatory world. This is unusually close to E04/E23's engineering question. E04 measures when admission or pruning destroys task-relevant information; E23 asks whether a bounded derived state preserves the predictions and decisions that remain relevant after compression.

The connection is a research analogy, not a derivation:

- The E23 candidate is a five-cell state over a known synthetic generator, not Müller's abstract self-state space.
- The evaluator supplies an explicit transition law and hidden ground truth; E23 does not implement universal induction or Solomonoff priors.
- The candidate and full-history reference share the same transition function; their parity verifies a finite task-specific state abstraction, not law discovery.
- Nothing in E04/E23 tests or derives Bell-inequality violations, no-signalling, Wigner's-friend probabilities, BQP computation or other quantum phenomena.

A useful finite-memory research question is therefore: *under which update, corruption and forgetting rules does a bounded observer state preserve the predictive regularities needed for specified future tests—and when does it lose them?* A successful answer would be a necessary engineering result for some computational observer models, not evidence that algorithmic idealism is true. The quantum-foundations programme remains separate and requires its own experimentally grounded, interventional predictions.

## 3. Frozen deterministic world families

The v0.1 generator uses small latent-state environments for exact counterfactual evaluation. It must include the following families:

1. **Independent factors:** distinct observations update separate latent components; updating one component must not alter unrelated forecasts.
2. **XOR/complementarity:** two records jointly determine a test, while either alone is insufficient.
3. **Action-conditioned transitions:** a candidate action changes the latent state before the future observation.
4. **Delayed outcomes:** the useful information may not affect a short horizon but becomes decisive at horizons 2, 4 or 8.
5. **Regime drift:** the transition/observation rule changes; stale compiled state must be invalidated or revised.
6. **Contradictory versions:** a valid higher-authority correction supersedes an old record; same-version conflict must defer/abstain.
7. **Hidden common cause:** apparently separate observations share an upstream dependency; evidence-count inflation must not masquerade as independent support.
8. **Selective disclosure/missing evidence:** state may have a prediction only when the required evidence pointers remain available and authorized.
9. **Update-interference controls:** an update to one factor must not corrupt forecasts for unrelated factors.
10. **Multi-policy shift:** test-time actions and action compositions differ from the action traces available during compilation.

The generator must expose exact latent state and future outcomes only to the evaluator. The compiler receives observable history and past training interactions, not held-out labels or evaluator-only state.

## 4. Comparator conditions

All policies must be evaluated on the same histories, query/action tasks, horizons, seeds and serialized-byte budgets where feasible.

| Condition | Purpose |
|---|---|
| Full event history | Predictive reference; uncompressed storage upper bound |
| No memory/current observation only | Lower-bound control |
| Fixed sliding windows (2, 4, 8, 16) | Recency baseline |
| Salience-only top-k | Simple salience comparator; not the production E04 survival-value formula |
| Retrieval-only store | Search without compilation |
| Latest-value semantic map | Atomic facts, versioned fields, provenance pointers |
| Fixed tabular test cache (PSR-inspired) | Explicit predictions for a fixed set of tests/action sequences |
| Predictive-state compiler | Candidate compact state; evaluated, not presumed superior |
| Evidence-linked summary | Compact sufficient-statistic-like state with reversible pointers |
| Quantized/bit-packed state | Serialization-efficiency baseline; quantization error measured |
| Evaluator-only task-optimal state | Upper bound at the same byte budget; never compiler-accessible |

The fixed test cache and predictive-state compiler must be separately defined. The cache stores answers for only 16 predeclared tests (four single-component masks × actions 0/1 × horizons 1/2) and abstains outside that exact set. It is PSR-inspired, but is not a learned or general PSR. A formal PSR represents state through predictions of tests (action/observation sequences), with an update rule as new observations arrive. A genuine PSR comparator must learn or derive a predictive basis from past trajectories and demonstrate composition, state updates and generalization to held-out tests. The E23 predictive-state compiler is a different candidate: it derives five latest trusted component values plus version/conflict metadata and evidence pointers, then predicts with a declared transition law.

## 5. Paired experimental protocol

- Use at least 32 deterministic master seeds for v0.1.
- Freeze generator, PRNG, split tags, task distributions, action sets, horizons and schema in the JSON manifest.
- Build the history first; split past training interactions from held-out future tasks.
- Compile from history + permitted training traces only.
- Evaluate every policy against the same future worlds and tasks.
- Repeat each state update in paired worlds: one world receives a new event; its control does not. Compare the change in predictions for the event's relevant task family and unrelated families.
- Run drift at a known change point. Report recovery latency and stale prediction duration.
- Run a longest-horizon gate: a short-horizon parity result cannot qualify a state that fails the deepest declared horizon.
- Keep evaluator oracle output separate and unmistakably labelled.

## 6. Metrics

### Forecast quality
- Brier and log loss.
- Calibration/reliability bins and ECE/MCE where sample counts support them.
- Predictive divergence from full-history reference on paired held-out tasks.
- Sufficiency gap by task family, action, action composition, horizon and regime.

### Decision quality
- Expected utility / Bayes risk under declared losses.
- Regret relative to full-history decision and evaluator-only oracle.
- Constraint and safety subgroup violations reported as non-compensatory gates.
- Correct abstention under absent/conflicting/unauthorized evidence.

### Compression and runtime
- Actual canonical serialized bytes, not record count or theoretical bit count.
- Compression ratio against full-history serialized bytes.
- Update latency/compute, query latency/compute, and write/read amplification.
- Storage, pointer metadata and index overhead included in the byte budget.

### State integrity
- Evidence-pointer coverage: proportion of predictive claims/state components whose supporting evidence IDs remain traceable.
- Duplicate/replay ID preservation.
- Contradiction and temporal-validity preservation.
- Reversibility or explicit information-loss record for every lossy update.

### Dynamics
- Update interference: prediction change in unrelated task families.
- Drift recovery steps and cumulative stale-answer loss.
- Worst-group performance and task-family failure counts.
- Missing-lineage/abstention quality.

## 7. Hard negative controls

- XOR pair must remain useful jointly; independent singleton ablations are insufficient.
- Redundant observations may be merged, but evidence identity/dependency must survive.
- Replayed IDs do not become independent new sources.
- Hidden common cause must not be counted as two independent confirmations.
- Higher-authority correction must supersede stale content only under valid temporal/authority rules.
- Conflicting current records must yield an explicit dispute or abstention.
- Unrelated predictions must remain invariant under unrelated updates, within declared tolerance.
- Test labels, future latent state and oracle state never enter the compiler.
- Compression improvements do not offset a failed subgroup, safety or evidence-integrity gate.
- No silent deletion: either preserve reversible source pointers or record what information was lost and which tasks become unsupported.

## 8. External validity and industry comparisons

E23 should be paired with, not substituted for, external evaluations:

- **MemoryArena (ICML 2026):** interdependent multi-session Memory-Agent-Environment tasks; measures whether memory improves later actions, not just recall. Candidate tasks include navigation, preference-constrained planning, progressive search and sequential formal reasoning.
- **MemoryBench (ICML 2026):** learning from accumulated user feedback across domains/languages.
- **Memora/FAMA (ACL Findings 2026):** long-term remembering, reasoning and recommending with obsolete/invalidated memories.
- **CL-Bench (NeurIPS 2026):** multi-domain continual learning and transfer.
- **MemContract (NeurIPS 2026):** store/retrieve/revise/deprecate/erase/prove-origin contracts.
- **LongMINT, MemCoRe, MGMem, PreCoMem, EvoMemBench and GroupMemBench:** candidate comparisons after individual task definitions, licenses and implementations are inspected.

The 2026 agent-memory landscape already shows why this evaluation matters. MemoryArena reports that systems performing near saturation on long-context memory benchmarks can still struggle in interdependent multi-session agent tasks. Anthropic's November 2026 engineering report describes a hierarchy of transcripts, notes, wikis and injected context, with offline "dreaming" to maintain representations; on its internal 25-question corpus evaluation, the wiki plus search combination improved graded criteria from 53% (search alone) to 61%, while wiki-only reached 48%. These are industry-reported results on a different task/corpus, not matched SOTA baselines for E23.

## Formal PSR boundary

The v0.1 `fixed_tabular_test_cache` is not a formal, learned PSR. It stores 16 predictions for a narrow predeclared test set and abstains for every unseen query tuple. The candidate predictive-state compiler is likewise not a learned universal state representation: it derives five latest trusted Boolean values (four factors and one regime bit) plus version/conflict metadata and evidence pointers, then uses the same explicit deterministic transition law as the full-history replay reference.

The v0.1 parity result therefore answers a bounded question: *for this known finite generator and declared query family, does the compiled representation retain the information needed to reproduce the specified predictions and decisions?* It does not establish that the representation discovered the transition law, learned a PSR, generalizes to unknown dynamics, or approximates Müller's universal algorithmic prior.

A formal PSR follow-on must learn/derive predictive tests from past trajectories, support updates after new observations, compose previously unseen action/observation sequences, and be tested against held-out transition laws. It must be independently compared with the full-history evaluator rather than sharing its transition implementation.

### Additional 2026 external comparators and what they measure

| Work | Evaluation contribution | What E23 should borrow |
|---|---|---|
| MemoryArena (ICML 2026) | Interdependent multi-session Memory-Agent-Environment tasks; navigation, planning, search and formal reasoning | Evaluate memory through later actions in stateful tasks, not fact recall alone. |
| MemoryBench (ICML 2026) | Continual learning from accumulated feedback across domains, languages and task formats | Test memory updates from user feedback and transfer across domains. |
| Memora / FAMA (ACL Findings 2026) | Remembering, reasoning and recommending over long periods; penalizes reliance on invalidated information | Explicit obsolete-memory and correction tests. |
| CL-Bench (2026) | Stateful real-world task scenarios; finds dedicated memory can still lose to simple in-context baselines in some settings | Include current-context-only and no-persistent-memory controls. |
| ConsolidationBench / The Epistemics of Agent Memory (2026 preprint) | Separates consolidation quality, governance and transfer; reports that synthetic quality does not reliably predict external transfer | Never treat the E23 oracle or a synthetic score as external validation. |
| Agentic Memory Should Localize Compression (ICLR 2026) | Studies behavioural interference from updates and the overlap between updated and retrieved memory | Measure update interference by unrelated query family and task. |
| MemContract (NeurIPS 2026) | Multi-session memory operations: store, retrieve, revise, deprecate, erase and prove origin | Make state lifecycle and evidence-origin operations explicit. |
| Anthropic, *The components of agent memory* (6 Nov 2026) | Public engineering report on transcript, notes/wiki, search and offline consolidation; its internal corpus comparison reports wiki+search outperforming search-only | Treat hierarchical memory and offline consolidation as a practical systems comparator, but not as a standardized benchmark or a matched SOTA result. |

These are not interchangeable leaderboards. E23 must map each benchmark's task and license before importing any corpus, and report each result separately. In particular, Anthropic's published percentages are vendor-reported internal results on a different corpus; they are not directly comparable with ORSE E23's synthetic Brier scores.

## 9. Roles across Luminous

- **Symtropy:** frozen worlds, deterministic evaluator, action/horizon task generation, paired counterfactuals, serialized-byte/resource accounting, independent oracle and exact receipts.
- **Symthaea:** production history ingestion, replay, EpisodicMemory, predictive-state compiler, any online state update and query API.
- **Mycelix:** source authority, evidence-dependency DAG, lineage, revocation/deprecation, conflict adjudication and auditable provenance.
- **Sol-Atlas:** only where spatial/task geometry materially defines the world or observation map; not the generic memory compiler.
- **Symthaea statistics:** reuse established Brier/log-loss/ECE/MCE and reliability tooling instead of cloning production statistics.

## 10. Acceptance

- The compiler never receives held-out labels/oracle latent state.
- Each claim is scoped to task family, action set, action composition, horizon, regime and budget.
- The state is compared at equal actual serialized bytes and separately at equal compute/latency.
- The longest horizon and worst groups are explicit gates.
- Evidence pointers survive compilation and replay; their dependencies are not assumed independent.
- Drift and unrelated-update interference are measured.
- Oracle remains evaluator-only.
- No production engine replacement and no SOTA claim without matched external benchmarks and reproducible receipts.
- E04 subset-retention results and E23 state-compilation results remain separately reportable.


## 11. v0.1 reference implementation scope and limitations

The first Rust reference is in `crates/tools/orse-e23`. It implements 32 deterministic seeds, 64-event histories, 128 held-out forecast queries and 64 two-action decisions per seed over actual byte budgets 64, 128, 256, 512 and 1024.

Implemented comparisons are: no memory, full-history replay reference, budget-derived sliding window, salience-only top-k, latest-value semantic map, fixed tabular test cache, action-conditioned predictive-state compiler, evidence-free summary, and an evaluator-only hidden-state oracle. The salience-only baseline is **not** a reproduction of the E04/Symthaea composite survival-value formula; that E04 comparator remains separately measured in E04.

The world currently implements four Boolean factors plus a regime bit, XOR/parity tests, trusted and untrusted/corrupt events, duplicate/replay source IDs, action-dependent transitions, horizons 1/2/4/8, conflict abstention controls, and per-policy unrelated-update interference. A corrupt event can change hidden latent truth while its untrusted evidence is excluded from compiler input. This provides a concrete case where the evaluator knows the answer but a provenance-respecting compiler should abstain.

Serialized-byte accounting in v0.1 uses explicit canonical Rust encoders rather than record-count estimates. Event, state, fixed test-cache and oracle encodings all expose byte vectors; bounded policies are gated against their actual encoded length. The full-history replay reference is intentionally unbounded and labeled as a storage upper reference.

Metrics implemented: Brier, log loss, coverage, full-history prediction divergence, horizon>=4 Brier, action>=2 Brier, binary action-choice regret, distinct evidence IDs, pointer coverage and per-policy update interference. Calibration/ECE, full per-family cuts, drift recovery latency, hidden-common-cause evidence dependencies, selective-disclosure authorization, quantized state, runtime profiling and external benchmark adapters are deferred. These gaps are explicitly recorded in the fixture manifest.

Important interpretation: the full-history replay reference and predictive-state compiler use the same explicit v0.1 transition law. Exact agreement verifies that the compiled state preserves that law's declared predictions; it is not an independent model-discovery result. The evaluator-only ground-truth oracle receives the hidden final state separately and does not enter `build_models` or any compiler API.


## v0.1 implementation boundary

The v0.1 Rust fixture currently implements: no-memory, full-history replay reference, one budget-derived sliding window, salience-only top-k, latest-value semantic map, fixed tabular test cache, action-conditioned predictive-state compiler, evidence-free summary, and evaluator-only ground-truth oracle. The salience-only policy must not be described as a reproduction of E04 or Symthaea's composite `Episode::survival_value` formula.

Its event, predictive-state, PSR, evidence-free, and oracle payloads use deterministic byte encoders. The encoders include evidence IDs and pointer counts where present; the benchmark gates each bounded representation against actual `Vec<u8>::len()`. The full event history is explicitly an unbounded reference.

The generator's v0.1 actions are numeric: action 0 is no-op, action 1 toggles x0, action 2 toggles x1 or x2 according to the regime bit, and action 3 swaps x0/x1 in regime 1 or toggles x3 in regime 0. The fixed test-cache basis contains 16 fixed queries (single-bit masks, actions 0/1, horizons 1/2); held-out evaluation uses 128 forecast queries and 64 binary two-action decision tasks per seed, with actions 0–3 and horizons 1/2/4/8.

Not yet implemented in v0.1: hidden common-cause evidence dependencies, selective-disclosure authorization/revocation, explicit delayed-observation recovery, drift recovery latency, calibration/ECE, per-family × action × horizon × regime tables, quantized state, external benchmark adapters, and runtime/energy/write-amplification profiling. Those are v0.2 or external-evaluation work, not passed v0.1 acceptance claims.

The full-history replay reference reconstructs state using the same explicitly defined transition function as the compiled state. Agreement between those two checks task-specific sufficient-state parity for this frozen generator; it is not independent model discovery or validation of a physical theory.


## 12. Exact-head v0.1 validation and result (2026-12-16)

Dedicated workflow [49754018179](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49754018179) passed Rust 1.96.0 formatting, 17 unit tests, release execution, result digest and artifact upload at PR head `81742e693b8c09fb51d3f96e2f3539080d0da284` (workflow checkout merge commit `69718659c56dbfbd4fbdebc8cc4681c4e4a17109`).

Results CSV SHA256: `6137df8c84f5990c1781b756d728b38a6bfb86cdf18db8d3696946c27b8785da`. Artifact archive SHA256: `353cd1cc971fa6ea00e5b9b06b5710acb3cb6d4f1b2f4079f5e3be5afce02b3e` (artifact ID `16978550040`).

At 64 bytes, the predictive-state candidate uses 62 bytes and scores Brier 0.014931 with full coverage and 0.000488 binary decision regret. The 770-byte full-history replay reference yields the same score. The 32-byte evidence-free summary also matches the predictive score but has zero evidence-pointer coverage. This is the decisive v0.1 negative control: forecast accuracy can remain unchanged while lineage is removed, so evidence integrity cannot be a compensable term in a single aggregate score.

The latest-value semantic map scores 0.083603 Brier; sliding window 0.159142; salience-only top-k 0.272383; the narrow fixed tabular test cache 0.245795 at this budget; and no memory 0.25. The fixed test cache includes 16 predeclared queries (4 single-bit masks × 2 actions × 2 horizons), while held-out tests shift to composed masks, actions 2/3 and horizons 4/8. Its low coverage measures this particular fixed cache's limited scope, not the general quality of formal PSRs or predictive-state representations.

All these numbers are synthetic and specific to the explicit v0.1 transition law. Full-history replay and compiled-state parity do not establish independent model discovery, general transfer, physical theory or metaphysical claims.
