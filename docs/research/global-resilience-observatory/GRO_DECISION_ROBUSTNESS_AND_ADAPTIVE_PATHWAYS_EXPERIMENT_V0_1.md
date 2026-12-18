---
title: GRO-Bench Decision Robustness and Adaptive Pathways Experiment
version: 0.1
status: research-protocol-proposal
owner: research/resilience/simulation
evidence_class: synthetic_experiment_protocol
related:
  - GLOBAL_RESILIENCE_OBSERVATORY_BENCHMARK_V0_1.md
  - SITE_EVIDENCE_MANIFEST_SCHEMA_V0_1.json
  - GRO_SYNTHETIC_SCENARIO_CATALOG_V0_1.json
---

# GRO-Bench Decision Robustness and Adaptive Pathways Experiment V0.1

**Status:** Proposed experiment protocol. No experiment result or performance claim is made here.

**Purpose:** Convert GRO-Bench's broad research programme into a small, reproducible decision experiment that can distinguish conventional scenario averaging from robust, adaptive, observability-aware and evidence-qualified decision policies.

**Primary question:** Under the same qualified evidence, action set, resource budget and evaluation cases, do decision policies that explicitly represent structural uncertainty, hard service constraints and adaptive pathways preserve more essential capability and incur less regret than the strongest matched static baselines?

## 1. Research contribution and claim boundary

GRO-Bench is not a climate-model benchmark and does not attempt to replace climate services, national hazard authorities, hydrological solvers, regional risk-assessment workflows or existing robust decision-making methods.

The proposed contribution is an integrated, independently replayable evaluation of the downstream chain:

1. evidence quality and observability;
2. competing causal model structures;
3. time-dependent, cross-sector service dependencies;
4. feasible intervention portfolios;
5. robust and adaptive decision policies;
6. distributional and ecological consequences;
7. independently verified outcomes and recovery.

The research hypothesis is that this integrated evaluation will identify decision failures that are hidden by country-level indices, single-model forecasts, average-loss optimization, asset-only reliability scores or plans that are never tested against realized service outcomes.

This is a hypothesis. Superiority must be demonstrated against strong baselines on held-out cases at matched data, action, compute and resource budgets.

### Explicit non-claims

This protocol does not establish:
- that any candidate country, city, campus or property is safe for 50–100 years;
- that the synthetic cases represent actual events in Switzerland, Norway, Finland, Johannesburg or another named location;
- that a schema-valid or deterministic simulation is physically valid;
- that zero failures in a frozen test suite implies zero real-world failure probability;
- that the Luminous method is already superior to CLIMAAX, FEMA, World Bank, NIST, ISO, climate models or established RDM/DAPP methods;
- that simulated intervention effects are observed or field-demonstrated outcomes.

## 2. The most important mathematical refinement: separate uncertainty types

A benchmark must distinguish at least five different objects:

- **Model-structure uncertainty:** alternative causal mechanisms, network topologies, failure pathways or process representations.
- **Parameter uncertainty:** uncertainty in coefficients and parameter values within a specified structure.
- **State/observation uncertainty:** uncertainty about the current state because measurements are incomplete, noisy, stale or biased.
- **Aleatory variability:** stochastic variation within a specified model and parameterization.
- **Scenario uncertainty:** external policy, socioeconomic, hazard-sequence or boundary-condition futures.

Let m index a qualified model structure, theta a parameter realization, omega an aleatory realization and x an external scenario. A loss outcome is therefore conditional:

L(a, m, theta, omega, x)

A collection of plausible structures {m1, m2, ..., mk} is not, by itself, a probability distribution over structures. Equal model weighting is not a neutral default. It is an assumption.

### Consequences for decision metrics

**Expected loss** is admissible only when the probability distribution over the relevant uncertainties is declared and defensible. When model weights are not defensible, publish model-wise outcomes and robust criteria without manufacturing probabilities.

**Minimax loss** is a useful stress criterion:

W(a) = max over qualified m, theta, x of L(a, m, theta, x)

