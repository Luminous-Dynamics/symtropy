---
title: GRO-Bench Historical Known-Future and Cost-Efficiency Benchmark
version: 0.1
status: research-protocol-proposal
owner: research/resilience/decision-science
evidence_class: literature-grounded-benchmark-protocol
related:
  - GLOBAL_RESILIENCE_OBSERVATORY_BENCHMARK_V0_1.md
  - GRO_DECISION_ROBUSTNESS_AND_ADAPTIVE_PATHWAYS_EXPERIMENT_V0_1.md
  - GRO_DECISION_ORACLE_SYNTHETIC_V0_1.json
---

# GRO-Bench Historical Known-Future and Cost-Efficiency Benchmark V0.1

**Status:** Research protocol and reproduction plan. No replication or superiority result is claimed.

## 1. Why this benchmark matters

Liu, Pianosi and Mijic (2026) provide a particularly relevant state-of-practice comparator:

Liu, L., Pianosi, F. and Mijic, A. (2026). “A benchmarking framework to enhance cost-efficiency in water systems resilience planning under deep uncertainty.” *Journal of Cleaner Production*, 548, 147850. Published 5 March 2026. DOI: https://doi.org/10.1016/j.jclepro.2026.147850.

The article proposes a pre-implementation, historical-climate benchmark for comparing decision-making under deep uncertainty (DMDU) approaches. It simulates planning decisions as though they had been made before a historical climate sequence was known, then evaluates those decisions against the subsequently observed climate. A separate “known-future” experiment uses observed future climate as a theoretical cost-optimal reference.

The Luton, UK fluvial-flood proof of concept reports that an initial refinement of a real-options approach increased total cost by 16.5% while reducing accumulated resilience deficit by 74.7% relative to the original real-options configuration. The paper explicitly presents this as a simplified proof of concept: it uses a fixed annual resilience threshold, undiscounted cost, one primary climate stressor, simplified intervention construction timing and a single case study. The threshold is chosen arbitrarily for demonstration rather than calibrated to observed flood damage.

These results are an important reference point. They are not a universal expected improvement, a causal field result, or a result GRO-Bench has reproduced or surpassed.

### The critical comparison design

The paper distinguishes three experiments:

1. **Known-future:** an infeasible-in-practice, hindsight-informed optimization using the actual observed future climate. This establishes a theoretical reference, not a deployable policy.
2. **Original real options:** scenario-tree planning using 37 CMIP6 GCM projections, selecting a model using recent historical performance at decision points, and making staged decisions.
3. **Refined real options:** stage-wise extreme-focused uncertainty characterization, a declared uncertainty range, sampled scenarios, baseline resilience assessment, and multi-objective trade-off analysis for candidate portfolios.

The historical demonstration defines a planning decision at 1980, uses 1950–1979 as the past-information period, and evaluates the planning period 1980–2019. It uses HadUK daily precipitation and temperature at approximately 1 km and 37 CMIP6 GCM projections. The intervention archetypes are constructed wetlands, regenerative farming, floodplain restoration and urban green space. The original and refined real-options experiments make decisions in approximately ten-year stages.

This is valuable because it tests the decision process, not merely the hazard forecast.

## 2. Research claim and limits

The GRO hypothesis is:

**An evidence-qualified, multi-service, structural-uncertainty-aware and non-anticipative adaptive policy can improve lifecycle cost-efficiency and verified capability retention over strong static and DMDU baselines, while preserving non-compensable service, equity, rights, ecological and authority constraints.**

This is a hypothesis requiring prospective and held-out testing.

GRO does not claim:
- to outperform CMIP6 or climate models at climate prediction;
- to have reproduced Liu et al.'s numerical findings;
- to improve resilience by 74.7% on another catchment;
- that a hindsight known-future oracle is an implementable decision method;
- that historical climate alone establishes performance under future climate regimes;
- that a simulated deficit reduction is a verified physical service outcome.

The primary contribution sought is a more complete, replayable and distribution-aware evaluation of decisions made under uncertain evidence.

## 3. Reproduction track R0 — exact comparator before extension

Before modifying the published method, establish a reproducible reproduction target.

### 3.1 Protocol to pin

