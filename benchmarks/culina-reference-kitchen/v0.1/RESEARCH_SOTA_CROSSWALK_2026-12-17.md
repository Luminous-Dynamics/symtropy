# Culina Reference Kitchen — 2026 SOTA and benchmark-validity crosswalk

**Snapshot date:** 17 December 2026  
**Status:** literature and protocol design only; no physical trials.  
**Tracking issue:** [CULINA-SERVICE-BENCHMARK-VALIDITY-001 #8192](https://github.com/Luminous-Dynamics/symtropy/issues/8192)  
**Parent integration:** [CULINA-REFERENCE-KITCHEN-001 #8183](https://github.com/Luminous-Dynamics/symtropy/issues/8183) / draft [PR #8185](https://github.com/Luminous-Dynamics/symtropy/pull/8185)

## 1. The field is fragmented by measurement boundary

There is no defensible single kitchen SOTA number. Current specialist work measures different layers:

| Layer | Comparator | Current public result | What it does not prove |
|---|---|---|---|
| Kitchen robot manipulation | RoboCasa365 | 50-task public leaderboard; HexaShell (agentic) leads at 77.1 overall, with 84.4% Atomic-Seen / 70.0% Composite-Seen / 76.1% Composite-Unseen | Whole-kitchen safety, air quality, accepted meal service, cleaning, utilities, accessibility or durability |
| Long-horizon household activity | BEHAVIOR-1K / 2026 Challenge | 1,000 activities in the base benchmark; 2026 challenge uses 100 full-length tasks, 7 scenes and 20,000 teleoperation demonstrations | Real food quality, exposure, hygiene, physical resource consumption or household acceptance |
| Task-aware robot safety | SafeVLA-Bench | Across the evaluated RoboCasa-365 policy set, 38–56% of successful rollouts violate an active safety clause | Physical appliance, food, electrical, chemical or human safety qualification |
| Kitchen hood capture | Chen et al., *Building and Environment* (1 July 2026) | A specific push-pull system reports 95.9–97.1% capture efficiency at 360–480 m³/h with a 0.8 m/s capture jet | All hood types, all kitchens, installed field operation or occupant exposure |
| Installed ventilation delivery | LBNL review summarized in EPA CIAQ meeting minutes | Average installed/rated airflow ratio of 0.76 in the reviewed cohort | Universal performance of all residential installations or a direct pollutant-capture result |

Sources and scope:
- [RoboCasa365 leaderboard](https://robocasa.ai/leaderboard.html) (page updated 17 December 2026).
- [BEHAVIOR 2026 Challenge](https://behavior.stanford.edu/challenge/index.html), plus [evaluation rules](https://behavior.stanford.edu/challenge/evaluation.html).
- [SafeVLA-Bench project and leaderboard](https://safevla.org/) and [paper](https://arxiv.org/abs/2606.00773).
- [2026 push-pull residential hood study](https://doi.org/10.1016/j.buildenv.2026.114676).
- [EPA CIAQ meeting minutes, June 2024, p. 7](https://www.epa.gov/system/files/documents/2024-08/meeting_minutes_ciaq_june_2024.pdf#page=7), summarizing LBNL's review of residential kitchen ventilation.

The correct conclusion is not that one system is best. It is that the evidence boundaries do not overlap sufficiently to support a single composite ranking.

## 2. Benchmark validity is itself a research problem

The 2026 paper *What Are We Actually Benchmarking in Robot Manipulation?* audits shortcut solvability, statistical significance, distribution/sample overfitting and data-source dependence. It reports that only 53.3% of audited RoboCasa SOTA claims were provably statistically significant under its diagnostic. RoboCasa fares better than several commonly reported manipulation benchmarks, but it is not immune to validity concerns.

**Culina response:** carry these four diagnostics into every specialist comparison. Add method-sensitivity challenges wherever a measurand depends on a protocol. A score that cannot survive its own validity audit should not support a superiority claim.

Source: [Jiang et al. (2 June 2026)](https://arxiv.org/abs/2606.04233).

## 3. Important stale baseline found

The pinned draft kitchen-workcell manifest currently describes RoboCasa split targets against older leader values of **91.1% Atomic-Seen, 85.0% Composite-Seen and 80.0% Composite-Unseen**. The official leaderboard snapshot dated 17 December 2026 instead shows **84.4%, 70.0% and 76.1%** as the current best values on those respective splits.

This appears to be a stale or differently scoped source snapshot—not evidence that the workcell's underlying ambition is wrong. It must be reconciled by the owner of [KITCHEN-WORKCELL-001 #5618](https://github.com/Luminous-Dynamics/symtropy/issues/5618) / [draft PR #5621](https://github.com/Luminous-Dynamics/symtropy/pull/5621). Do not silently change the target source values or compare scores across different benchmark versions.

The leaderboard's current top entry is agentic; the leading WAM and VLA results are materially lower. Every comparison must preserve method family, allowed training data, observation restrictions, inference wrapper and official task splits. The leaderboard publishes point estimates, not confidence intervals.

## 4. Air-performance lessons

A capture-efficiency headline can conceal measurement and installation effects:

1. **Lab method scope matters.** ASTM E3087-18R26 is limited to wall-mounted domestic range hoods exhausting outdoors, within stated airflow and width limits; it excludes recirculating hoods. Other architectures require a method appropriate to their actual scope.
2. **Capture is not exposure.** Report source capture and every declared zone's pollutant time series separately. A strong hood capture result cannot establish that adjacent occupied zones remain clean.
3. **Installed performance differs from rated performance.** LBNL's reviewed cohort found mean installed airflow at 0.76 of rated flow, with duct resistance and installation/maintenance issues among the reasons.
4. **The test protocol can move the result.** A 2025 tracer-gas study tested six hoods at three injection rates; increasing injection from 20 to 40 L/min shifted average measured capture efficiency from 92.6% to 84.6%. This is a method-sensitivity warning, not a universal correction factor.

Sources: [ASTM method scope](https://store.astm.org/e3087-18r26.html); [LBNL/EPA summary](https://www.epa.gov/system/files/documents/2024-08/meeting_minutes_ciaq_june_2024.pdf#page=7); [tracer-injection sensitivity study](https://doi.org/10.1080/23744731.2025.2528011).

**Culina implication:** use a two-part air challenge. First, reproduce the matched method-specific capture baseline. Second, show a reduction in paired occupant-zone concentration-time proxy across all monitored zones, with zone-level peak/p95 safeguards. Keep airflow, noise, thermal conditions, filter state and energy visible. Do not substitute a single hood efficiency for whole-room exposure.

## 5. The proposed paradigm shift: verified meal service

Use the **attempted resident-authored meal service** as the cross-domain unit of analysis.

A meal-service episode binds:
- resident intent, serving count, hard constraints and approved substitutions;
- exact recipe/task graph and ingredient identities/lots;
- geometry, room zones, appliance/module and firmware revisions;
- control/policy build, declared automation and manual interventions;
- air, thermal, electrical, water and mass-balance observations;
- task completion, accepted edible output and independent meal acceptance;
- hygiene/cleaning/reset evidence;
- interruption, manual handoff, recovery and post-service state;
- metrology, uncertainty, operator, allocation and raw evidence digests.

This composes existing owners; it does not replace them:
- #4531 provides the room-scale cell and common event/resource trace.
- #5618/#5621 own the task/metric catalogue and matched-crossover analysis plan.
- #5894 owns measurement instruments and calibration.
- #5896/#5903 own task-aware safety scoring.
- #8177/#8178 own air-exposure accounting.
- #6032 owns hygiene evidence.
- #2374 owns the resident culinary journey and cook agency.

The machine-readable contract is verified-meal-service-protocol.json in this directory. It references owner-native metric IDs and defines the episode denominator, claim states, benchmark-integrity diagnostics and dated external baselines.

## 6. How to beat the field without gaming a score

### Robotics

First reproduce the official RoboCasa365 result under its exact three splits, data restrictions, observation inputs, inference wrapper and episode protocol. Then attempt a **+3 percentage-point overall** improvement over the contemporaneous official leader, with no split more than 1 point below its leader. These are challenge hypotheses, not results. An official submission score and a separate repeated-evaluation uncertainty analysis are both required. Do not report simulator results as physical kitchen outcomes.

BEHAVIOR-1K is a second, complementary challenge for long-horizon household tasks. Preserve its Q/partial-goal score, full-task completion and efficiency metrics as separate outcomes; do not infer full meal completion from partial BDDL credit.

### Safety

Do not invent a second safety benchmark. Use the existing task-aware success-but-unsafe evaluator and preserve its active-spec coverage, unsafe-success rate, severity and stop behavior. The SafeVLA result makes task-success-only optimization indefensible.

### Air and comfort

Aim for at least **20% lower paired occupant-zone pollutant concentration-time proxy** against a named, method-matched incumbent, with no monitored zone's preregistered peak/p95 worsened. Challenge the 95.9–97.1% capture range only with comparable test geometry, source, flow and method. Treat **0.90 installed/rated airflow** as an engineering hypothesis for a specific qualified installation—not a universal norm.

### Whole meal service

Do not invent universal percentage improvements before the incumbent baseline exists. Use the existing randomized matched-crossover plan and power analysis. Seek Pareto improvement in at least one preregistered resource/effort endpoint while preserving accepted output, resident intent, safety, hygiene, accessibility and worst-stratum results. Publish trade-offs and losses.

### Validity

Before a superiority claim, pass the four benchmark-validity diagnostics, report measurement uncertainty, retain failures and indeterminate runs, and demonstrate independent replay/replication. Prefer a smaller credible result over a large unreplicable headline.

## 7. Next evidence gates

1. Owner review of the cross-owner bindings and the stale RoboCasa baseline.
2. Exact source/evaluator/data revisions and method scopes frozen before confirmatory comparisons.
3. M1 geometry and test-cell admission by #4531; M2 instrument and calibration admission by #5894.
4. Synthetic contract tests are allowed now; physical tests remain blocked until owner/professional approvals.
5. Unoccupied physical trial results precede any consented human study; human trials require independent privacy/ethics and safety review.
6. Independent replication binds the exact tested configuration and preserves all adverse/unknown results.

## Claim ceiling

This is a research and benchmark-design artifact. The Reference Kitchen remains a draft profile with unselected geometry, no selected instruments, zero physical runs and zero real measurements. No kitchen, appliance, ventilation system, robot, user outcome, hygienic condition or product has been qualified or shown superior.
