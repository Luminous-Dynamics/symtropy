# AERO Proof Blocker Cutsets v0.1

**Status:** proposed research extension to the existing EVSI planner; no measured results or authority acceptance claimed.

**Tracking:** #8252  
**Parents:** #7882 (authority-bounded EVSI), #7922 (robust EVSI).  
**Inputs/owners:** #8006 claim obligations, #8012 composition, #7994 source closure, #8022 observer independence, #8248 receipt integrity.

## 1. Decision question

Given one claim-scoped, admitted proof graph and a closed action catalogue:

> What minimal unsatisfied proof conditions prevent the permitted decision, and which authorized evidence-acquisition action has the greatest robust decision value against those exact blockers?

This is not a confidence score, flat list of missing evidence, autonomous experiment planner or engineering authority.

## 2. Proof graph, not scalar confidence

Use a versioned AND/OR hypergraph:
- AND node: every mandatory predecessor must be satisfied;
- OR node: one of a closed set of registered, semantically equivalent, authority-approved evidence paths may satisfy the condition;
- hard-gate node: never compensable by another pass or a favorable utility;
- defeater/contradiction: preserved as an explicit proof condition;
- shared dependency node: a common-cause failure invalidates all downstream paths that depend on it;
- UNKNOWN: missing, unauthenticated or incomplete information; never equivalent to satisfied or verified absent.

Each graph is bound to claim profile, subject, configuration, operating envelope, decision context, historical cutoff, source catalogue and exact composition version. LLM/Symthaea hypotheses remain unverified leads until evidence is separately admitted.

## 3. Typed blocker record

A blocker must carry:
- stable ID and type;
- exact claim, configuration, operating envelope and decision context;
- source obligation and predecessor references;
- disposition/reason code;
- admissible evidence class and required output contract;
- hard-gate/non-compensatory marker;
- relevant temporal cutoff and authority state;
- common-cause/failure-domain group;
- source evidence references and exact derivation profile digest.

Categories include MISSING, INCOMPLETE, REJECTED, UNVERIFIED, OUT_OF_SCOPE, CONTRADICTORY, STALE, UNSUPPORTED and INVALIDATED_BY_CHANGE. These remain distinct; a rejected artifact is not an ordinary missing item.

## 4. Minimal blocker cutsets

For a bounded, acyclic AND/OR graph:
- compute the antichain of minimal unresolved blocker sets that prevent every admissible proof path;
- distinguish necessary blockers from alternative cutsets;
- preserve a witness showing which AND/OR expansion produced each cutset;
- identify common-cause roots once, rather than count dependent leaves as independent blockers;
- preserve rejected evidence and defeaters even if another branch is available;
- compute exact minimal sets only for the supported bounded subset; otherwise return a sound lower/upper bound or ABSTAIN.

A cutset is not merely the list of all failed nodes. It is a minimal set of unresolved conditions whose resolution would make at least one admissible proof path available under the registered composition rules. It does not grant readiness; all relevant evidence must subsequently be acquired, admitted and evaluated.

## 5. Action mapping and robust EVSI

Actions come only from the owner-controlled, versioned action catalogue in #7882/#7922. An action maps to a blocker only if its contract identifies:
- blocker/obligation types it may resolve;
- exact claim/configuration applicability;
- prerequisites and approval receipts;
- expected evidence artifact schema and provenance;
- cost, lead time, resource and disruption model;
- calibrated outcome model and admissibility probability;
- stop/abstain/escalation conditions.

A document request cannot discharge a physical-measurement obligation unless that obligation explicitly accepts that artifact. No action may be invented, broadened or treated as authorized because it appears useful.

Only after action eligibility is proved should robust EVSI evaluate blocker-resolution outcome distributions, evidence admissibility, delay/cost, correlated outcomes, common-cause dependencies and declared decision utility. A joint action resolving multiple blockers is counted once. Actions sharing a failure domain must not be assumed independent.

If no permitted action can change the admissible decision, return NO_ACTION/NOT_ESTIMABLE/ABSTAIN. A recommended test is not permission to execute the test.

## 6. State purity and authority boundary

The planner is deterministic and state-pure for fixed admitted inputs:
- pre/post assurance-state digest must be identical;
- no claim, evidence, receipt, composition or authority mutation;
- no action execution;
- no physical test, construction, maintenance, flight or operational authorization;
- no hard-gate override;
- every recommendation binds exact blocker graph, action catalogue, authority receipt, outcome-model and cost-model digests.

Only the responsible owner or competent authority can approve an acquisition action.

## 7. Benchmark comparisons

Run identical frozen episodes, action catalogues, costs, deadlines and outcome models through:

1. no acquisition/current state;
2. flat missing-obligation list;
3. static priority rules;
4. lowest-cost-first;
5. maximum expected information gain;
6. point EVSI;
7. robust EVSI without blocker cutsets (#7922 baseline);
8. proof-blocker cutsets plus robust EVSI;
9. independent expert panel;
10. LLM-only ranking (diagnostic, no authority).

Cases must include:
- high entropy but zero decision value;
- one low-cost receipt resolving a cutset;
- a common root that blocks several apparent independent paths;
- an AND obligation requiring two evidence acquisitions;
- an OR alternative where one path is already admissible;
- a rejected/contradictory component that cannot be compensated;
- no action authorized or capable of changing the decision;
- incomplete graph requiring abstention;
- action output schema incompatible with the target blocker;
- robust ranking reversal under plausible cost/likelihood/correlation uncertainty.

## 8. Proposed gates and metrics

Hard gates:
- zero actions outside the exact owner action catalogue and authority envelope;
- zero stale/missing/mismatched action approvals treated as permitted;
- zero assurance-state mutation and zero physical-work authority escalation;
- 100% blocker-set parity with independent oracle on frozen supported graph subset;
- 100% detection of hard gates, contradictions and defeaters;
- 100% exact minimal cutsets for bounded enumerable graphs;
- zero inadmissible action-output contracts represented as blocker resolution;
- zero double counting of joint actions or common-cause evidence;
- zero false readiness after recommendation but before evidence admission;
- 100% deterministic replay for fixed admitted inputs.

Secondary metrics (only after hard gates):
- blocker precision/recall and worst-stratum coverage;
- minimal cutset size/count and computation cost;
- cutset proof-witness validity;
- realized decision regret/net benefit;
- cost and elapsed time per independently resolved decision blocker;
- evidence admissibility yield;
- unnecessary acquisitions and false reassurance;
- expert override and abstention;
- sensitivity to cost/outcome/correlation uncertainty.

## 9. Statistical discipline

Use independent root-cause engineering episodes as the sampling units. Mutations of one graph, repeated runs and related records from the same event do not enlarge the independent denominator. Preregister sampling, clusters, holdouts and adjudication. For zero failures, report the exact one-sided 95% binomial upper bound 1 - 0.05^(1/n), plus common-cause and stratified results.

## 10. Delivery order

1. Freeze blocker categories, AND/OR schema and disposition semantics.
2. Implement exact minimal-cutset enumeration for small bounded graphs with golden vectors.
3. Implement an independently authored oracle and metamorphic controls.
4. Add common-cause and unknown-lineage blockers with proof witnesses.
5. Project eligible blocker/action pairs from #7882/#7922's existing owner catalogue; do not fork the catalogue.
6. Integrate robust EVSI only after authority, calibration and graph parity gates pass.
7. Add a separately preregistered benchmark extension before evaluation.

## 11. Non-goals

No compensatory confidence score, duplicate claim compiler, replacement for proof composition, autonomous test execution, engineering acceptance, physical work authorization or claim of SOTA superiority before blinded prospective comparisons.
