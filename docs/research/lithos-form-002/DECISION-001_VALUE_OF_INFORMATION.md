# DECISION-001 — Value-of-Information Architectural Search

**Version:** 0.1.0  
**Status:** research protocol; no algorithm implementation or benchmark result claimed  
**Parent:** LITHOS-FORM-002 / OPT-001

## 0. Implementation status — 2026-12-20

The Rust crate now contains an initial deterministic query selector in `symtropy-architecture::decision`. It validates typed query records and normalized cost comparability, prioritizes unresolved hard claims, constructs a non-dominated query frontier across information gain, decision relevance, cost and gate authority, and emits a selection receipt.

A checked-in JSON Schema and query-queue fixture exercise a hard screening query, an authorized hard qualification query and a soft daylight objective. The selector does **not** calculate information gain, train a surrogate, implement Bayesian optimization or authenticate qualification-policy references. The host must resolve those references against a trusted registry. This is an auditable scheduler primitive, not a completed acquisition algorithm.

## 1. Paradigm shift

Traditional generative design asks:

> Which candidate has the best predicted score?

LITHOS should also ask:

> Which piece of information would most improve the next design decision, at what cost, and at what fidelity?

In architectural engineering, the expensive evaluation is not always a full candidate simulation. The next useful action may be:
- a fast geometry validity query;
- one particular hard-constraint check;
- a daylight or glare analysis;
- a structural load-path analysis;
- a materials test on a component or specimen;
- a high-fidelity whole-building simulation;
- an independent professional review;
- a user or community inquiry.

Those actions have different cost, risk, scope and ability to change the decision. The system should select the next *evaluation action*, not merely the next candidate.

## 2. Research foundations and relevant SOTA

This is not a claim that information-theoretic acquisition is new. It connects LITHOS to current research:

1. **Unified information-theoretic constrained multi-fidelity multi-objective BO (2026).** Matsumoto, Ishikura and Karasuyama formulate query utility as information gain about the highest-fidelity feasible Pareto frontier, jointly selecting design point and fidelity. Their variational approximation is intended to avoid separate ad-hoc fidelity and constraint heuristics. This is a direct comparator for LITHOS's objective of finding a verified feasible frontier under heterogeneous evaluation costs. https://arxiv.org/abs/2610.10174
2. **Decoupled constrained Knowledge Gradient (2026).** Ungredda et al. study cases where individual constraints and the objective can be evaluated independently, at different costs, and some constraints may be redundant or inactive at the optimum. This maps closely to architectural workflows where egress, energy, daylight, geometry, materials and structural checks are separate analyses. https://arxiv.org/abs/2612.21232
3. **Knowledge-guided constrained multi-objective engineering search (2025).** SA-EMCMO reports comparisons on 132 benchmark problems and applications to six engineering design problems. It is a relevant evolutionary/knowledge-transfer baseline for expensive black-box constrained multi-objective design, not an architecture-specific result. https://doi.org/10.1016/j.asoc.2025.113216
4. **Efficient Bayesian optimization for cheap and expensive multi-objectives (2026).** Cai et al. propose a hypervolume-based expected-improvement matrix criterion for mixed-cost objectives. https://doi.org/10.1016/j.apm.2025.116501
5. **ARCO-BO (2026).** Resource-aware collaborative Bayesian optimization addresses heterogeneous evaluation agents, partial variable overlap and asynchronous sampling. This is relevant to a future network of independent specialist solvers and labs. https://doi.org/10.1115/1.4071073
6. **MOBO-Envelope (2026).** A three-tier design framework combines surrogate search, standards-grade verification and external high-fidelity simulators; it demonstrates why proxy reliability must be assessed separately for each objective. https://doi.org/10.1016/j.buildenv.2026.115340

A critical caution from a 2026 engineering-design RL review: a path-independent fixed design vector is not automatically a reinforcement-learning problem. RL is more defensible when sequential choices, reusable policies or adaptive resource allocation materially change the outcome. LITHOS should benchmark information-theoretic BO and constrained search before adopting RL. https://www.mdpi.com/2227-7390/14/22/4132

## 3. Formal query object

An evaluation request is a typed tuple:

`q = (candidate, claim_or_objective, evaluator, fidelity, budget, scope)`

It includes:
- exact candidate artifact ID and digest;
- one objective or constraint claim (not an ambiguous whole-design label);
- evaluator/tool/version/build digest;
- requested fidelity and domain of applicability;
- expected cost basis (wall time, CPU/GPU, energy, money, staff/lab time);
- input/output artifact lineage;
- expected uncertainty reduction and decision relevance;
- authorization and safety boundary.

The query result returns measured/calculated output, uncertainty, diagnostics, cost and evidence status. Missing output, timeout or unsupported methods are not passes.

## 4. LITHOS acquisition policy

Do not begin with a single scalar that blends safety, aesthetic novelty and predicted benefit. Use a lexicographic policy with a Pareto comparison among eligible queries.

### Stage A — Protect hard constraints

1. Identify hard requirements with UNKNOWN/NOT_RUN evidence.
2. Determine whether a proposed candidate depends on those claims.
3. Prioritize a relevant, valid evaluation that can resolve a high-consequence uncertainty.
4. If the only available evidence is too low fidelity for the claim, do not promote the candidate.