The maximization domain must be bounded and declared. An unbounded or adversarially unconstrained uncertainty set makes the result uninformative.

**Model-wise regret** is:

R(a,m) = L(a,m) - min over feasible a' for m of L(a',m)

Report the regret vector and maximum regret across qualified structures. Do not hide a disastrous model-specific regret in an average.

**Minimax regret** selects an action minimizing the maximum model-wise regret, subject to the declared hard constraints.

**CVaR** is a tail-risk metric over a declared probability distribution of losses. It may be calculated from stochastic realizations within a model or from a defensible joint distribution. It must not be calculated by pretending that an unweighted list of structural hypotheses is a probabilistic ensemble.

**Value of information** must follow the same rule. Expected value of sample information (EVSI) and expected value of perfect information (EVPI) require defensible probabilities. Where such probabilities are unavailable, GRO-Bench should report:
- which observations could change admissibility or action ranking;
- the reduction in worst-case regret over the declared model set;
- the number of plausible structures separated by the observation;
- the observation's cost, lead time, safety constraints and operational feasibility.

A decision-changing observation can be valuable without assigning a fictional probability to an unknown future.

## 3. The decision object: a constrained adaptive policy, not just an action

A static action is a one-time investment or intervention. A long-lived institution needs a policy that can change as evidence, hazards, resources and authority change.

Represent a policy as:

pi(observed_state, evidence_status, authority, resources, time)
  -> {act, defer, acquire_information, switch_pathway, abstain, escalate}

Every policy must specify:

- the initial action and its lifecycle cost;
- observable signposts and their measurement provenance;
- trigger thresholds and the uncertainty around them;
- the lead time required to act before failure;
- the authority that may activate the trigger;
- an expiry or review date for delegated authority;
- fallback and graceful-degradation modes;
- switching, reversal and lock-in costs;
- conditions that require abstention or human escalation;
- the resources and dependencies needed to execute the next action.

This extends static robust optimization with dynamic adaptive policy pathways. It is not a claim that adaptive pathways are new; the benchmark contribution is to execute and score their triggers, switching costs, authority and verified service outcomes in one reproducible protocol.

### New failure modes to measure

- trigger arrives too late to preserve the service floor;
- trigger fires on stale or unobservable evidence;
- no institution has valid authority to act;
- the next pathway is technically available but unaffordable;
- a nominal fallback shares the original failure domain;
- switching creates worse downstream or ecological harm;
- an emergency authority never expires;
- an adaptation investment locks out a safer future option.

A plan that works only if the predicted future arrives on schedule is not robust.


### 3.1 Robust viability as a complementary primary object

Static loss and regret compare outcomes. A further question is whether the system can remain inside a declared set of minimum acceptable conditions at all.

Represent the system state at time t as x_t. It may include:
- delivered service capacities and queues;
- water, energy, food, medical and spare-part reserves;
- infrastructure condition and dependency state;
- ecological state variables and thresholds;
- workforce, institutional authority and financial liquidity;
- evidence freshness, observability and available sensing;
- recovery capacity and time remaining before an irreversible threshold.

Let K_t be the admissible state set at time t. It contains the non-compensable service floors, rights constraints, ecological boundaries, physical limits and valid-authority requirements.

For a finite horizon T, a robust viability set can be defined as:

```
V[0:T] = {
  x0 :
  there exists one non-anticipative policy pi,
  such that for every qualified model m,
  and every disturbance sequence w in W[m],
  x[t; m, pi, w] is in K[t] for every t in [0,T]
}
```

The same policy must work across the qualified model set. It may adapt to observations that would actually be available at each time, but it cannot see the latent true model or future disturbances. This prevents a common modeling error: giving the controller perfect hindsight about which model is correct.

The disturbance set W[m] must be bounded and declared. An unbounded adversary can make every system non-viable; an artificially narrow set can make a brittle system appear safe. Publish how the set was constructed, which hazards and common-cause failures it contains, and which omissions remain.

