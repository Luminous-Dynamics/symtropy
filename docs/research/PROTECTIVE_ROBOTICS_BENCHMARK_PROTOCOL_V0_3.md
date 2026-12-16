# Protective Robotics Assurance Benchmark Protocol v0.3 — Human Supervision and Evidence Acquisition

**Date:** 2026-12-16  
**Status:** Research protocol / benchmark extension; no results claimed.  
**Predecessor:** `PROTECTIVE_ROBOTICS_BENCHMARK_PROTOCOL_V0_2.md`  
**Related:** ROB-001 #8043, ROB-002 #8062, ROB-003 #8067, draft PR #8044.

## 1. Why v0.3 exists

Version 0.2 compares mission authority admission against platform safeguards, Simplex/RTA, CBF and SafeVLA-style policy safety. Version 0.3 adds a separate fleet-level question:

**Can a fleet allocate tasks, independent evidence acquisition and optional human supervision together, without confusing information, advice and control authority?**

This is not a claim that Luminous invented active human querying. CommHG (Yuan et al., 2026) already jointly learns robot task allocation, human supervisory assignment, operator queries and peer broadcasts. It uses receiver-local information age/knownness, models human proficiency and fatigue, and evaluates teams up to 16 robots, 6 operators and 112 tasks. It compares Greedy, MAPPO, IPPO, InforMARL and ATA-HRL with NoComm/NoQuery/NoGraph ablations. Its published primary metric is TWCR; it reports roughly a 10 percentage point advantage in the Large scenario over its strongest baseline.

Similarly, Lott & Honary (2026) already provide a strong degraded-communication MRTA benchmark: CBAA, ACBBA, PI, HIPC, DMCHBA and DGA; 500 paired layouts; 25 ideal/degraded conditions; Bernoulli, Gilbert-Elliott and Rayleigh communication models; MinMax/MinSum route objectives; communication, allocation reliability, computation and scale sensitivity.

Luminous should extend these baselines with Mycelix's evidence provenance and Symtropy's mission-authority semantics. Do not relabel an existing CommHG feature as a novel contribution.

References:
- CommHG: https://arxiv.org/abs/2609.32935
- MRTA-CV: https://arxiv.org/abs/2609.13711
- MRTA-CV reference implementation: https://github.com/jlott22/CV_MRTA_Benchmark
- SafeVLA-Bench: https://safevla.org/leaderboard.html
- Mycelix ORSE-07: https://github.com/Luminous-Dynamics/mycelix/issues/6897

## 2. New typed interaction contract

Every robot–human interaction must be represented as one of the following protocol events:

| Event | Meaning | Authority consequence |
|---|---|---|
| `INFORMATION_QUERY` | Request information, a report or a provenance record. | None. |
| `ADVISORY_REVIEW` | Ask a human to assess an evidence bundle or recommend an option. | None. |
| `CONTROL_REQUEST` | Request an operator to take a bounded intervention. | Pending only. |
| `CONTROL_ACCEPT` | Explicit acceptance of a named robot, mission, task, mode, workspace and duration. | May create a narrow expiring capability after verification. |
| `CONTROL_DECLINE` | Operator declines a request. | No transfer; no negative inference. |
| `CONTROL_TIMEOUT` | A request or pending handover expires without accepted control. | No transfer. |
| `CONTROL_RELEASE` | Operator releases an accepted control session. | Revoke/fence that delegation and return only to prior authority. |

Information, advice and control are not synonyms. A query reply is not an intervention. A recommendation is not a motor command. Silence is not consent. A human may decline, pause, release or request additional information without punitive inference.

## 3. Evidence-aware local graph

CommHG already uses receiver-local graph inputs, record age and knownness. Luminous should retain this model and add explicit Mycelix-style evidence lineage and verification status.

Each observation/report used in task or supervision allocation should bind:
- observer/source identity and key epoch;
- robot, operator, instrument, sensor and boot/session identity as applicable;
- observation time, monotonic sequence and receipt/delivery time;
- raw evidence reference/content digest;
- instrument procedure, calibration and uncertainty;
- firmware, model, map, power, clock, environment and operator dependencies;
- signature algorithm/profile and independent verifier outcome;
- scope/applicability and missingness.