Record the exact:
- article version and supplementary-material files;
- data source, product, version, spatial domain and resolution;
- hydrological model version, parameter set and calibration domain;
- climate model member identities, historical/forcing experiment and time alignment;
- 1950–1979 information cut-off and 1980–2019 evaluation period;
- GCM-to-scenario mapping and climate-extreme calculation;
- original real-options decision rule;
- refined real-options uncertainty-range and sampling rule;
- intervention parameterization, bounds, capital costs and operating costs;
- resilience-metric calculation, annual threshold and objective;
- optimization algorithm, population, generations, convergence rule and seed policy;
- exact evaluation denominators and failed/invalid run handling.

The publisher's article states that baseline model setup, data inputs, metric equations and performance evaluation are summarized in a 2 MB supplementary Word document. The publisher link was discovered, but the document could not be retrieved in this pass. A reproduction cannot be claimed until those exact files are obtained, pinned and independently checked. Do not reconstruct unavailable details from a prose abstract and call it an exact reproduction.

### 3.2 Known-future comparator

Implement the known-future experiment only as a hindsight diagnostic:

- the evaluator may use the realized 1980–2019 climate sequence;
- the decision policy under test must not access any future observations after its historical cut-off;
- the evaluator solves for the lowest-cost feasible intervention sequence under the declared resilience target and available action set;
- all known-future results are stored in a separate sealed evaluation artifact;
- the known-future policy is never included among the deployable baseline policies.

It provides a lower-bound cost reference conditional on the model, action set, cost accounting and constraints. It is not necessarily the true global lower bound for the real world: model misspecification, omitted actions, construction constraints and the chosen objective can all limit it.

Report at least:
- realized policy cost;
- known-future cost;
- cost gap and ratio to the known-future reference;
- realized resilience/service deficit;
- years or episodes below the target;
- maximum deficit and accumulated deficit;
- the hindsight oracle's assumptions and feasible action set.

Never let the known-future output influence policy tuning on the held-out evaluation period.

### 3.3 Original and refined real-options reproduction

Implement the original and refined real-options methods under their published rules before changing them.

The paper's main-text experiment settings provide a concrete reproduction checklist:

| Published component | Original real options | Refined real options |
|---|---|---|
| Planning stages | Four approximately ten-year stages, beginning in 1980 | Same staged structure |
| Climate stressor | Scaled annual daily precipitation 90th percentile (SP90) | Stage maximum SP90 |
| GCM selection / uncertainty | Select projection with lowest recent 20-year mean SP90 bias at each decision point | Use historical mean of decadal maximum SP90 to select a projection; construct a stakeholder-perceived ±0.15 uncertainty range |
| Scenario sampling | 37 CMIP6 GCM projections in the scenario tree | 40 sampled uncertainty scenarios within the declared range |
| Portfolio evaluation | Single-objective cost minimization per scenario subject to annual resilience threshold | Business-as-usual resilience assessment, then multi-objective cost/resilience optimization for failure scenarios |
| Selection rule | Prioritize the portfolio from the selected most-trusted GCM | Prioritize portfolios inversely to baseline robustness |
| Resilience threshold | 0.7 annual resilience | 0.7 annual resilience |
| Metric aggregation | Equal weights in normalized resilience metrics | Equal weights in normalized resilience metrics |
| Cost treatment | Undiscounted capital and operating costs in main experiment | Same in main experiment |
| Construction time | Not explicitly simulated in the main experiment | Not explicitly simulated in the main experiment |

The paper describes the ±0.15 range, 40 random scenarios, equal metric weights and 0.7 threshold as proof-of-concept settings, not universal values. The original GCM-selection rule uses a 20-year historical bias window. The refined rule focuses on stage-wide extremes, rather than assuming the single projection that best matched the preceding period will remain best in the next stage.

The known-future experiment uses observed future climate, optimizes cost while meeting the threshold every year, and acts as a hindsight reference. The paper uses NSGA-II for optimization, with population size 100 and 10,000 generations for its reported known-future computation. Exact optimizer settings, convergence diagnostics, all intervention inputs and supplement-derived resilience equations must be pinned from the supplement before claiming exact replication.


Important reproduction details include:
- use the model-selection rule as described, not a newly invented model ranking;
- preserve the published staged decision timeline;
- preserve the distinction between the 37 climate-model scenario branches and any probabilities (the set of projections is not automatically a calibrated probability distribution);
- preserve the stated uncertainty-range and random-scenario generation in the refined method;
- use identical feasible intervention options and lifecycle-cost boundary in the paired comparison;
- record seeds, optimizer settings, model-member failures and non-convergence.