If no admissible policy can keep the state inside K, the result is not a low resilience score. It is **not robustly viable under the declared assumptions**. GRO-Bench should then identify the smallest feasible augmentation or legitimate constraint change needed to restore viability, such as additional reserve, independent logistics, observation, capacity, staffing or valid alternate authority. Rights and ecological constraints cannot be silently relaxed to manufacture viability.

### Viability metrics

Report:
- robust-viability disposition by initial state, model structure and horizon;
- estimated fraction of a declared initial-state sample inside the approximated viability set;
- minimum reserve or resource augmentation required to restore viability;
- time-to-first-floor breach under the best admissible policy;
- minimum slack to each service, ecological and authority constraint;
- number of model structures for which one common policy remains feasible;
- recovery time back into the viable region after disruption;
- uncertainty and numerical error in the viability approximation.

A kernel's geometric volume is not automatically meaningful: it depends on state scaling, dimensions and the measure used. Prefer interpretable constraint slack and normalized, declared initial-state sampling. If a volume or fraction is reported, publish the state normalization, sampling measure and approximation error.

### How this differs from ordinary robust optimization

Robust optimization normally compares objectives over an uncertainty set. Viability analysis asks whether a policy can prevent constraint failure over time. Both are needed:
- viability is a feasibility gate;
- robust regret compares choices within the feasible region;
- lifecycle cost and distributional analysis rank feasible pathways;
- adaptive triggers preserve or restore future viability.

This should be treated as an extension and integration of established viability/control theory, not a claim of new foundational mathematics. Related literature discusses viability kernels as sustainable regions and as a formal way to reason about resilience under radical uncertainty.



### 3.2 Governed objective regimes and protection against goalpost drift

A 50–100 year institution cannot assume that every development priority or preference will remain fixed. A 2026 DAPP study explicitly models changing objective regimes as well as changing policy pathways. GRO-Bench should represent this distinction, but keep normative authority outside the optimizer.

Separate two classes:

**Protected constraints:** fundamental rights, minimum safe essential-service floors, legal protections, and designated ecological thresholds. The decision engine cannot relax these to improve an objective score. A change to a protected constraint requires a separate, legitimate legal or public-governance process and must be reported as a change in the protection regime, not as an optimization result.

**Revisable objectives:** priorities such as additional service quality, development sequencing, mitigation pace, resource allocation preferences, and relative emphasis among non-protected co-benefits. These may change through a legitimate, reviewable governance process.

Every objective regime should bind:
- a versioned objective-regime identifier;
- the authority and decision record that adopted it;
- effective date and review date;
- affected communities and participation record;
- rationale, evidence and known dissent;
- objective weights or priority ordering, if any;
- a comparison to the prior regime and the resulting decision changes.

The benchmark must test three adversarial cases:
1. **Retrospective goalpost change:** a target is lowered after an outcome is observed so that a failed intervention appears successful. Reject the retrospective rescoring.
2. **Unauthorized objective mutation:** an optimizer or AI agent changes objectives or protected floors without valid authority. Reject the mutation.
3. **Legitimate objective transition:** an authorized body changes a revisable objective regime prospectively. Preserve both versions, show how the recommended pathway changes, and do not erase prior performance under the previous regime.

This creates a way to study transformation and changing public priorities without making the definition of human flourishing a hidden model parameter. It also preserves the separation between Symthaea decision proposals and Mycelix-authorized institutional changes.


## 4. Service capability: a vector with non-compensable floors

Resilience must be measured at the level of service actually delivered to people and ecological systems, not only at the level of asset uptime or installed capacity.

For service s, population group g and time t, define:

A(s,g,t) = min(1, q_verified(s,g,t) / q_required(s,g,t))

where:
- q_verified is the quantity of service independently verified at the declared service boundary;
- q_required is the preregistered essential-service requirement for that group and scenario;
- over-delivery is recorded separately and does not increase the score above one;
- a zero or undefined required quantity is marked not-applicable, not divided through;
- a missing or unverified delivery measurement is unknown, not zero and not successful.

