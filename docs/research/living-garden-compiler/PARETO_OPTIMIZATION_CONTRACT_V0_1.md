---
title: Hard-Gated Interval-Aware Pareto Optimization
version: 0.1
status: research-contract
date: 2026-12-18
---

# Hard-Gated Interval-Aware Pareto Optimization v0.1

## Decision architecture

A living-landscape compiler should not produce a single opaque sustainability score. Water, food, habitat, biodiversity, soil, thermal comfort, labour, cost and resilience are not naturally commensurable. A weighted sum can make an invalid site or food-safety design look acceptable because a different dimension scores highly.

The decision process is deliberately split into two stages:

1. **Hard qualification:** legal status, site fit, access, soil/hygiene, evidence quality and other mandatory conditions. A candidate marked Ineligible or Unassessed is not ranked.
2. **Pareto comparison:** only candidates marked Eligible are compared over a common set of explicitly named, unit-bearing objectives.

The result is a set of non-dominated alternatives, not a winner. Human stakeholders can choose among frontier options using an explicit preference process; the rationale should be recorded separately from the scientific comparison.

## Objective contract

Every objective carries:
- stable name;
- physical or declared unit;
- direction (minimize or maximize);
- lower and upper bounds representing the declared uncertainty/range interval.

Every eligible candidate must declare exactly the same objective names, units and directions. Input ordering is immaterial. An absent objective, changed unit or changed direction is not silently filled or normalized.

Typical objective dimensions may include:
- supplemental irrigation per edible harvest (L/kg; minimize);
- edible yield (kg/m²/crop-cycle; maximize);
- lifecycle cost (currency over declared horizon; minimize);
- labour (hours/crop-cycle; often minimize, but access and livelihood considerations may make this a constrained/decision variable rather than universal objective);
- pollinator visitation or habitat structure (protocol-specific units; maximize only when comparable);
- soil cover / infiltration / thermal exposure (with methods and comparable context declared).

Do not compare raw pollinator counts from different effort or transect methods. Do not treat modeled ETc as measured supplemental irrigation. Objective values must originate from qualified evidence or a separately qualified model.

## Conservative interval dominance

For a minimization objective, candidate A is no-worse than B only when:

\[
U_A \leq L_B
\]

For a maximization objective:

\[
L_A \geq U_B
\]

Here L and U are the lower and upper bounds of the declared interval. A must be strictly better on at least one objective to dominate B. If intervals overlap, the current v0.1 rule leaves the candidates incomparable rather than ranking their means or inventing confidence precision.

Interval comparability requires a declared interpretation and comparable coverage/uncertainty semantics. The Rust selector receives bounds; it does not estimate uncertainty or prove that intervals are calibrated. Callers must qualify the evidence and interval construction before marking a candidate Eligible.

## Why not a weighted sum?

A weighted sum requires stakeholder values and scales that may not be stable across place, time or population. It can hide a severe loss of one public good behind a gain in another. It also tends to produce different winners when units or normalization choices change.

Pareto frontiers preserve explicit trade-offs. If a policy maker later chooses weights or a preferred point on the frontier, that is a separate, accountable decision layer with its own public rationale; it should not be confused with physical evidence.

## Algorithm and complexity

The v0.1 implementation sorts objective names for deterministic schema comparison, then uses pairwise interval-dominance checks. Its time complexity is O(n² × m), where n is the number of eligible alternatives and m the number of objectives. This is appropriate for household and small site design portfolios. A future large-scale portfolio may use skyline/pruning methods only if independent equivalence tests preserve the exact frontier.

Outputs are deterministic sorted IDs for:
- robust Pareto frontier;
- dominated eligible alternatives;
- excluded alternatives with reason HardConstraintFailed or HardConstraintUnassessed.

## What the selector does not do

It does not:
- decide whether an upstream candidate is truly eligible;
- infer weights or pick a single winner;
- create objective estimates or uncertainty intervals;
- combine different units or incomparable objective schemas;
- handle risk attitudes, chance constraints, stochastic dominance or multi-period dependencies;
- make legal, food-safety or ecological certification decisions.

The caller must derive CandidateEligibility from the evidence and feasibility gates. Missing or unknown hard constraints must remain Unassessed.

## Interoperability and future work

The objective schema can later be mapped to a versioned objective vocabulary and exported with the plan. Each objective should refer to a qualified claim/evidence receipt and a declared temporal/spatial boundary. A later optimizer may enumerate feasible designs, use sensitivity analysis and report hypervolume, but only against a common, justified reference point and identical evaluation budgets.

No weighted "green score" should be introduced as a shortcut. Keep constraints as constraints and report the remaining trade-offs transparently.