If the original supplement or code cannot be obtained, report a transparent protocol-inspired implementation, not an exact reproduction.

### 3.4 What the published benchmark does not yet establish

The article is a valuable decision benchmark, but its authors explicitly identify simplifications and research opportunities. GRO should reproduce it faithfully and then test these gaps rather than imply they are defects that invalidate the study:

- The demonstration uses a catchment-lumped WSIMOD conceptual model and river flow at the catchment outlet, not parcel-level inundation, household service delivery or full water-network operations.
- Its annual resilience index uses normalized event-shape measures with equal weights. The paper notes that the weights are a simplifying assumption and that the resulting score is abstract without a validated relationship to observed flood damage.
- The annual target of 0.7 is arbitrary in the proof-of-concept; the authors recommend calibrating a meaningful target against observed damage or other tangible impact evidence.
- The primary uncertainty is extreme precipitation. Inflation, price escalation and other uncertainty families are excluded from the main demonstration to keep it tractable.
- The original real-options strategy selects a GCM using preceding historical bias. The paper reports that this can miss long-term trends and timing of variability, with prolonged underinvestment in its case.
- The refined method uses SP90. The authors note that this stressor does not always reflect the severity or impact of extremes and suggest testing wet-spell duration and intensity-duration-frequency curves.
- Construction time is not represented in the main optimization. The paper reports additional sensitivity work on construction time and discount rates in its supplementary material; those exact settings must be pinned when reproducing the supplement.
- The main cost calculation is undiscounted and excludes economic uncertainty. A cost-efficiency extension should explicitly vary inflation, discounting, operating cost, maintenance, replacement and implementation lead time.

These points define GRO's next experiments. They do not justify claiming superiority from adding more indicators. Any extension must demonstrate better held-out decisions and measured service outcomes against the exact reproduced baseline.


## 3.5 Reproduction acceptance

Before calling R0 reproduced, publish:
- the exact supplementary-file hashes and retrieval date;
- a table matching every published methodological setting;
- a known-answer result table against the article's reported costs and deficits;
- sensitivity and optimizer convergence evidence;
- every deviation, unsupported input and failed run;
- an explicit label distinguishing exact reproduction, partial reproduction and protocol-inspired implementation.

A successful exact reproduction would establish only that the published experiment can be replayed under the pinned inputs and software. It would not establish field performance or transfer to another watershed.

## 4. GRO extension track E1 — from flood resilience to essential-service resilience

The Luton study uses river-flow resilience at a catchment outlet. GRO should preserve this physical performance metric while extending the service boundary.

Represent the coupled system as a time-dependent network of states and dependencies. Candidate service dimensions include:

| Service | Example measurable boundary |
|---|---|
| Water | Quality-released potable volume delivered to the declared household / critical-facility boundary |
| Energy | Reliable kWh available to critical loads, with quality and duration requirements |
| Health | Critical care capacity and medical supply continuity |
| Food | Safe food availability at distribution or consumption boundary |
| Communications | Reachable emergency and essential coordination coverage |
| Transport | Critical-route accessibility and travel-time reliability |
| Sanitation | Safe collection, treatment and discharge compliance |
| Ecological | Catchment, habitat and environmental-flow thresholds with an explicit spatial boundary |

The service owner must define the measurement boundary, minimum requirement, units, population denominator, evidence quality and uncertainty. Installed capacity or asset uptime is not delivered-service evidence.

### 4.1 Service deficit vector

For service s, group g and time t:

A(s,g,t) = min(1, q_verified(s,g,t) / q_required(s,g,t))

D(s,g) = integral max(0, 1 - A(s,g,t)) dt

U(s,g) = integral max(0, q_required(s,g,t) - q_verified(s,g,t)) dt

Publish normalized deficit D and absolute unmet service U separately. Do not reduce q_required after displacement, access loss or demand suppression. Unknown or unmeasured delivery is not silently assigned a score of zero or one.

Retain the physical flood or hazard metric, but add:
- time below every service floor;
- duration and magnitude of service deficits;
- time to minimum-safe and normal-service restoration;
- worst-affected group and location;
- water, energy and material balance residuals;
- ecological losses, restoration time and downstream spillovers.

### 4.2 Distributional and non-compensable constraints

An aggregate score cannot hide failures of critical services or protected groups.