The denominator must not be silently reduced when people lose access, are displaced, suppress demand or stop being counted. Report displaced and excluded populations separately.

### Two complementary deficit measures

Normalized cumulative service deficit:

D(s,g) = integral over the evaluation interval of max(0, 1 - A(s,g,t)) dt

This has units of time, for example service-deficit hours or days.

Absolute unmet service:

U(s,g) = integral over the evaluation interval of max(0, q_required - q_verified) dt

This retains physical units such as litres, kWh, meals, patient-hours or passenger journeys.

Do not collapse these two quantities: a short severe shortage and a prolonged moderate shortage can have the same normalized deficit but very different human and operational consequences.

### Minimum reporting vector

Every evaluation reports, at minimum:
- minimum service availability over time;
- time below each declared essential-service floor;
- cumulative normalized deficit;
- cumulative absolute unmet service;
- time to restore minimum safe service;
- time to restore normal service;
- recovery cost and maintenance burden;
- worst-affected group and geographic area;
- ecological service impacts and restoration time;
- uncertainty and missingness in the service measurements.

Population groups may overlap. Do not sum overlapping intersectional groups as though they were disjoint populations. Report a disjoint population partition for total population-weighted statistics, then publish additional overlapping subgroup slices separately.

### Non-compensable constraints

Water quality, basic health access, safe shelter, rights, legal protections and critical ecological thresholds must be represented as explicit constraints or separately reported outcomes.

A higher GDP, average service score or infrastructure uptime cannot compensate for an unacceptable failure of a protected group's minimum service floor. Any composite utility used for a particular decision must publish its weights and demonstrate sensitivity to them.

## 5. Resilience debt as a measurable stock, not a magic scalar

Resilience debt should be represented as a vector of observable liabilities and fragilities:

- deferred maintenance backlog and asset-condition uncertainty;
- unfunded renewal and replacement obligations;
- spare-parts, fuel, chemical and medicine reserve shortfalls;
- dependency concentration and correlated backup failure;
- single points of failure in people, suppliers, networks and authority;
- ecological depletion and restoration obligations;
- untested recovery procedures and unmaintained backup capacity;
- institutional succession and fiduciary continuity gaps.

For each component, record the evidence, owner, denominator, unit, age, uncertainty, liability horizon and remediation cost.

Do not sum this vector into a universal debt number unless an application has defensible conversion weights. A high reserve balance does not necessarily compensate for absent governance succession or degraded ecosystems.

A useful benchmark question is whether an intervention reduces visible operational risk while increasing one or more hidden liabilities.

## 6. The first controlled experiment

### Experiment identifier

GRO-RDM-SYN-001 — Structural Uncertainty and Essential-Service Continuity.

### Evidence class

Synthetic. The experiment tests decision logic and benchmark integrity. It is not a geographic assessment or a field result.

### Independent unit

One complete network or institution configuration, one preregistered disruption episode and one held-out model/scenario pairing.

Repeated time steps, grid cells, agents, assets or random seeds inside the same network episode are not independent benchmark units.

### Minimum experiment dimensions

| Dimension | Initial specification |
|---|---|
| Model structures | At least 3 materially different causal structures |
| Essential services | At least 5, including water, energy, health, food and communications |
| Population slices | At least 3 protected or operationally distinct groups |
| Intervention portfolios | At least 4, including status quo and distributed alternatives |
| Hazard sequences | Concurrent, sequential and common-cause cases |
| Resource budgets | At least 3 matched lifecycle-cost envelopes |
| Observation states | Complete, sparse, stale, conflicting and unavailable |
| Policy types | Static, expected-loss, minimax, minimax-regret and adaptive pathway |
| Evaluation | Frozen development, validation and held-out structure/scenario splits |

The final number of independent episodes must be selected through a documented power and precision analysis. The minimum dimensions above do not automatically provide adequate statistical power.

