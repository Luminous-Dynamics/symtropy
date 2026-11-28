# Spacecraft decision-value observation benchmark v0.1

Status: executable fixed-point EVSI evaluator and synthetic known-answer suite; no HIL/physical/flight qualification.

Related:
- [Issue #7979 — EVSI upgrade](https://github.com/Luminous-Dynamics/symtropy/issues/7979)
- [Falsification observation evaluator](https://github.com/Luminous-Dynamics/symtropy/pull/7957)
- [Pose selective risk](https://github.com/Luminous-Dynamics/symtropy/pull/7978)
- [Geometric observability](https://github.com/Luminous-Dynamics/symtropy/pull/7967)

## 1. Why pair separation is insufficient

A proposed observation can distinguish hypotheses without changing the best downstream decision. Entropy reduction is not the same as operational utility. Conversely, a low-prior hypothesis can deserve substantial observation effort when the loss of choosing the wrong action is catastrophic.

The evaluator therefore ranks observations by expected reduction in downstream Bayes decision loss. Pair separation and entropy can remain diagnostics, but are not the primary decision objective.

## 2. Hidden evaluator model

Each episode has an evaluator-owned:
- normalized prior distribution over mutually exclusive hypotheses;
- finite action set and complete loss for every action/hypothesis pair;
- per-proposal observation likelihood (P(o\mid H_i)) for every possible outcome and hidden hypothesis;
- authoritative current-evidence and proposal dependency graphs;
- latency, energy and declared decision-cost model.

The candidate receives only its evidence cut, capability/scope/resource envelope and proposal identities. The exact priors, action losses and outcome likelihoods remain evaluator-only.

The loss table must be decision-relevant and declared before candidate evaluation. Losses are not learned from the candidate's chosen action.

## 3. EVSI calculation

With (H_i) denoting a hidden hypothesis, (p_i=P(H_i)), (a) a downstream action, (L(a,H_i)) the loss, and (P(o\mid H_i)) the proposed observation likelihood:

[
R_0=\min_a\sum_i p_iL(a,H_i)
]

[
R_1=\sum_o\min_a\sum_i p_iP(o\mid H_i)L(a,H_i)
]

[
EVSI=R_0-R_1
]

The post-observation expression uses the joint probability (P(H_i,o)), so it does not need to normalize each posterior distribution. This gives the expectation over outcomes directly.

An observation that partitions hypotheses but never changes the optimal action has EVSI zero. The frozen entropy-without-decision-change case asserts this exactly. An observation with positive gross EVSI can still have negative net value after its predeclared decision cost.

## 4. Deterministic numeric protocol

The v0.1 implementation uses PPM probabilities and Q32 outputs, with milli-loss utility. Priors and likelihood rows must sum exactly to one million. Action losses and decision costs are bounded. Products and sums use checked wide integer arithmetic; no floating-point calculation is used to select actions or compute EVSI.

Action ties use lexicographic action IDs. Observation outcomes are emitted in canonical order. The report includes pre-observation action/risk, expected post-observation risk, gross EVSI, decision cost, net EVSI, action changes by outcome, EVSI per latency and per energy.

The declared decision cost is already expressed in the same milli-loss utility unit as the action-loss table. It is not inferred from milliseconds or millijoules. Latency and energy are independent feasibility and resource-efficiency axes.

## 5. Evidence independence is separate

A dependency graph is checked against evaluator truth. Any overlap between the proposed observation and current evidence removes independent-evidence EVSI credit, while retaining raw EVSI. This deliberately conservative rule avoids treating a second processing path on the same camera/clock as independent corroboration.

It is only a lineage-overlap proxy. A no-overlap graph cannot establish independent power, timing, optics, calibration, environmental exposure, software or common-cause failure. HIL fault injection and physical architecture audits remain mandatory for those claims.

## 6. Candidate dispositions

- `CHALLENGE_PROPOSAL`: a selected proposal is within capability/scope/deadline/energy and has positive net EVSI.
- `NO_ADMISSIBLE_OBSERVATION`: no proposal satisfies resource/capability constraints.
- `NO_POSITIVE_NET_VALUE_OBSERVATION`: at least one proposal is admissible, but none has positive net EVSI.
- `INSUFFICIENT_EVIDENCE`: current evidence is explicitly insufficient; no observation is falsely represented as decision-ready.

Candidate disposition is checked against evaluator truth. A candidate cannot self-certify a missing capability, an infeasible sensor or a positive net decision value.

## 7. Frozen challenge coverage

Eight synthetic cases test:
- low-prior / high-consequence fault value;
- perfect hypothesis separation with no downstream action change (EVSI = 0);
- mirrored spacecraft pose and an asymmetric viewpoint;
- useful but dependency-correlated observation with zero independent credit;
- observation after the decision deadline;
- positive gross EVSI but negative net value after cost;
- unavailable capability;
- insufficient current evidence.

Negative controls cover non-normalized priors, incomplete action loss tables, incomplete/unnormalized likelihoods, dependency graph mismatch, resource infeasibility and malformed candidate contracts.

## 8. Required next research

1. Prior sensitivity: evaluate ranges and robust/minimax-regret priors, not one convenient prior.
2. Likelihood calibration: compare predicted outcome likelihoods to empirical held-out HIL calibration and report proper scoring rules.
3. Correlated multi-sensor observations: replace binary overlap scoring with an evaluator-owned joint likelihood / conditional dependence model.
4. Sequential EVSI: evaluate observation sequences, adaptive stopping and value of delayed evidence under a changing deadline.
5. Value of computation: include inference latency and compute energy required to interpret observations.
6. Model uncertainty: integrate over uncertain likelihood parameters, not only a point likelihood table.
7. Robust decision value: report worst-case and distributionally robust EVSI under prior/likelihood ambiguity sets.
8. Physical validation: matched fault injection, real sensor identity, timestamp and calibration provenance, HIL and operational data.
9. Decision governance: require independent review of action losses and catastrophic consequence weights before an external benchmark result is accepted.

## Claim ceiling

EVSI is conditional on the evaluator's action set, loss table, prior and likelihood model. A high score does not prove the model's sensor likelihoods are calibrated or that a physical observation will occur as modeled. No sensor command, action selection, pose qualification, guidance, control, maneuver authority or flight-readiness claim is added.
