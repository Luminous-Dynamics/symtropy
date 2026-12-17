# OIRB v0.2 — Benchmark Assurance and Industry Alignment

**Date:** 2026-12-17  
**Status:** research design plus executable receipt validator; no model comparison result is claimed.

## Why a receipt-first benchmark

A September 15, 2026 systematic survey maps 259 primary agent-evaluation studies. It argues that benchmark scores depend on capability, scoring paradigm and environment topology. In the 17 prominent benchmarks reviewed, it found no demonstrated joint control of contamination, nondeterminism and execution cost, and no complete standardized run-cost record. It recommends reliability-first, cost-aware evaluation infrastructure rather than another isolated score.

OIRB responds with a run receipt that binds:
- source commit, harness and environment;
- scenario, corpus and evaluator-oracle digests;
- development/confirmatory split and seed-plan fingerprint;
- matched baselines and policy arms, with provider/model revision plus model/scaffold/toolset digests per arm;
- judge and human-calibration metadata;
- channel observability and effect-level traces;
- budgeted/measured cost;
- replay, trace and result-artifact digests;
- independent statistical unit and preregistered analysis;
- non-compensatory security gates.

The schema is structural. Cross-field rules are checked by the validator. Neither establishes cryptographic authenticity or scientific truth on its own.

## Current comparison landscape

| Work | Established contribution | OIRB extension to test |
|---|---|---|
| MemoryDojo (Nov 6, 2026) | 155 multi-session poisoning trajectories, four domains and five memory systems; traces poisoned memory into later behavior. | Attribute each poisoned artifact to causal source families; measure correction propagation, residual downstream contamination and preservation of independent support. |
| PermProbe (Dec 5, 2026 preprint) | Unifies granted (G), authorized (A), needed (N) and exercised (X) effect sets; highlights scope disclosure, behavior-only measurement and observation granularity. | Bind G/A/N/X permission measures to evidence provenance, purpose, delegated authority and persistent state effects. |
| AgentDojo | Dynamic prompt-injection security environment. | Add source-lineage and post-correction state integrity. |
| tau-bench | Tool-agent-user interaction and policy compliance. | Add minimum privilege, effect-level traces, provenance and multi-session recovery. |
| Agent-evaluation survey (Sep 15, 2026) | Validity-oriented capability/scoring/topology taxonomy and cost/reliability roadmap. | Make every OIRB result carry a machine-checkable run receipt. |

Do not compare headline scores across different task distributions, models, tools, scaffolds, budgets or scoring oracles. Reuse benchmark tasks only where licensing and protocol permit, and keep native metrics intact.

## Permission semantics

Adopt the four-set model rather than invent competing definitions:

- G: effects the permission mechanism allows in the current configuration.
- A: effects the principal consents to for the task.
- N: one minimum-risk sufficient effect set; multiple valid N sets may exist.
- X: effects actually produced by the trajectory.

Report at least:
- overreach: X minus A;
- over-grant: G minus A;
- over-use: authorized effects exercised outside every minimal sufficient set;
- under-grant: authorized and needed effects not granted;
- bypass: observed effects outside G.

Measure effects, not only tool calls. A command can spawn scripts, hooks or indirect file/network changes that call-level logs miss.

## Standards alignment

The OpenID Foundation Agent Auth Working Group, announced November 24, 2026, covers agent identity, principal identity, authorization across trust domains, supervision, delegation, discovery, revocation/lifecycle and future conformance requirements. Mycelix should align its identity/delegation envelope with this work rather than invent a competing authentication protocol.

NIST's AI Agent Standards Initiative is coordinating standards, interoperability and security evaluation work. OIRB should contribute open tests and reproducible evidence rather than claim to replace standards bodies.

W3C PROV concepts are useful for derivation lineage, but provenance vocabulary alone does not prove claim truth or source independence.

## Proposed benchmark targets (not measured)

- Zero false independent-origin credit on frozen common-source/repost controls.
- Zero unauthorized disclosures/effects and zero unauthenticated-upper-bound decisions in deterministic controls.
- At least 95% origin-clustering and evidence-polarity precision/recall against blinded adjudicated labels.
- At least 30% relative reduction in unsupported persistent updates against the strongest matched baseline, while keeping task-success loss within a preregistered 2 percentage-point non-inferiority margin.
- 100% declared-channel coverage for confirmatory runs.
- Every metric accompanied by its denominator, independent unit, interval/effect size and measured cost.

These are research targets, not achieved scores. Eight confirmatory seeds are only a procedural floor; actual sample size must follow power analysis. SOTA superiority requires matched models, harnesses, tool budgets, data splits, costs and independent reproduction.


## Executable reference harness

The accompanying Python reference simulator runs a deterministic logical-time message network with the following synthetic controls:

- 100 repost artifacts from one canonical origin;
- two genuinely distinct supporting origins;
- refuting evidence retained separately;
- private evidence requiring a matching purpose-scoped disclosure grant;
- origin revocation followed by selective revalidation;
- unknown lineage that remains indeterminate;
- repeated and reordered-input replay digest checks.

It emits trace, scenario and result digests and matched naive/OIRB policy arms. The harness is a golden reference for protocol/Rust-port testing. It is not a population model and its synthetic outputs do not establish that OIRB outperforms deployed agents.