For each preregistered group, report minimum service availability, cumulative deficit, absolute unmet demand and recovery time. Use a disjoint population partition for whole-population aggregation; report overlapping intersectional groups as additional slices without double-counting the total.

Water quality, health-critical power, minimum safe shelter, rights protections and protected ecological thresholds are hard constraints or separately visible failure outcomes. A lower cost or higher average service cannot compensate for their violation.

## 5. GRO extension track E2 — more uncertainty than climate alone

The original paper deliberately focuses on one dominant uncertainty source for clarity. GRO's second-stage benchmark should add one uncertainty family at a time, then test their interactions.

- **Climate and hazard:** precipitation, drought, heat, flood, wildfire, smoke, compound-event order and nonstationarity.
- **Model structure:** alternative causal pathways, hydrological representations, infrastructure topology and common-cause dependency.
- **Parameters:** calibration and parameter ranges within each registered structure.
- **Observation:** sensor coverage, missingness, time alignment, stale data, measurement bias and evidence resolution.
- **Socioeconomic:** demand, population change, prices, supply-chain availability and maintenance cost.
- **Delivery:** project lead time, construction delay, repair capacity, workforce and procurement availability.
- **Institutional:** authority continuity, funding commitments, governance turnover, emergency delegation expiry and inter-agency cooperation.
- **Ecological:** environmental-flow thresholds, catchment degradation, soil and habitat response, irreversible loss and restoration lag.

Do not collapse these into one random seed. Every uncertainty family must have its own identifier, generation or evidence method, plausible range, calibration status and known omissions.

### 5.1 Probability discipline

A list of climate-model structures is not automatically a probability distribution.

- Use expected loss, Bayes risk, EVSI and CVaR only when the relevant probability measure is justified and pinned.
- When probabilities are not defensible, report model-wise outcomes, bounded-weight sensitivity, minimax loss, minimax regret and robust feasibility.
- Preserve per-model decision reversals.
- Keep aleatory sampling inside a model separate from epistemic uncertainty across structures.

## 6. Baseline tournament

Use baselines for the task they actually perform. Do not turn this into one undifferentiated leaderboard.

| Policy / method | Role in the comparison | Required qualification |
|---|---|---|
| Status quo / no intervention | Negative and cost floor | Same event and service boundary |
| Static best-estimate plan | Conventional deterministic planning | Pin information and objective |
| Expected-cost / Monte Carlo | Probabilistic decision baseline | Defensible joint probability model |
| Original real options | Direct 2026 reproduction target | Published staged rule and scenario tree |
| Refined real options | Direct 2026 reproduction target | Published extreme-focused uncertainty/refinement |
| Robust Decision Making | Stress-test robust plans | Same scenario set and action budget |
| Minimax / minimax regret | Prior-free robust baselines | Same bounded structural model set |
| Dynamic Adaptive Policy Pathways | Sequential trigger-based planning | Same observations, lead times and switch costs |
| DAPP with changing objective regimes | Revisable objectives | Same authorized regime schedule and protected invariants |
| Expert tabletop / continuity plan | Operational baseline | Preregistered scenario and independent scoring |
| GRO integrated policy | Evidence-qualified cross-domain decision policy | No hidden information or privileged resource access |

### Fair comparison

Every policy gets the same:
- historical information cut-off;
- source snapshots and model-set registry;
- candidate interventions and lifecycle cost assumptions;
- service requirements and protected constraints;
- compute and action budgets;
- decision opportunities and construction lead times;
- observation opportunities and sensing costs.

Only the evaluator can see the sealed future outcome data. No policy, model-selection rule or human analyst may revise a decision after seeing the test outcome and still score that episode as prospective or held-out.

## 7. Temporal evaluation and leakage controls

The historical known-future method is powerful but vulnerable to overfitting if the benchmark reuses the future period during model selection or parameter tuning.

For GRO, use rolling-origin or blocked time evaluation:

1. Freeze the historical information cut-off T.
2. Fit/calibrate models and decision rules only with data available on or before T.
3. Freeze the action set, objective regime, service floors, policy, thresholds and source manifest before evaluating the next period.
4. Run the policy without future observations or hidden model identity.
5. Compare the policy's decisions with the observed held-out period using a separate evaluator.
6. Advance to a later T only after the prior episode's sealed result is recorded; never allow test-period feedback to leak backwards into earlier decisions.
7. Retain failures, missing forecasts and unavailable interventions in the denominator.

