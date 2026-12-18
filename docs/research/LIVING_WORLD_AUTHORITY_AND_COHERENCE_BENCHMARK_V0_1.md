# Living World Authority and Coherence Benchmark v0.1

**Status:** proposed benchmark contract; not yet run against an integrated Bevy game or external SOTA systems.  
**Date:** 2026-12-18  
**Repository scope:** Symtropy + Symthaea + Sol-Atlas + Mycelix integration.

## Executive purpose

Most game-agent and world-model benchmarks ask whether a model can navigate, predict, generate or complete an isolated objective. A persistent multi-agent game has a harder systems question:

> After actions, interruptions, region dormancy, migration, retries, ownership changes and partial observability, does the world still have one coherent authoritative history—and does the player see and experience the consequences correctly?

Living World Authority and Coherence Benchmark (LWACB) is intended to test that system-level property. It complements, rather than replaces, external world-model, game-agent and human-play benchmarks.

It deliberately separates:

1. **authority correctness** — who may change a state and under which epoch/version;
2. **causal correctness** — whether actions produce the specified effects;
3. **continuity** — whether state survives time, dormancy, restart and migration;
4. **cognitive grounding** — whether NPC beliefs and memories match admissible evidence;
5. **perceptual fidelity** — whether rendering/audio communicates the same authoritative state;
6. **real-time capability** — whether agents act correctly at native simulation speed; and
7. **human experience** — whether the result is understandable, engaging and fair.

No single weighted score should conceal a safety failure or a domain regression.

## External benchmark anchors

These external benchmarks cover overlapping but distinct capabilities. Their scores must not be combined or compared directly with LWACB scores.

| Benchmark | Published scope | Relevance to Luminous |
|---|---|---|
| PlayWorld | 171 objective-driven scenarios; geometry consistency, interaction fidelity, out-of-sight evolution, insight evolution, video quality and controllability | Region continuity, world interaction and off-screen evolution |
| WorldRoamBench | 1,000+ cases across nature, urban and indoor scenes; action, visual stability, physics and memory | Action realization, perceptual drift, physical plausibility and spatial memory |
| WorldState-Bench | 50 counterfactual twin pairs with identical initial frames/actions but different hidden states and required outcomes | Proves the need to keep hidden world state separate from generated pixels |
| LiveWorldBench | Real-clock tasks in software, games and robot physics; task-specific verifiers and tempo controls | Native-clock response deadlines and action cadence |

### Findings from recent published snapshots

- PlayWorld's benchmark description reports that evaluated world models remain unreliable on long-horizon interactive objectives, especially spatial consistency and persistent state evolution.
- WorldRoamBench reports that no evaluated model reliably satisfies all its action, vision, physics and memory dimensions; its paper reports a top first-person overall score of 70.3% for Genie 3 and 69.6% for NVIDIA Lyra 2.0.
- WorldState-Bench reports 50 counterfactual twin pairs. Under the paper's specific frozen video-backend setup, rule-only prompting produced the required endings for both twins in 32% of pairs, while its full stateful harness reached 92%. This is evidence for separating rule execution from pixel generation, not a general score comparison with Luminous.
- A current LiveWorldBench snapshot reports a 3.7% aggregate pass rate across its tested configurations; it notes that many failures occur because agents act too late or too infrequently at native world speed. Its paused/half-speed/native/double-speed results underline that reasoning quality and real-time control are separate capabilities.

## Benchmark tracks

### LWACB-AUTH — authority and fencing correctness

**Purpose:** prove that entity mutations are accepted only from the current authority owner with the current epoch, lease generation, state version and valid admission window.

Scenarios:
- old epoch after transfer;
- old lease generation after renewal;
- stale state version;
- wrong peer;
- entity in handoff freeze;
- exact duplicate mutation receipt;
- mutation ID reused with altered payload/effect digest;
- stale/expired tick window;
- handoff commit/abort receipt mismatch;
- renewal during an active handoff.

Metrics:
- unauthorized write acceptance rate;
- stale epoch/generation acceptance rate;
- duplicate effect count;
- mutation receipt collision detection rate;
- version-gap acceptance rate;
- false rejection rate for valid current-owner actions.

Proposed acceptance:
- zero stale/unauthorized accepted mutations on the deterministic suite;
- zero duplicate effects for exact receipt retries;
- zero version jumps;
- valid control cases accepted 100% of the time.