An inexpensive proxy can decide which test to run next; it cannot replace the required high-fidelity or professional evidence.

### Stage B — Learn the feasible frontier

For each candidate/evaluator/fidelity combination, estimate:
- expected information gain about the high-fidelity feasible Pareto set;
- expected reduction in decision regret;
- probability of feasibility and uncertainty around that probability;
- expected objective improvement or front contribution;
- evaluation cost and expected failure/refusal probability;
- whether the result might change the preferred candidate or invalidate a family.

Prefer evaluations with high decision-relevance per unit cost, but keep the vector of effects visible. A high expected energy improvement should not outweigh an unresolved life-safety question through arbitrary scalar weighting.

### Stage C — Preserve architectural diversity

Among queries with similar hard-gate and decision value:
- prefer under-explored spatial/tectonic families;
- prefer candidates that test uncertain rule interactions;
- sample near feasibility boundaries and near-Pareto trade-offs;
- avoid spending the full budget refining one morphology while other plausible families remain untested.

Diversity is based on geometry, spatial graph, route topology, material/assembly logic and operating behavior—not only image embeddings.

### Stage D — Decide whether another evaluation is worth its cost

Stop or request human review when:
- every candidate presented as qualified has the required scoped evidence;
- high-risk hard constraints are resolved by the appropriate method;
- the high-fidelity Pareto front is stable under declared uncertainty and repeated seeds;
- remaining expected information gain is unlikely to change the decision enough to justify its cost;
- the remaining unresolved options are documented as unknown rather than quietly removed.

## 5. Comparators

Compare with matched total budgets and identical frozen design/constraint definitions:

1. Random sampling.
2. Latin hypercube / space-filling designs.
3. NSGA-II / NSGA-III with a fixed evaluation schedule.
4. Constrained expected hypervolume improvement (EHVI / qEHVI where applicable).
5. Constrained Knowledge Gradient.
6. Decoupled constrained Knowledge Gradient.
7. Information-theoretic multi-fidelity MOBO selecting both point and fidelity.
8. Knowledge-guided constrained evolutionary multi-objective optimization (e.g. SA-EMCMO).
9. LITHOS decision-value-of-information policy.
10. A no-surrogate reference on exactly enumerable fixtures.

All comparisons include training and acquisition overhead, failed/aborted runs, human setup/review time, solver calls by fidelity, wall time and energy where measurable.

## 6. Benchmark protocol

### Reference suite
- Small exact-enumerable multi-objective cases with hard constraints and known feasible Pareto sets.
- Heterogeneous query costs for objectives and constraints.
- Multi-fidelity response surfaces with known discrepancies.
- Cases with redundant, inactive and near-binding constraints.
- Cases with adversarial surrogate errors near feasibility and Pareto boundaries.
- Architectural fixtures that separate spatial/tectonic factors and preserve candidate identity.

### Required outcomes
- Verified high-fidelity feasible Pareto quality.
- Hypervolume and epsilon-Pareto recall against the exact/reference frontier.
- Decision regret and cost to reach a stable verified decision.
- False acceptance of hard-constraint failures.
- Unresolved high-risk UNKNOWN evidence at decision time.
- Constraint-specific calibration and error near feasibility boundaries.
- Expected information gain versus realized information gain.
- Candidate-family and spatial/tectonic diversity retained.
- Evaluation cost by tool, fidelity and claim.
- Decision flips: count cases where the selected query changes the preferred design or prevents an unsafe promotion.

### Proposed challenge targets

These are research goals, not achieved results:
- Zero false acceptance of known hard-constraint fixture failures.
- Zero UNKNOWN/NOT_RUN hard claims silently promoted to PASS.
- At least 25% lower total evaluation cost than the strongest matched constrained-MOBO baseline while maintaining its high-fidelity Pareto quality on selected exact fixtures.
- At least 99% epsilon-Pareto recall on exact-enumerable fixtures.
- At least five independent optimizer seeds and bootstrap 95% intervals for stochastic results.
- All presented finalist candidates receive the declared high-fidelity verification.
- Publish all negative controls and instances where an evaluation did not change the decision.

The 25% cost reduction is the challenge that would make LITHOS interesting; it must not be achieved by reducing the required evidence or omitting hard constraints.

## 7. Great Archive application

An evaluation may be more informative than another render:
- a structural sensitivity run for the long-span hall roof;
- a daylight/glare comparison for the Luminous Cloister;
- a route/egress analysis for the Memory Ring;
- a moisture/waterproofing mock-up for the geological terrace;
- an anchor/edge-distance test for a modular stone cassette;
- a blind wayfinding review of public-to-controlled transitions.

The acquisition policy must preserve the nine concept IDs and report why one concept received expensive analysis before another. A concept is not discarded simply because it has fewer cheap-model samples.

## 8. Human and cultural boundaries

- A model can identify a question, not answer for a community.
- An LLM-generated stakeholder persona or simulated preference is ideation only; it is not consultation, consent or endorsement.
- Cultural/permission questions must use the CULTURE-001 process and appropriate participants.
- Professional review cannot be replaced by an acquisition function.
- Occupant surveillance is not an acceptable default data source for operational learning.

## 9. Research question

Can LITHOS reduce the cost of arriving at a defensible architectural decision by choosing the right question, for the right candidate, at the right fidelity—while preserving a diverse feasible design space and never confusing missing evidence with success?