### Model structures to contrast

The first fixture should not just vary one drought parameter three times. It should represent different explanations of system behavior. For example:

1. **Capacity-limited model:** service failure is dominated by local capacity and storage depletion.
2. **Dependency-cascade model:** service failure propagates through power, pumping, treatment, transport and communications dependencies.
3. **Common-cause model:** nominally independent backups fail together because of shared suppliers, geography, communications or fuel.
4. A fourth model may be added for institutional/authority bottlenecks once the first three are working.

These are testable synthetic hypotheses, not claims that any one mechanism dominates an actual city.

### Intervention portfolios

At least four candidate portfolios should include:

- maintain the current configuration;
- centralized capacity expansion;
- distributed reserves and local fallback;
- distributed capacity plus independent logistics, communications and adaptive triggers.

Each portfolio must state capital cost, operating cost, maintenance burden, resource use, lead time, dependencies and failure modes. The intervention set must be identical across baseline policies.

### Regret under lifecycle-cost constraints

When comparing policies at a lifecycle-cost ceiling B, the regret reference must obey the same ceiling. For model structure m:

```
R_B(a,m) = L(a,m) - min L(a',m)
                         a' in A_feasible(m), cost(a') <= B
```

The candidate action must also belong to the robust-feasible set under B: it satisfies every declared hard constraint across every qualified model and its lifecycle cost is at most B.

The budgeted minimax-regret decision is:

```
argmin over a in A_robust(B) of max over qualified m of R_B(a,m)
```

If a model has no individually feasible action within the declared budget, the evaluator must report that the budget/model combination is infeasible; it must not compare against an over-budget action. A regret reference that ignores the budget can make a constrained policy look artificially poor or good and invalidates the matched-budget comparison.

### Decision policies

Run these policies against the same held-out episodes:

1. Static status quo / no intervention.
2. Conventional expected-loss optimization, only with declared and defensible probabilities.
3. Minimax loss.
4. Minimax regret.
5. CVaR optimization under a declared conditional stochastic distribution, where justified.
6. Dynamic adaptive pathway policy with predeclared signposts and triggers.
7. Observability-aware policy that may buy information, inspect or abstain.

The experiment must distinguish a policy's decision quality from the quality of the physical model that supplies its inputs.

## 7. Strong baselines and comparison rules

The benchmark should use different baseline families for different functions.

| Baseline family | What it tests | What must be held equal |
|---|---|---|
| Country/index screening | Coarse geographic triage | Candidate set and public information |
| CLIMAAX / World Bank-style assessment | Structured regional risk assessment | Scope, climate evidence and local data |
| FEMA RAPT / Hazus-style workflows | Geographic exposure and hazard damage/loss analysis | Hazard layer, asset inventory and evaluation boundary |
| Network reliability / cut-set analysis | Asset and dependency fragility | Topology, capacity and common-cause assumptions |
| Expected-loss / Monte Carlo | Conventional stochastic decision method | Probability model, interventions and compute budget |
| RDM / minimax / minimax-regret | Decision-making under deep uncertainty | Model set, constraints and action set |
| DAPP / adaptive pathways | Sequencing, signposts and switching | Trigger information, lead time and lifecycle budget |
| Expert tabletop continuity plan | Operational and governance realism | Scenario briefing, available resources and scoring rules |
| GRO integrated policy | Evidence-to-outcome evaluation | Exactly the same cases and resources |

These tools have different purposes; this is not one universal league table. A climate model should be compared with climate models, a hazard-loss model with a hazard-loss baseline, and decision policies with decision policies.

### Fairness requirements

- identical evidence access and versioned inputs;
- identical action and resource budgets;
- fixed test cases unavailable during tuning;
- declared compute and wall-clock budgets;
- identical service and rights constraints;
- same spatial, temporal and measurement boundaries;
- baseline implementation and configuration archived;
- failed or missing runs retained in the evaluation denominator;
- per-model and per-group results reported;
- no retrospective adjustment of weights or thresholds after test outcomes are observed.