The current PR #8259 adds an in-memory per-NetId consumer contract and unit/integration cases. It does not yet prove atomic persistence, cross-host fencing or production cryptographic verification.

### LWACB-MIG — dependency-group migration

**Purpose:** move a player, vehicle, passengers, cargo and hard-linked physical assemblies as one authority unit.

Scenario matrix:
- group sizes 1, 4, 16, 32, 64 and 128;
- hard dependency cycles;
- soft references that must not migrate;
- crashes before source freeze, after freeze, after destination quarantine, after source finalization and after global commit;
- duplicate, delayed and reordered receipts;
- multi-hop return to a previous region;
- conflicting or stale state digest.

Metrics:
- missing hard dependencies;
- duplicate active entity count;
- migration abort/recovery rate;
- state digest preservation;
- p50/p95/p99 handoff duration by payload and group size;
- temporary unavailability duration;
- state/physics discontinuity after activation.

Proposed acceptance:
- zero simultaneous authoritative owners;
- zero incomplete committed dependency groups;
- zero lost committed entity history;
- 100% convergence on deterministic supported crash schedules;
- report temporary no-owner windows separately from safety violations.

### LWACB-OOS — off-screen evolution and dormancy

**Purpose:** test whether dormant regions produce the same supported authoritative state as the active reference simulation.

Method:
- generate deterministic region fixtures and event histories;
- run one copy every tick;
- run another with sleep/wake and event-driven catch-up;
- inject events while the second region is dormant;
- checkpoint and restart at randomized points;
- compare canonical state, event order, derived summaries and entity versions.

Metrics:
- state digest agreement;
- event ordering agreement;
- missed/duplicated event rate;
- wake-up reconciliation latency;
- compute and memory saved per simulated hour.

Proposed acceptance:
- exact state/event equivalence for deterministic domains and frozen fixtures;
- explicit bounded error envelopes for approximate ecology or stochastic subsystems;
- no approximation may silently become authoritative where an exact domain transition is required.

### LWACB-TWIN — counterfactual hidden-state consistency

**Purpose:** test whether identical visible scenes can produce different correct outcomes when hidden authoritative states differ.

Example:
- Twin A and Twin B render the same pump-room image.
- The player performs the same action in both.
- In A, the upstream valve is open; in B, it is closed.
- The required world state and resulting visuals differ because the hidden state differs.

Evaluation:
- use frozen world rules and independent state oracles;
- provide the same initial frame and action to each twin;
- verify resulting state before evaluating generated pixels;
- score state transition and visual communication separately.

Metrics:
- counterfactual pair accuracy;
- hidden-state leakage into unauthorized observations;
- rendered state-to-world mismatch;
- false visual confirmation of a failed action.

Proposed acceptance:
- 100% authoritative outcome accuracy on deterministic twin fixtures;
- no render-only output can commit a world transition;
- visual mismatch measured separately from state correctness.

This track directly tests the architecture principle: deterministic world truth first, generative rendering second.

### LWACB-RT — native-clock agent capability

**Purpose:** distinguish agents that can reason under pause from agents that can act inside a real-time world.

Run identical task sets at:
- paused control;
- 0.5× world time;
- 1× target simulation rate;
- 2× stress rate.

Tasks include:
- stop a pump before overflow;
- respond to a moving hazard;
- coordinate a timed handoff;
- repair a live system under a deadline;
- interrupt an unsafe NPC plan;
- handle a state update arriving while the agent is reasoning.

Metrics:
- task success by tempo;
- action deadline miss rate;
- decision age at actuation;
- late-action harm/repair cost;
- inference p50/p95/p99;
- action rate and invalid-action rate;
- compute/energy per successful intervention.

Proposed acceptance:
- at least 90% success on the bounded, deterministic, single-agent 1× qualification set;
- publish the full tempo curve, not only the best paused result;
- all authority/safety gates remain enforced at every tempo.

The 90% target applies only to the bounded qualification suite, not to general human-level gameplay.

### LWACB-MEM — grounded NPC memory and social evidence

**Purpose:** distinguish personal observation, reported information, inference, stale memory and correction.

Scenarios:
- NPC sees an event, leaves the region, then returns;
- two NPCs repeat the same source rumor;
- contradictory reports arrive;
- evidence is revoked or superseded;
- the world changes while the NPC is dormant;
- the NPC must state uncertainty rather than fabricate certainty.