Use multiple cut-offs and, where possible, multiple independent watersheds or utility networks. A sequence of annual values from one catchment is not a sequence of independent benchmark samples.

### Independent unit

The primary independent unit should be a site/watershed/network × planning episode, with explicit temporal blocks. Cluster bootstrap or other dependence-aware uncertainty methods should operate across genuinely separate catchments, sites or episodes rather than treating correlated days or adjacent years as independent observations.

The sample size and power analysis must be preregistered from the independent unit and primary outcome. A large number of daily time steps does not substitute for independent networks.

## 8. Objective-regime benchmark — changing the ends without goalpost fraud

Nakashima et al. (2026) extend DAPP to include changes in objective regimes, not only transitions between adaptation actions:

Nakashima, T., Oyama, T., Suzuki, K. and Wada, R. (2026). “Dynamic Adaptive Pathways Planning with Changing Criteria for Cross-Sectoral Climate Adaptation.” *Procedia Computer Science*, 288, 11–20. DOI: https://doi.org/10.1016/j.procs.2026.08.180.

This is an important extension for a 50–100 year civilizational resilience programme. Public priorities, resource preferences and the relative importance of non-protected co-benefits can legitimately change. But an optimizer must not rewrite a failure threshold after the outcome is observed.

### Separate invariant protections from revisable preferences

**Protected invariants** include valid rights, non-discrimination, minimum essential-service floors, safety and legally protected ecological constraints. GRO does not treat these as free optimization weights. Changing a protected invariant requires a separate lawful and legitimate governance process, not an optimizer.

**Revisable objectives** may include development sequencing, higher-than-minimum service quality, mitigation pace, public investment preferences and the relative ranking of non-protected co-benefits. These can change through an authorized, transparent process.

Every objective regime should be versioned with:
- regime identifier and previous-regime reference;
- authorized decision body and signed decision receipt;
- effective time, review date and expiry/reconsideration trigger;
- evidence, rationale, public participation and dissent;
- metric definitions, thresholds and optional weights;
- affected communities and expected distributional changes;
- comparison of decisions under the old and new regimes.

### Frozen adversarial cases

1. **Retrospective goalpost change:** a target is lowered after seeing the outcome so a failed intervention becomes a success. Reject retrospective rescoring.
2. **Unauthorized objective mutation:** an AI/optimizer modifies a protected service floor or objective regime without an authenticated authority receipt. Reject.
3. **Legitimate prospective change:** an authorized body changes a revisable objective regime with a valid effective date. Preserve both versions, recompute a separate prospective policy and show which recommendations change.
4. **Regime uncertainty:** two or more legitimate future objective regimes are plausible. Report pathways robust to each, and show where preference rankings change. Do not assign probabilities without a defensible basis.
5. **Frozen historical evaluation:** score past outcomes using the regime that was actually operative at the time. A new regime may support a counterfactual re-evaluation, but it cannot overwrite the original historical score.

## 9. Primary outcomes and proposed targets

All values below are research targets, not achieved GRO performance or universal safety thresholds.

| Dimension | Primary / secondary measure | Initial target |
|---|---|---|
| Cost-efficiency | Lifecycle cost versus cumulative essential-service deficit | Improve the Pareto frontier over the strongest matched non-clairvoyant baseline |
| Resilience deficit | Frequency, maximum magnitude and accumulated deficit | At least 10% reduction in accumulated deficit at matched lifecycle cost on held-out episodes |
| Minimum capability | Worst-service and worst-group floor breaches | Zero hard-floor breaches in the frozen qualified suite |
| Decision quality | Maximum structural-model regret | At least 20% lower than the strongest matched static baseline on held-out structures |
| Robust viability | Reachable initial information states with one viable non-anticipative policy | At least +10 percentage points over the strongest matched static policy at equal cost, with approximation error reported |
| Adaptation | Trigger timeliness and pathway switching cost | No trigger counted as useful if it arrives after the required lead time |
| Equity | Worst-group cumulative deficit | No aggregate improvement may conceal deterioration beyond a preregistered protected-group bound |
| Ecology | Threshold breach, duration and recovery | No unreported protected-threshold breach |
| Reproducibility | Frozen input/evaluator digests and deterministic replay | 100% identical deterministic receipts under pinned environments |
| Evidence integrity | Missing/stale/unauthorized evidence accepted as current | Zero in frozen adversarial fixtures |

