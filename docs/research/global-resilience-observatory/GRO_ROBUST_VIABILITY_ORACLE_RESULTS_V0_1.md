---
title: GRO-Bench Finite-Horizon Robust Viability Oracle Results
version: 0.1
status: synthetic-calculation-report
owner: research/resilience/simulation
evidence_class: synthetic
related:
  - GRO_ROBUST_VIABILITY_ORACLE_SYNTHETIC_V0_1.json
  - GRO_DECISION_ROBUSTNESS_AND_ADAPTIVE_PATHWAYS_EXPERIMENT_V0_1.md
---

# GRO-Bench Finite-Horizon Robust Viability Oracle Results V0.1

**Claim ceiling:** Synthetic contract consistency only.  
**Purpose:** Record the known-answer semantics for a finite-horizon robust viability kernel.  
**Not a physical model, real-world safety result, climate forecast, field validation or external benchmark comparison.**

## 1. Fixture

The checked-in fixture contains:
- 3 structurally distinct synthetic models;
- 3 observable system states;
- 3 candidate actions;
- 2 disturbances per model;
- 2 decision steps;
- 2 declared initial states.

The states healthy and strained are inside the synthetic safe set. The state failed is outside it.

The model names describe intentionally different synthetic transition rules: local capacity limitation, dependency cascade and common-cause failure of centralized backup.

## 2. Mathematical contract

Let K be the terminal safe set and V[t+1] the robustly viable states one step later. A state x is viable at time t exactly when it is safe and there exists one action a such that, for every registered model m and every disturbance w in that model's declared set:

next_state(m, x, a, w) is in V[t+1].

The action is selected once for the observed state. It is not selected separately for each hidden model or future disturbance. The next state is assumed to be observed before the next policy decision.

This is a finite, fully observed state-feedback policy. Partial observability requires a belief-state or information-state formulation and is not claimed here.

## 3. Known-answer result

The finite-horizon evaluator returns:
- robust viable initial states: healthy, strained;
- initial-state coverage: 2 / 2 = 1.0;
- one policy rule per time step and viable observed state;
- the action independent_reserve for both states at both steps.

The central reserve is rejected as a robust policy because the common-cause model can disable it during a compound disruption. The independent reserve preserves the successor safe set across all three model structures and both disturbances.

This demonstrates the core non-anticipativity rule: one action works across the model set, rather than granting the policy privileged knowledge of which model is active.

## 4. Adversarial counterexample

The unit-test counterexample modifies the common-cause model so that the independent reserve also fails under compound disruption.

The evaluator then returns:
- robust viable initial states: empty;
- robust viability coverage: 0.0.

This is a useful hard negative: apparent resilience disappears when a backup's independence assumption is falsified. It also shows why redundancy must be assessed by failure-domain independence, not by counting backup assets.

## 5. Integrity checks

The Rust evaluator validates:
- schema/status/claim ceiling;
- unique state, action, model, disturbance and initial-state identifiers;
- valid initial and successor state references;
- full transition-matrix coverage for every state/action/disturbance combination;
- no duplicate transition rows;
- declared safe-set membership;
- deterministic policy output;
- SHA-256 binding to the exact input bytes.

An incomplete transition matrix or unknown successor is rejected, not silently dropped.

## 6. Limits and next experiment

This oracle is intentionally tiny. It does not yet model:
- physical service quantities, water quality, energy or ecological thresholds;
- resource budgets, reserve depletion or action switching costs;
- partial observability, stale observations or active sensing;
- state-estimation error or uncertainty over the transition function;
- population subgroups, distributional consequences or authority constraints;
- stochastic transition measures, confidence intervals or statistical superiority.

The next experiment should extend the finite-state model with multidimensional service and reserve state, explicit costs and lead times, observation masks, and multiple hazard sequences. The policy must remain non-anticipative and must preserve service floors in every qualified model. A second stage can compare viability coverage under matched lifecycle budgets.

**Current qualification:** the synthetic oracle and its known-answer/counterexample tests are committed as source material. Rust tests and compilation are still subject to the project test runner; no CI pass is claimed here.