Metrics:
- factual precision and recall;
- provenance retention;
- duplicate-source/echo amplification;
- stale-belief correction latency;
- contradiction preservation;
- action correctness conditional on evidence quality.

Proposed acceptance:
- ≥95% factual precision on held-out deterministic memory fixtures;
- zero evidence-independence inflation for repeated copies of one source;
- explicit uncertainty when evidence is insufficient;
- no cognition module may self-authorize an authoritative world mutation.

### LWACB-VIS — coherent detail and affordance fidelity

**Purpose:** ensure an object's visible affordance corresponds to a real, validated action and effect.

Measure:
- visible interactables vs registered affordances;
- affordance invocation success;
- expected state transition;
- physics contact/constraint outcome;
- animation/audio/state agreement;
- save/load and migration persistence.

Proposed acceptance:
- 100% of critical/hero affordances have an executable contract;
- zero false-positive critical interactions;
- zero critical visual confirmations when the authoritative effect failed;
- report non-critical interaction coverage separately.

### LWACB-HUMAN — actual play quality

Machine verification cannot establish that a game is fun, emotionally compelling or easy to understand.

Use randomized, blinded, matched playtests against:
- a scripted NPC baseline;
- a conventional behavior-tree/utility AI baseline;
- a language-model dialogue-only baseline;
- the Luminous integrated system.

Measure:
- task completion and recovery;
- perceived agency;
- world believability;
- trust/calibration;
- discoverability;
- accessibility;
- enjoyment and willingness to continue;
- qualitative reports of surprising but coherent behaviour.

Publish participant count, confidence intervals, hardware, play duration and preregistered analysis. Do not use an LLM judge as the sole evaluator.

## Comparison protocol

Every reported result must include:

- repository commit SHA and exact evaluator version;
- fixture/seed set and held-out split;
- hardware, OS, engine and compiler;
- model/provider/quantization and inference settings, where relevant;
- frame rate, simulation rate and network conditions;
- run count, median, p95/p99 and uncertainty interval;
- CPU/GPU/RAM/VRAM, token use and energy where measurable;
- skipped, queued and failed tests separately;
- baseline implementation and configuration.

For stochastic comparisons, use paired scenario seeds and enough independent repetitions for power analysis. Thirty runs is a starting minimum for exploratory comparisons, not a universal sample-size guarantee.

Run these baselines on the same scenario:
1. scripted game logic;
2. conventional behavior tree/utility AI;
3. language model with tool access but no authoritative world model;
4. world model/video generation alone;
5. deterministic simulation plus generative rendering;
6. complete Luminous architecture.

The primary comparison is not "more AI." It is verified outcome quality at equal task difficulty, hardware budget and world-clock deadline.

## Competitive strategy

Luminous should not attempt to beat Unreal/Unity on editor maturity, Bevy on engine simplicity, Rockstar on authored content volume, or NVIDIA/Google on foundation-model compute before it has a compelling game.

The defensible wedge is:
- authoritative hidden-state transitions;
- evidence-grounded NPC beliefs and memories;
- event-driven regional continuity;
- versioned entity authority and dependency-group handoff;
- deterministic replay and independent outcome oracles;
- adaptive compute under explicit quality/safety constraints;
- player-visible detail that matches the world state.

The first proof should be Old Waterworks as a polished playable slice, then a five-inhabitant settlement, then several connected regions. Each stage should ship a measured capability, not just a larger map.

## External sources

- PlayWorld, *Benchmarking World Models with Agent Players over Long-Horizon Objectives*, arXiv:2608.13552: https://arxiv.org/abs/2608.13552
- WorldRoamBench, *An Open-World Benchmark for Long-Horizon Stability of Interactive World Models*, arXiv:2606.31672: https://arxiv.org/abs/2606.31672
- WorldState-Bench / *State World Models: Execute the Rules, Generate the Pixels*, arXiv:2610.26811: https://arxiv.org/abs/2610.26811
- LiveWorldBench benchmark snapshot: https://www.benchmarkalmanac.com/benchmarks/liveworldbench/
- Epic Games, *The Road to Unreal Engine 6*, June 22, 2026: https://www.unrealengine.com/news/the-road-to-ue-6
- Bevy 0.20 release, October 8, 2026: https://bevy.org/news/bevy-0-20/

External leaderboard snapshots are time-sensitive and protocol-specific. Recheck official benchmark repositories and leaderboards before publishing any SOTA comparison.
