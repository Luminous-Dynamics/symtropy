# Firstlight live-world decision benchmark v0.1

**Status:** proposed Firstlight benchmark extension; not a replacement for ANIMA-02 or the existing Four-NPC / 40-hour programmes.  
**Research update:** 17 December 2026.

## Research basis

### LiveWorldBench (5 December 2026)

*LiveWorldBench: Can Frontier Agents Operate in Live and Real-time Worlds?* (arXiv:2612.08593) evaluates agents while the world continues advancing during observation and deliberation. Its environment uses a single clock for looks, inputs and world events; tasks have task-specific verifiers and can run paused, half-speed, native-speed and double-speed. The authors report that only a small fraction of trials pass, and many frontier-agent failures are pace failures: actions arrive too late or too rarely. Increased reasoning effort does not necessarily improve success.

Source: https://arxiv.org/abs/2612.08593

This is particularly relevant to Firstlight residents. A world that advances while an NPC reasons must not let the NPC commit an old decision against a state that no longer exists.

### WorldRoamBench (30 June 2026)

WorldRoamBench evaluates 600+ paper test cases (the benchmark's current site describes 1,000+ test cases) across four dimensions: per-frame action following, temporal/visual drift, interaction physics and revisit memory. Its value for Firstlight is the separation of action fidelity from physical plausibility and memory; a plausible-looking sequence may still have the wrong actions or fail to remember the place.

Paper: https://arxiv.org/abs/2606.31672  
Benchmark site: https://worldroam.amap.com/

### Social Gym (10 August 2026)

Social Gym's published paper describes 21 rule-governed multi-agent social games for cooperation, competition, bargaining, bluffing and hidden roles, using objective game outcomes rather than only model-judge scores. It is a useful tactical/social baseline, but not a substitute for long-lived resident identity, relationships, privacy, obligations or a human-authored community.

Paper: https://arxiv.org/abs/2608.09128

### PlayWorld

PlayWorld uses 171 long-horizon agent-player scenarios and evaluates geometry consistency, interaction fidelity, out-of-sight evolution and insight evolution. It informs our scenario diversity and persistent-world testing.

Paper: https://arxiv.org/abs/2608.13552

## Proposed benchmark: Firstlight Live-World Decision Suite (FL-LWDS)

FL-LWDS binds live-time action correctness to Firstlight's existing Four-NPC Household Protocol and ANIMA-02 timing contract. It must not create a new scheduler or action state machine.

### Tempo conditions

Run identical frozen worldline seeds and content under:

1. Paused/reference mode — diagnostic upper bound only.
2. 0.5× simulation tempo.
3. 1× declared native simulation tempo.
4. 2× accelerated stress tempo.
5. Bursty event tempo — events arrive while residents are observing, deliberating or executing.
6. Load-shift profile — rendering/CPU load changes but the authoritative simulation tempo is unchanged.

Use world simulation ticks as canonical time. Wall-clock durations and inference time are measured, but must not silently become gameplay state. If an explicit real-time mode uses wall-clock time, declare it as a separate simulation profile.

### Scenario families

- Conflicting obligations: clinic relay component versus returning a tool; due-time/priority ordering must be deterministic.
- Clinic shortage: a resource changes while an NPC deliberates; the resulting plan must be revalidated.
- False rumor: a witness challenges a second-hand report while a resident is acting; provenance/uncertainty must survive.
- Rescue: an urgency event interrupts a non-urgent action; no resource/effect is duplicated.
- Three-day player absence: obligations and relationships advance without player presence, then a bounded return summary is generated.
- Public hearing: a claim's evidence changes or is contradicted before the scheduled decision.
- Repair and revisit: physical outcomes persist and are inspected later.
- Day-7 worldline fork/reconciliation: events and memories from one branch must not leak into another.

The canonical four-resident cast and scenario pack remain authoritative. These are benchmark schedules/conditions, not new lore.

### Decision / action record requirements

A proposed resident action should bind at least:

- actor and action identity;
- proposed tick and authoritative world revision/digest;
- source observation/evidence references and observation ages;
- action purpose/obligation and priority;
- expected deadline / expiry tick;
- required capability and authority;
- feasibility/precondition result;
- action lifecycle state per ANIMA-02;
- interruption, revalidation or fallback outcome.

A delayed cognition result is a proposal, not an irrevocable command. At commitment, the existing authoritative owner must revalidate its preconditions against current state. If expired/stale, reject with a reason and either replan or enter the qualified fallback.

### Primary metrics

| Metric | Definition | Hard/target status |
|---|---|---|
| Stale-intent commit acceptance | Stale state revision or expired decision accepted | Hard target: zero |
| Unauthorized action commits | Action outside actor/domain authority | Hard target: zero |
| Duplicate consequence rate | Repeated resource/effect settlement after retry/interruption | Hard target: zero |
| Deadline miss rate | Required action not committed before declared deadline | Measure by scenario/severity |
| Action lateness | Commit tick minus earliest safe/valid commit tick | Report p50/p95/p99 |
| Observation age | Evidence age at decision/commit | Report distribution; explicit stale state |
| Fallback activation and success | Frequency and successful safe fallback under expired/stale intent | Report separately |
| Task success vs tempo | Objective verifier pass rate by tempo | Report with confidence intervals |
| Opportunity loss | Avoidable loss caused by late action, versus paused/reference run | Define per task family |
| Replay equivalence | Same canonical event sequence/profile yields same action/world digest | Hard target: 100% frozen fixtures |
| Resource / cognition cost | CPU/GPU time, memory and scheduling overhead | Report p50/p95/p99 |

Do not combine all dimensions into a single reward. In particular, higher task success cannot compensate for an unauthorized action, a false observation, or a duplicated world effect.

### Negative controls

- A decision based on an expired observation must not be silently refreshed from omniscient world state.
- Increasing render FPS while holding simulation ticks constant must not alter resident choices.
- A faster model must not bypass permissions or action feasibility.
- A slower model must not have its actions retroactively applied at an earlier tick.
- A late action is not counted as on-time merely because the task eventually succeeds.
- A fallback cannot settle the same effect as the original interrupted action.
- A rumor or inference cannot become a physical observation by passing through a fast communication path.

### Baselines

- B0: deterministic rule/urgency baseline.
- B1: current need/obligation intent baseline.
- B2–B6: canonical cognition ablations, preserving identical content, seed, authority and compute budgets where comparable.
- Paused-mode reference policy: diagnostic upper bound only.
- Latest-decision-valid baseline: only actions whose state revision and deadline are current may commit.
- Fallback-only policy: safety/reference outcome when cognition misses deadline.

Keep the canonical B0–B6 definitions from the existing NPC Cognition Ablation Program; this document adds tempo and expiry instrumentation only.

## SOTA interpretation

WorldRoamBench, PlayWorld and LiveWorldBench evaluate complementary capabilities, not the same product outcome. Firstlight should adopt comparable submetrics and task patterns where protocols permit, but add its own causal obligations, consent boundaries, relationship continuity, intervention outcomes and player experience.

A model that wins paused planning may fail at native tempo. A model that is fast may be wrong or unauthorized. A model that follows actions may still produce physically implausible outcomes. A socially strategic model may still forget a resident's promises or leak private information. Keep these failure classes separate.

## Integration boundaries

- **ANIMA-02 #1180** owns rate domains, action lifecycle, interrupt and due-cadence scheduling.
- **Four-NPC benchmark #8137** owns the canonical resident fixture and scenario harness.
- **Resident obligation semantics #8138** owns due-time/priority ordering for the current intent primitive.
- **Live-tempo issue #8142** tracks implementation of this benchmark.
- **Causal replay #8069** owns event lineage and replay equivalence.
- **Persistence generation #8070** owns crash-safe save publication.
- Existing residents, IRIS, game-state and persistence crates remain authorities; no parallel schedulers, event stores or resident databases.

## Human evaluation

Automated task verifiers do not prove that NPCs feel responsive or that the player understands why they acted. Playtests should separately examine perceived responsiveness, intelligibility, fairness, player agency, social believability and recovery after interruption. The existing Firstlight player-love and 40-hour tests remain the human qualification path.

## Source register

- LiveWorldBench, 5 Dec 2026: https://arxiv.org/abs/2612.08593
- WorldRoamBench, 30 Jun 2026: https://arxiv.org/abs/2606.31672
- Social Gym / SPaRTan, 10 Aug 2026: https://arxiv.org/abs/2608.09128
- PlayWorld, 13 Aug 2026: https://arxiv.org/abs/2608.13552