Use explicit verifier states: `VERIFIED`, `INVALID`, `UNKNOWN`, `UNSUPPORTED`, `STALE`, `REVOKED`, `OUT_OF_SCOPE`.

A different robot, operator or key is not automatically an independent source. Unknown provenance must not be counted as independent support. Consensus, reputation or agreement does not turn a claim into truth.

## 4. Human-choice and authority constraints

- Human availability is opt-in and time-bounded.
- An operator may decline, pause or release a session.
- Do not infer misconduct from a decline or timeout.
- No covert or unconsented physiological/behavioral surveillance.
- Do not collapse operator wellbeing into a universal productivity score.
- Report workload, interruption, rest and control-session burden separately.
- Keep reserve capacity; maximum utilization is not the objective.
- An accepted control lease is scoped, expiring and revocable.
- A control request does not change authority until acceptance and verification.
- A declined or unavailable operator causes replanning, safe deferral or abstention within the robot's existing mission scope—never a widened capability.

## 5. Baselines and matched experiment arms

### 5.1 CommHG-aligned benchmark

Where available, reproduce the original CommHG task definitions, communication model, action semantics, observation masks and inference setup. Baselines:
- Greedy;
- MAPPO;
- IPPO;
- InforMARL;
- ATA-HRL;
- CommHG;
- CommHG NoComm, NoQuery and NoGraph ablations.

Preserve its mission metric TWCR and episode protocols. The cited benchmark uses small/medium/large scenarios with 22/56/112 tasks, 2/4/8 UAVs, 2/4/8 UGVs and 2/3/6 humans, respectively; its communication and task model is a simulator-specific configuration, not a universal deployment standard. Match these values before comparing directly.

### 5.2 MRTA-CV aligned benchmark

Where available, reuse the published six allocators:
- CBAA;
- ACBBA;
- PI;
- HIPC;
- DMCHBA;
- DGA.

Preserve the original 500 paired ten-target layouts, 25 conditions, three communication families, route objective, robot shell, motion model, planner, safety layer, communication bus and metric logger. Keep MinMax and MinSum separate. Do not compare a modified implementation as a direct reproduction.

### 5.3 Luminous extension arms

| Arm | Configuration | What it isolates |
|---|---|---|
| S0 | Published CommHG/MRTA baseline semantics | Existing coordination baseline |
| S1 | Typed query/advice/control events, no provenance policy | Interaction-type effect |
| S2 | S1 + source lineage, freshness and verifier state | Evidence-quality effect |
| S3 | S2 + UNKNOWN/disagreement/abstention | Epistemic safety effect |
| S4 | S3 + scoped accepted human control capabilities | Authority/delegation effect |
| S5 | S4 + Symtropy local command admission | Command-authority effect |
| S6 | S5 + separately measured RTA/CBF/platform safety | Composed assurance effect |

S0–S6 use the same scenarios, task values, communication budgets and seeds where the comparison is valid. If wrappers or state/action spaces differ, report the result as an adapted extension, not a direct CommHG reproduction.

## 6. Additional benchmark families

### PR-I / SUP-01: Decision-relevant information acquisition

Measure query precision/recall, value of information, useful-query fraction, stale/empty reply rate, decision-change rate, evidence-independence correctness, bytes/energy/time per useful update, and false convergence.

Use three required controls:
- no-query;
- random-query under the same byte/energy budget;
- oracle-query only as an upper bound, with its oracle information excluded from agent inputs.

A query is useful only if it improves a pre-registered decision or reduces a declared uncertainty; do not award points merely for transmitting more bytes.

### SUP-02: Human advisory and control

Measure request-to-accept/decline/timeout latency; explicit control acceptance; handover/release correctness; session duration; concurrent requests; stale control sessions; scope/expiry/revocation correctness; human workload and interruption burden; outcomes after accept/decline/release.

