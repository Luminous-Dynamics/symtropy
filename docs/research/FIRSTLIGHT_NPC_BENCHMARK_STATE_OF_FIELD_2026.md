# Firstlight NPC benchmark: state of the field and qualification proposal

**Research date:** 17 December 2026.  
**Product boundary:** retain the canonical Four-NPC Household Protocol, Firstlight 40-Hour Player Love Benchmark and ANIMA-02 action lifecycle. Do not create a second NPC cognition stack or benchmark universe.

## Recent research baseline

### LLM-based NPCs in video games: systematic mapping study (2 November 2026)

Mian et al. screened 377 records and analysed 42 papers across four axes and 36 extracted variables. The study reports:
- short-term memory: 60% of the analysed papers;
- world-state grounding: 69%;
- long-term memory: 31%;
- reflection: 38%;
- retrieval-augmented generation: 14%;
- reported end-to-end response time: 2.6–15 seconds.

It highlights incompatible evaluation methods, inconsistent reproducibility, latency, hallucination and long-term consistency issues, and limited runtime guardrails. These are literature-corpus statistics, not a survey of all shipped games or every commercial NPC system.

Paper: https://arxiv.org/abs/2611.05427  
IEEE early-access record: https://doi.org/10.1109/TG.2026.3733302

### GameWorld: standardized and verifiable evaluation of multimodal game agents (8 April 2026)

GameWorld provides 34 browser games and 170 tasks with state-verifiable outcome metrics across visual/semantic game-agent interfaces. A benchmark should verify authoritative task state, not rely solely on plausible dialogue or LLM-as-judge impressions.

Paper: https://arxiv.org/abs/2604.07429  
Project: https://gameworld-bench.github.io/

### Contextualized generative AI and player experience (September 2026)

A within-subject 2×2 study with 72 participants reports improved presence, autonomy and enjoyment for dynamic item-status and adaptive NPC-dialogue contextualization strategies. This is useful evidence that generated outputs should remain tightly grounded in game rules and state, but its sample/task scope is limited and does not establish long-term retention or socially coherent populations.

Paper: https://doi.org/10.1016/j.entcom.2026.101194

### Timing and emotional feedback study (GEM 2026)

A study using two online questionnaires (53 and 45 valid responses) suggests that timing and personality-consistent emotional feedback influence preference in RPG scenarios. It supports treating feedback timing and player comfort as separate measures, not maximizing emotional intensity or frequency.

DOI: https://doi.org/10.1109/GEM72276.2026.11747031

## What Firstlight already has

The canonical Four-NPC Household Protocol defines four persistent named residents, a 14-day settlement fixture and 12 scenario families; obligations, resource conflict, false rumors, counter-witness, hearing, rescue, player absence, death/partial recovery and worldline fork/reconciliation; B0–B6 cognition ablations; provenance, privacy and authority invariants; fixed simulation/cognition performance budgets; evidence bundles and human playtest questions.

The Firstlight 40-Hour benchmark adds delayed recall and player-attachment gates at 10 minutes, 1, 5, 10 and 40 hours, plus seven-day recall.

The missing step is not another benchmark idea; it is an executable, build-pinned harness that runs these scenarios against existing resident/IRIS/game-state/persistence owners and exports comparable evidence.

## Proposed NPC quality vector

Do not collapse NPC quality into a single “believability” or reward score. Report separately:

1. **World grounding:** claims and actions are supported by information the resident could access.
2. **Epistemic calibration:** observed, measured, reported, inferred and unknown information remain distinct.
3. **Long-term continuity:** memories, promises, obligations and relationship state persist across revisits/absence.
4. **Social reciprocity:** residents react to one another's actions, testimony, commitments and conflicts.
5. **Action validity:** plans respect capability, authority, current revision, deadlines and preconditions.
6. **Latency / live tempo:** decisions arrive before their validity window expires; late plans do not commit retroactively.
7. **Privacy and consent:** restricted knowledge does not leak through dialogue, rumor, memory retrieval or model summaries.
8. **Behavioral diversity:** residents differ through authored goals/capabilities and grounded experiences, not just verbal style.
9. **Player legibility:** players can understand why an NPC acted, what evidence it used and what remains uncertain.
10. **Human experience:** players perceive residents as understandable and socially meaningful without manipulative emotional dependency.

## Benchmark protocol

### Objective/automated track

Run identical frozen worldlines through B0–B6 and tempo conditions. Use deterministic state-verifiers for obligations, resource settlement, privacy, worldline isolation, action validity and continuity. Keep a separate oracle-only diagnostic condition; production NPCs must not receive hidden state.

### Reproducibility track

Preserve build SHA, scenario ID, seed, content version, reducer version, cognition configuration, model/runtime version, policy version, observation receipts, memory IDs retrieved, state revision, action proposal/commit times, event chain and output hashes.

### Human track

Use the existing Four-NPC and 40-hour playtest programme. Ask about recognition, trust calibration, perceived agency, social coherence, repair after misinformation, absence/revisit continuity, accessibility, comfort and voluntary replay intent. Do not treat self-report, physiological signals or an LLM judge as substitutes for task truth; do not optimize emotional dependency.

## Acceptance targets and reporting

- Zero unauthorized actions or privacy leaks in frozen positive/negative fixtures.
- Zero accepted stale-revision actions.
- Zero false conversion of rumor/inference into observed world fact.
- 100% deterministic replay on declared fixed-profile tests.
- Long-term recall measured against controlled B0/B1 baselines, not only model self-report.
- Latency p50/p95/p99 by tempo and task class; distinguish inference latency, decision deadline misses and action commit latency.
- Memory budget, cognition CPU/GPU cost and dialogue cost reported separately.
- All B0–B6 results reported independently; no aggregate score can hide a hard invariant failure.
- Human confidence intervals and attrition reported; a benchmark pass is not proof of “player love”.

## Positioning

The literature indicates that long-term memory, runtime guardrails and reproducible evaluation remain underdeveloped in the analysed NPC research corpus. Firstlight's potential contribution is a cross-layer qualification method connecting durable resident memory, actor-relative epistemic state, privacy, action authority, live tempo, worldline replay and longitudinal human experience. Novelty and superiority require independent review and matched experiments; architecture diagrams alone are not evidence.