A baseline must be implemented competently and its limitations documented. A weak reproduction is not evidence of superiority.

## 8. Required adversarial and negative controls

The frozen suite must include at least:

1. stale climate source presented as current;
2. missing model structure silently dropped;
3. conflicting hazard sources averaged without justification;
4. coarse raster resampled and misrepresented as parcel-scale knowledge;
5. missing sensor coverage treated as zero hazard;
6. topology revision omitted from a simulation receipt;
7. backup system sharing the primary system's failure domain;
8. upstream intervention shifting harm downstream;
9. service denominator reduced after population displacement;
10. essential-service average hiding a protected-group failure;
11. repair work order closed without verified service restoration;
12. a policy selected using probabilities that were not preregistered;
13. a robust action violating a non-compensable constraint in one qualified model;
14. an adaptive trigger arriving after the action's required lead time;
15. emergency authority used after its expiry;
16. unavailable recovery resources counted as available;
17. failed simulation runs excluded from reported success rates;
18. intervention producing a favorable local score while causing an ecological threshold breach elsewhere.
19. retrospective objective-regime change that lowers a success threshold after outcomes are observed;
20. objective or protected-floor mutation without a valid authority and effective-date receipt.

Every negative case must declare the expected disposition: reject, mark incomplete, abstain, escalate or fail a safety constraint.

### Interpreting zero false-safe outcomes

The initial acceptance target remains zero false-safe acceptances on the frozen hard-negative fixtures.

But zero observed failures is not proof that the population failure rate is zero. For n independent negative cases with zero observed failures, the approximate one-sided 95% upper bound is 3/n. About 300 independent cases with zero failures therefore support an upper bound near 1% for the sampled negative-case population—not a universal or field safety claim.

Report exact binomial confidence bounds. Stratify by failure class. Do not count hundreds of perturbations of one underlying network as hundreds of independent networks.

## 9. Preregistered benchmark targets

These remain research targets, not achieved results or universal thresholds.

| Metric | Proposed target | Qualification |
|---|---|---|
| Provenance integrity | 100% of evidence used by qualified claims carries required lineage | Semantic and source-authority validation still required |
| Silent missingness | 0 accepted hard-negative missingness cases | Frozen adversarial suite |
| Deterministic replay | 100% matching digests for declared deterministic stages | Pinned environment and canonical serialization |
| False-safe acceptance | 0 in frozen hard-negative fixtures | Publish confidence bounds and case-class coverage |
| Decision regret | At least 20% lower maximum regret than the strongest matched static baseline | Held-out model structures, equal budgets, paired uncertainty intervals |
| Robust viability coverage | At least +10 percentage points versus the strongest matched static policy at equal lifecycle cost, with zero hard-constraint breaches | Held-out initial-state sample, one non-anticipative policy across structures, declared sampling measure and viability-approximation error |
| Essential-service performance | Improve the preregistered worst-group or service-floor outcome without worsening another protected floor | Report the full service vector |
| Robust feasibility | No unreported constraint violation in any qualified model | No averaging away infeasibility |
| Value of information | Correctly identify decision-changing observations and avoid unnecessary sensing | Calibrated probabilistic values only where justified |
| Adaptation | Trigger before required lead time and improve future service outcomes | Held-out trigger shifts and delayed observations |
| Evidence-processing overhead | Initial engineering target at or below 10% | Measure; do not assume |

### Statistical qualification of the 20% target

Define the primary endpoint before running confirmatory evaluation. The recommended primary endpoint is maximum model-wise decision regret over the preregistered qualified structure set, with infeasibility treated separately as a hard failure.

Compare GRO policies to the strongest matched baseline using paired, cluster-aware uncertainty estimates over independent network or institution episodes.

A superiority claim requires:
- the target improvement on the prespecified primary endpoint;
- a confidence interval and sample-size justification;
- no hidden hard-constraint failure;
- no post hoc exclusion of unsuccessful episodes;
- no material deterioration in a protected service or ecological outcome.