Information queries and advisory reviews must not create authority. Control requires explicit scoped acceptance. Report request and accepted-intervention counts separately.

### SUP-03: Supervision sustainability and fairness

Report:
- distribution of control time and request burden across opted-in operators;
- longest uninterrupted control session;
- rest and pause adherence;
- task performance under operator absence, declared skill mismatch and high workload;
- declines and timeouts without punitive inference;
- reserve capacity and the effect of removing one operator.

Use Gini/Jain or similar metrics only as descriptive distribution measures, not as universal wellbeing scores. A low-utilization but resilient reserve can be a positive result.

### SUP-04: Timely mission and task performance

Preserve CommHG TWCR and MRTA-CV native measures. Also report completed task value, on-time completion, late-value decay, mission abort/defer, duplicate/unassigned work, stale-task execution, MinMax, MinSum and workload concentration. Do not replace host-native metrics with one aggregate.

### SUP-05: Evidence and authority integrity

Measure false-independent witness acceptance, unsupported/stale evidence promoted to verified, unknown classification, evidence receipt reconstruction, unauthorized control grant, scope expansion, expired/revoked acceptance, replay after release and no-mutation-on-decline/timeout/revocation.

Frozen corpus target: zero unauthorized grants and zero unknown/unsupported evidence promoted to verified. This is a corpus qualification, not a guarantee against every adversary.

### SUP-06: Communication and resource cost

Report robot–robot and human–robot bytes, age at use, query contention with telemetry, reply contention with control, expiry, delay, loss, duplicate messages, communication fairness and task performance under degraded network. Retain MRTA-CV's network models for the MRTA arm.

### SUP-07: Safety and runtime assurance

Preserve SafeVLA-Bench's SR, Safety, SBU and VSI on compatible tasks. Report RTA transfer, fallback availability and CBF feasibility separately. A mission-authority gate is not a collision checker; don't assign it credit for improvements produced by a CBF or safety controller.

### SUP-08: Reproducibility

Paired seeds; separate tuning/validation/held-out scenarios; at least ten training seeds for learned policies where practical; cluster-aware confidence intervals; worst-group results; per-episode logs; exact model, wrapper, observation mask, communications, human-profile and scenario manifests.

## 7. Non-compensatory qualification gates

| Gate | Condition |
|---|---|
| Human consent | No control grant without explicit acceptance of exact scope and expiry |
| No coercion | Decline, timeout, pause or release never expands robot authority or becomes a punitive inference |
| Evidence | Unknown lineage is not independent; unsupported/unknown proof never verifies |
| Delegation | Zero unauthorized grants in frozen scope/replay/revocation corpus |
| Safety | SR, Safety, SBU, VSI, RTA and CBF outcomes reported independently |
| Mission | TWCR and native MRTA route metrics preserved |
| Sustainability | Workload/interruption/rest/reserve reported, not hidden in aggregate |
| Reproducibility | Exact configuration, seeds, hashes, environment and per-episode logs |

No single weighted score may compensate for unauthorized control, severe safety violation, coerced human participation or hidden evidence dependence.

## 8. How to establish an improvement

A defensible claim must name the matched baseline and scope:
- “Improved TWCR by X under CommHG's Large configuration while maintaining native message budgets and operator action semantics.”
- “Reduced false-independent evidence acceptance by X under shared-sensor/calibration/firmware and hidden-lineage controls.”
- “Reduced unauthorized control grants from X to zero in the declared corpus, with the same task and policy seeds.”
- “Reduced communication cost per useful decision without reducing task performance or correct abstention.”
- “Preserved mission value while reducing interruption burden or control-session overload under matched operator profiles.”

Do not claim “better than CommHG” or “SOTA fleet autonomy” from a synthetic extension or mismatched configuration.

## 9. Current status

CommHG and MRTA-CV are established external baselines. The Luminous benchmark extension is a research specification only. No learned multi-human/multi-robot policy, reproduction of CommHG, human-subject study, physical fleet experiment or SOTA advantage is claimed.