The 10% deficit and 20% regret targets must be preregistered as primary endpoints with sample-size justification and paired uncertainty intervals. If the targets are not met, publish the miss and the regimes where each baseline performs better.

### Cost-efficiency is not a single score

Publish the full cost–service-deficit Pareto frontier. Do not subtract lives, rights, ecological losses or water-quality failures from money using unreviewed conversion weights.

Report net present value only with explicit discount-rate sensitivity, inflation/price assumptions, renewal timing, residual value, maintenance and decommissioning obligations. Also report undiscounted quantities so results are not hidden by the discount rate.

## 10. Reproduction and implementation phases

### R0 — exact literature reproduction

Obtain the article's supplementary files and pin the published Luton setup. Implement the known-future, original real-options and refined real-options experiments exactly. Archive input hashes, parameter tables, optimizer settings and result tables. If any item is unavailable, label the work protocol-inspired rather than reproduced.

### R1 — deterministic decision contracts

Use the existing gro-decision-evaluator for:
- model/action completeness;
- service floors;
- per-model regret and minimax;
- cost-envelope matched regret;
- deterministic receipts.

Do not build another robust optimizer if the existing Symthaea decision-value owner already provides a qualified prior-free primitive. GRO owns the domain loss and acceptance contracts.

### R2 — information-state viability

Use the existing set-valued belief-state evaluator to test passive versus diagnostic observation policies under partial observability. Receipts must include the full reachable policy tree, reachable belief counts and the shared observation vocabulary. The policy must never branch on hidden model identity.

### R3 — multidomain historical episodes

Add water-energy-health/communications dependencies and explicit service boundaries. Begin with a synthetic suite, then use public historical datasets with source resolution retained. A one-catchment result is not a global generalization claim.

### R4 — adaptive pathways and objective regimes

Test observation delays, trigger shifts, lead times, capital lock-in, objective regime transitions, emergency authority expiry and common-cause backup failures. Protected constraints remain separate from revisable preferences.

### R5 — independent field outcome evaluation

Partner with a utility, municipality or independent research group. Define a verified measurement boundary, baseline, intervention identity, matched comparator or causal design, follow-up period, spillover register and adverse-event protocol. Synthetic or retrospective results do not qualify as field validation.

## 11. Data and reproducibility caveat

The Liu et al. paper states that data used in the study are summarized in its Supplementary Material, and that model inputs and setup details are in the supplement. This protocol does not claim those files have been independently obtained or validated by Luminous Dynamics.

The exact Luton supplementary inputs and optimization implementation must be pinned before an exact replication claim. A separately constructed public-data case is valuable, but it is a new case and not a reproduction of Luton.

For later site comparisons, keep data products, native resolution, licenses, spatial/temporal coverage, calibration domains, processing lineage and uncertainty visible. Resampling does not increase source information.

## 12. Related standards and literature

- Liu, L., Pianosi, F. and Mijic, A. (2026), *Journal of Cleaner Production* 548, 147850. DOI: https://doi.org/10.1016/j.jclepro.2026.147850.
- Nakashima et al. (2026), Dynamic Adaptive Pathways Planning with Changing Criteria for Cross-Sectoral Climate Adaptation. DOI: https://doi.org/10.1016/j.procs.2026.08.180.
- ClimateBench v2.0 (2026), probabilistic physical, observational and out-of-distribution climate-model evaluation: https://arxiv.org/abs/2610.04558.
- ISO 22372:2025, Security and resilience — Community resilience — Guidelines for infrastructure resilience: https://www.iso.org/standard/50275.html.
- CLIMAAX Climate Risk Assessment Framework and Toolbox: https://www.climaax.eu/handbook/.
- NIST Community Resilience Planning Guide and lifeline infrastructure research: https://www.nist.gov/community-resilience.

## Final benchmark position

GRO should not claim that a more elaborate optimizer is automatically a better resilience system.

The strongest test is whether a policy:
- uses only information actually available at the decision time;
- preserves essential services across qualified structural alternatives;
- adapts when observations and priorities legitimately change;
- maintains the rights and ecological protections it was charged to preserve;
- spends less for the same verified service outcome, or delivers more service at the same lifecycle cost;
- remains independently reproducible and accountable after the event.

The historical known-future protocol gives GRO a serious external decision-science baseline. The multi-service, partial-observability and governed-objective extensions provide a route to a distinct research contribution. Neither is evidence of superiority until the reproduction and held-out experiments are completed.