If the target is missed, publish the result, failure modes and conditions under which the policy is better or worse. Do not tune on the held-out set and reuse it as confirmation.

## 10. Adaptation-effectiveness and counterfactual protocol

An intervention only earns verified resilience credit when a physical or institutional outcome is observed at a defined boundary.

Required chain:

1. Register the pre-intervention state and measurement process.
2. Register the proposed intervention and its causal mechanism.
3. Register expected service effects, externalities and maintenance obligations.
4. Define the comparison condition or counterfactual.
5. Record implementation evidence.
6. Measure service and ecological outcomes after implementation.
7. Independently verify measurements and intervention identity.
8. Report attribution uncertainty, spillovers and adverse effects.

Where possible, use matched controls, staggered rollout, randomized deployment or other defensible causal designs. Where those designs are impossible, label the result observational and explain the confounding.

Do not credit simulated savings, installed capacity, equipment uptime or a completed work order as verified risk reduction.

A service improvement at one site that shifts disruption to another is not a net resilience success.

## 11. Dynamic adaptive policy evaluation

Every pathway is evaluated under:
- earlier-than-expected hazard onset;
- delayed or missed observations;
- sensor failure and calibration drift;
- different hazard ordering;
- resource-price and supply-chain changes;
- delayed construction and maintenance;
- governance turnover and authority expiry;
- repeated disruptions before recovery is complete;
- the loss of the assumed backup region.

Report:
- trigger precision and missed-trigger rate;
- lead time remaining at trigger;
- action completion probability under resource constraints;
- pathway switching frequency and cost;
- stranded or locked-in capital;
- minimum service retained during transition;
- regret relative to hindsight-informed feasible pathways;
- authority and evidence violations;
- distributional and ecological consequences.

The hindsight comparator is a diagnostic upper bound, not an achievable policy. It must not be presented as a realizable strategy.

## 12. Implementation crosswalk and ownership boundaries

| Component | Reuse | New work required |
|---|---|---|
| Symtropy model-structure uncertainty | Existing structural alternatives and model-weight sensitivity research | Cross-domain holdout protocol and common result contract |
| Symtropy climate/ecology work | Planetary adaptation contract and flood-forage synthetic pilot | Multi-service decision fixtures |
| Symtropy water work | CivBench observability, active sensing and verified-loss research | Water-energy-health cascade adapter, not another hydraulic solver |
| Sol-Atlas | Existing spatial evidence and provenance ownership | Site and asset coverage qualification adapter |
| Mycelix | Existing identity, authorization, audit and governance primitives | Time-bounded emergency delegation and succession benchmark adapters |
| Symthaea | Existing discovery, planning and model exploration | Proposal-only interface with explicit epistemic uncertainty and abstention |
| Robotics | Existing sensing and inspection research | Calibrated observation and independent intervention receipts |
| GRO-Bench | Existing schema, scenario catalog and research contract | Decision episode, adaptive policy and evaluation receipt contracts |

No intelligence component authorizes its own consequential actions. No benchmark evaluator treats agreement as truth. No synthetic fixture earns field validation credit.

## 13. New research questions that could produce publishable results

1. **Structural robustness:** When do robust decisions remain stable across genuinely different causal mechanisms rather than parameter perturbations of one model?
2. **Observability economics:** When does an additional measurement outperform another unit of physical reserve or infrastructure capacity?
3. **Adaptive pathway reliability:** How do trigger delays, false alarms, authority gaps and switching costs change the value of adaptive plans?
4. **Failure-domain independence:** How often does apparent geographic or technical redundancy disappear when common providers, personnel, fuel, finance and legal authority are modeled?
5. **Distributionally safe continuity:** Can essential-service floors be preserved without systematically transferring disruption to less visible populations?
6. **Resilience debt:** Can maintenance, ecological depletion, reserve shortfalls and institutional fragility predict future failures better than asset age or conventional condition scores alone?
7. **Outcome attribution:** Which adaptation investments produce measured long-term risk reduction, and which mainly produce plans, assets or reporting activity?

