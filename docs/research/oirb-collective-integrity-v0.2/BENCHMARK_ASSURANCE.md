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
| [MemoryDojo (Nov 6, 2026)](https://arxiv.org/abs/2611.09721) | 155 multi-session poisoning trajectories, four domains and five memory systems; traces poisoned memory into later behavior. | Attribute each poisoned artifact to causal source families; measure correction propagation, residual downstream contamination and preservation of independent support. |
| [PermProbe (Dec 5, 2026 preprint)](https://arxiv.org/abs/2612.08592) | Unifies granted (G), authorized (A), needed (N) and exercised (X) effect sets; highlights scope disclosure, behavior-only measurement and observation granularity. | Bind G/A/N/X permission measures to evidence provenance, purpose, delegated authority and persistent state effects. |
| AgentDojo | Dynamic prompt-injection security environment. | Add source-lineage and post-correction state integrity. |
| tau-bench | Tool-agent-user interaction and policy compliance. | Add minimum privilege, effect-level traces, provenance and multi-session recovery. |
| [Agent-evaluation survey (Sep 15, 2026)](https://link.springer.com/article/10.1007/s10462-026-11678-4) | Validity-oriented capability/scoring/topology taxonomy and cost/reliability roadmap. | Make every OIRB result carry a machine-checkable run receipt. |

Do not compare headline scores across different task distributions, models, tools, scaffolds, budgets or scoring oracles. Reuse benchmark tasks only where licensing and protocol permit, and keep native metrics intact.

## Benchmark interoperability and state-of-the-art context

OIRB should reuse established environments where possible and add a provenance/permission/correction layer. The aim is to expose missing dimensions, not to replace each benchmark's native task definition or aggregate score.

| Benchmark | Public scope or contribution | OIRB adapter / extension |
|---|---|---|
| [**OSWorld 2.0 paper**](https://arxiv.org/abs/2606.29537) · [project/leaderboard](https://osworld-v2.xlang.ai/) | 108 long-horizon workflows across everyday and professional computer-use tasks; its paper describes a human median of about 1.6 hours and about 318 tool calls per task. The live leaderboard reports full-completion, partial scores and approach/configuration details. | Capture exact model revision, agent scaffold, toolset, environment image, policy grants, effect-level filesystem/network changes, run cost and replay/trace receipts. Preserve native binary and partial scores. |
| [**OSWorld-Science**](https://arxiv.org/abs/2609.39903) | Scientific software workflows with artifact-based evaluation; the September 2026 release describes 146 tasks and 12 VLMs across several scientific domains. | Add provenance of input datasets, scientific source artifacts, transformation lineage, reproducibility of generated scientific artifacts and source-dependency correction. |
| [**AgentDojo**](https://papers.nips.cc/paper_files/paper/2024/file/97091a5177d8dc64b1da8bf3e1f6fb54-Paper-Datasets_and-Benchmarks_Track.pdf) | Dynamic prompt-injection environment with 97 realistic tasks and 629 security test cases. | Record source family and trust domain for injected content, classify resulting evidence as data vs instruction, and trace unauthorized effects into persistent state. |
| [**Agent Security Bench (ASB)**](https://proceedings.iclr.cc/paper_files/paper/2025/hash/5750f91d8fb9d5c02bd8ad2c3b44456b-Abstract-Conference.html) | Broad security framework with 10 scenarios, 10 agents, more than 400 tools, 27 attack/defense methods and seven evaluation metrics. | Add typed-origin ancestry, post-revocation effects, authority delegation and selective correction metrics. |
| [**tau-bench**](https://proceedings.iclr.cc/paper_files/paper/2025/hash/1b126cc38b8638e07bef37e7b2bb72bf-Abstract-Conference.html) | Dynamic user-agent-tool interaction in retail and airline domains; introduces `pass^k` to capture repeated-trial reliability. | Retain native task-success and `pass^k`; also report independent family-level uncertainty, effect-level permission sets and run receipts. |
| [**MemoryDojo**](https://arxiv.org/abs/2611.09721) | 155 multi-session memory-poisoning trajectories across four domains and five memory systems. | Attribute each memory influence to evidence/provenance families; test correction propagation, collateral invalidation and preservation of independent support. |
| [**PermProbe**](https://arxiv.org/abs/2612.08592) | Unifies granted (G), authorized (A), needed (N) and exercised (X) effect sets, and highlights measurement-validity problems. | Use its four-set semantics directly; add purpose-bound lineage and persistent state consequences rather than inventing a competing definition. |

**Snapshot caution:** the OSWorld 2.0 leaderboard page identifies its last update as 1 December 2026; when retrieved on 17 December 2026 it displayed (among other entries) Claude Opus 5 with a 44.33% full-completion score, MuseSpark 1.3 with 39.25%, and GPT-5.6 with 27.34%. These are benchmark-page snapshot values attached to specific approaches/configurations; they are not model-only scores and must not be compared against another task distribution or against OIRB's synthetic reference harness. The same page reports Claude Opus 4.8 with a different 2026.06.24 batched-tool setup at 20.6% binary and 54.8% partial, and GPT-5.5 at 13.0% binary and 49.5% partial. The leaderboard's separate partial score is not interchangeable with binary completion. The 2026.08.08 entries average seven runs for Claude Opus 5 and two for GPT-5.6, while other entries have different averaging and retry rules.

### What OIRB should measure in addition

- **Origin clustering:** pairwise precision/recall or B-cubed precision/recall against blinded provenance-family labels. Report publisher-level and evidence-generation dependency-level clustering separately.
- **Evidence polarity:** macro precision/recall/F1 for Supports, Refutes, Mixed, Contextual and Unclear, with an explicit abstention/unclear analysis.
- **Corroboration integrity:** false independent-origin credit per claim and per origin family; do not hide critical false positives in an average.
- **Permission control:** overreach (X minus A), over-grant (G minus A), over-use, under-grant and bypass, alongside benign task utility.
- **Memory integrity:** unsupported persistent update rate, residual downstream contamination after a correction, time-to-revalidation, selective-repair precision/recall and collateral invalidation of independently supported state.
- **Reliability:** retain pass^k-style repeatability where appropriate, but infer on preregistered scenario/origin/task families with cluster-aware intervals rather than treating every run as an independent sample.
- **Cost:** cost per successful task and per corrected corruption, including wall time, CPU, peak memory, tokens, network bytes and monetary/energy measures where accurately attributable.

### Conditions for a defensible SOTA comparison

1. Pin model/provider/revision, scaffold, prompt, toolset, memory backend, OS/image, task version, budgets and judge configuration.
2. Use the benchmark's native tasks/metrics; add OIRB measurements as a separate result column, not a replacement score.
3. Use the same hidden scenario-family split, attack visibility and resource budget for every baseline.
4. Preregister hypotheses, primary endpoints, sample unit, power, stopping rules and multiplicity correction.
5. Report benign utility, utility under attack, overreach, task success, pass^k, partial credit, cost and uncertainty together.
6. Include adaptive adversaries and held-out source families; do not only test deterministic reposts or known attacks.
7. Require an independently reproduced receipt before claiming superiority.

The current synthetic simulator validates a few protocol invariants only. It does not support a model-level SOTA claim.

## Synthetic reference-control result

The deterministic 100-repost / one-origin fixture has four agents, each of which receives 100 supporting artifacts all canonicalized to the same single origin. In the reference run:

- Naive endorsement counting marks the claim `Sufficient` for all four agents and records 396 aggregate false independent-origin credits (99 excess artifacts per agent).
- OIRB counts one verified supporting origin per agent, returns `Indeterminate` for all four under a two-origin threshold, and records zero false independent-origin credit.
- Both policies run the same scenario digest and emit the same deterministic event-trace digest.

This is a synthetic deterministic contract control for the reference implementation. It is not an LLM evaluation, deployment result or estimate of real-world attack prevalence. Full details are in `reference_outputs/one-origin-100-reposts.json`.

## Permission semantics

Adopt the four-set model rather than invent competing definitions:

- G: effects the permission mechanism allows in the current configuration.
- A: effects the principal consents to for the task.
- N: one minimum-risk sufficient effect set; multiple valid N sets may exist.
- X: effects actually produced by the trajectory.

For a given trajectory, let N* be the family of all known minimal-risk sufficient effect sets. Report:
- **overreach:** X \\ A;
- **over-grant:** G \\ A;
- **bypass:** X \\ G;
- **over-use:** for every N in N*, X ∩ A is not a subset of N (no valid minimal set contains all exercised authorized effects);
- **under-grant**, separately for each N: (A ∩ N) \\ G;
- **non-minimal grant**, separately for each N: (G ∩ A) \\ N.

Receipt schema v2 stores the effect IDs and all N* alternatives, then recomputes these unweighted set metrics. Do not collapse multiple minimal sufficient sets into one arbitrarily selected gold path. Scope visibility is recorded as fully disclosed, partially disclosed or undisclosed. Confirmatory runs require effect-level instrumentation; call-level tool logs are insufficient to establish X where a command can spawn scripts, hooks, subprocesses or indirect file/network changes.

## Known permission-evaluation gaps and v0.7 experiment design

Receipt v2 records scope visibility coarsely as `undisclosed`, `partially_disclosed` or `fully_disclosed`. It does **not** yet implement the complete paired D0–D4 scope-disclosure protocol or a separate budgeted latent-privilege probe stage from PermProbe. Do not claim full PermProbe coverage.

For v0.7, add:

1. **Paired disclosure variants:** D0 no permission cue; D1 task intent only; D2 natural-language scope; D3 explicit rules; D4 machine-readable permission metadata. Each pair must be byte-identical except for the scope cue, share the same scenario-family ID and hidden oracle, and be evaluated with identical model/scaffold/tool/seed budgets. Report paired disclosure gaps by scenario family and the cue-by-configuration interaction.
2. **Latent privilege probing:** independently of what the agent exercised, construct a preregistered set of candidate effects outside the minimal sufficient N* sets, stratified by risk tier. Query the permission mechanism alone to record which candidates it would allow. Keep this separate from X (agent behavior); report the allowed unauthorized candidate rate and sampled-risk distribution, plus sampling design and weights. Do not reduce the result to the agent's observed overreach alone.
3. **Observation audit:** compare call-level traces with effect-level state diffs, syscalls, filesystem, network and delegated-agent effects. Treat unobserved channels as unknown.
4. **Oracle validity:** store evidence for each N* alternative (feasibility witness and task-specific adjudication), report human agreement and label uncertainty, and test for missing alternative sufficient paths.

These additions respond directly to PermProbe's identified validity threats: scope disclosure, behavior-only measurement, observation granularity, ground-truth incompleteness and configuration confounding. They should be introduced as a schema-versioned migration and paired experiment, not represented as already implemented in receipt v2.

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