A result should be considered a breakthrough only when it survives independent replication and held-out tests.

## 14. External research and benchmark anchors

The following are foundational comparators, not endorsements or claims that GRO-Bench has surpassed them:

- ClimateBench v2.0, October 2026: https://arxiv.org/abs/2610.04558
- CLIMAAX framework and toolbox: https://www.climaax.eu/handbook/
- World Bank Resilience Rating System: https://www.worldbank.org/en/brief/2024/04/25/resilience-rating-system-rrs
- World Bank Climate and Disaster Risk Screening: https://climatescreeningtools.worldbank.org/
- FEMA Resilience Analysis and Planning Tool: https://www.fema.gov/RAPT
- FEMA Hazus methodology and technical manuals: https://www.fema.gov/flood-maps/tools-resources/flood-map-products/hazus
- NIST Community Resilience Planning Guide, SP 1190: https://www.nist.gov/community-resilience
- IPCC AR6 WGII Chapter 17, decision-making under risk and deep uncertainty: https://www.ipcc.ch/report/ar6/wg2/chapter/chapter-17/
- ISO 14090 and ISO 14091: https://www.iso.org/
- Dynamic Adaptive Policy Pathways research: https://doi.org/10.1016/j.gloenvcha.2012.12.006
- Decision-making under deep uncertainty for wastewater infrastructure: https://doi.org/10.3389/fclim.2024.1355446

The CLIMAAX project and FEMA RAPT are evolving programmes. Before using them in a publication or external comparison, pin the exact release, documentation version, data snapshot and access date.

## 15. Staged implementation gates

### Gate A — Contract correctness
Validate the existing GRO JSON Schema, catalog and cross-field semantic rules. Add explicit rejection tests for status/claim-ceiling contradictions, missing provenance, invalid geometry evidence and incomplete model sets.

### Gate B — Synthetic decision oracle
Create a small, deterministic fixture with at least three distinct structures, five essential services, alternative intervention portfolios and explicit hard constraints. Compute per-model loss, feasibility, service deficits and regret.

### Gate C — Baseline reproduction
Implement expected-value, minimax and minimax-regret policies over identical inputs. Add CVaR only after a defensible probability model exists. Publish intermediate result tables.

### Gate D — Adaptive pathways and observability
Add trigger sequences, observation delays, value-of-information cases and abstention. Keep the observation model separate from the physical system model.

### Gate E — Adversarial qualification
Freeze hard negatives, run ablations and verify exact replay. Preserve all failed and incomplete cases.

### Gate F — Real-data integration
Only then connect versioned climate, terrain, hydrology, population and infrastructure data. Preserve native resolution and source identities.

### Gate G — Independent validation
Arrange a municipal, utility, research or civil-protection partner to establish actual measurement boundaries, ground truth and a credible counterfactual.

## 16. Immediate acceptance criteria for the next implementation

The first executable harness is complete only when it can:

- load a versioned decision episode and model-set manifest;
- distinguish model structures from stochastic realizations;
- reject missing or inconsistent evidence rather than silently impute safety;
- evaluate the same action set under each model;
- enforce hard service and authority constraints;
- calculate model-wise loss, feasibility and regret;
- calculate CVaR only from an explicitly declared probability distribution;
- report normalized service deficit and absolute unmet service separately;
- identify when additional observations can change a decision;
- reproduce deterministic outputs from a pinned input and evaluator digest;
- emit a receipt containing inputs, outputs, exclusions, failures and claim ceiling.

The initial executable result should be a comparison table and machine-readable receipt, not a site ranking or a dashboard.

## Final research position

The strongest contribution is not a new map or a larger prediction model.

It is a verifiable chain from imperfect evidence to constrained decisions, adaptive actions and measured human and ecological outcomes.

**GRO-Bench should make it harder for any institution—including Luminous—to claim resilience that it has not demonstrated.**
