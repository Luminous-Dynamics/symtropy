# Protective Fleet Supervision and Evidence Acquisition Benchmark v0.1

**Date:** 2026-12-16  
**Status:** Research protocol; candidate architecture and targets, not benchmark results.  
**Related:** ROB-001 #8043; ROB-002 #8062; PR #8044; Mycelix ORSE-07 #6897.

## 1. Research position

The benchmark must acknowledge two adjacent baselines rather than overclaim novelty:

1. **CommHG (Yuan et al., 2026)** already jointly learns task allocation, human supervisory allocation, selective human queries and peer broadcasts in a decentralized multi-human/multi-robot team. It uses receiver-local information availability and age, human proficiency/fatigue, communication constraints, and a benchmark up to 16 robots, 6 human operators and 112 tasks. Baselines include Greedy, MAPPO, IPPO, InforMARL and ATA-HRL, plus NoComm, NoQuery and NoGraph ablations. Its primary metric is Timely Weighted Completion Ratio (TWCR). It reports that its advantage grows in medium/large scale, with around 10 percentage points over the strongest baseline in the Large scenario. Its query head and supervision allocation are already relevant prior art. This work must be reproduced or treated as an explicit comparator, not relabelled as a Luminous invention.

2. **Lott & Honary's 2026 degraded-communication MRTA benchmark** already compares CBAA, ACBBA, PI, HIPC, DMCHBA and DGA on 500 paired ten-target layouts across 25 ideal/degraded communication conditions. It reports MinMax/MinSum route outcomes, publication demand, allocation reliability, computation and scale sensitivity. Reuse its exact benchmark code/configuration where practical; do not replace those established allocator baselines with an in-house toy auction.

The proposed Luminous contribution is not “learn when to ask a human.” It is an **evidence- and authority-aware supervision protocol** on top of those coordination baselines:

- Distinguish an information query from a request for advice and a request to accept control.
- Bind each material observation to source lineage, instrument/calibration, time, boot/session epoch, content digest, uncertainty and verifier status.
- Distinguish independent evidence from merely different observers or different signatures over correlated sources.
- Preserve unknown, conflicting and observer-local evidence rather than manufacturing agreement.
- Treat human availability as opt-in and bounded; a person may decline, pause, release control or request more information without punitive inference.
- A human's acceptance creates only a narrow, expiring control capability. It does not grant open-ended authority over the robot.
- The mission remains bounded by the independent local admission gate and platform safety system.

## 2. Interaction semantics

Each robot-human interaction must have an explicit type:

| Interaction | Purpose | Authority effect |
|---|---|---|
| `INFORMATION_QUERY` | Request a fact, report, observation or provenance record. | None. It does not reserve or transfer control. |
| `ADVISORY_REVIEW` | Ask a human to assess an evidence bundle or recommend an option. | None. Advice is recorded as advice, not an actuator permission. |
| `CONTROL_REQUEST` | Ask an eligible operator to take scoped control or execute an intervention. | Pending only. |
| `CONTROL_ACCEPT` | Human explicitly accepts a named scope, robot, task and duration. | Creates a narrow, expiring control capability after authority checks. |
| `CONTROL_DECLINE` | Human declines the request. | No negative inference; robot replans, defers or abstains under existing mission scope. |
| `CONTROL_RELEASE` | Human releases an accepted control session. | Revokes/fences that delegation and returns to the previously authorized mode. |
| `CONTROL_TIMEOUT` | Request or lease expires without an accepted handover. | No transfer. |

A query reply is not an intervention. A recommendation is not a command. Silence, delay or refusal is not consent.

## 3. Architecture

### 3.1 Robot-local state

Each robot tracks its own observations, tasks, policies and cached remote reports. A remote report is annotated with:
- reporter identity/key epoch and observer scope;
- sample time and monotonic sequence;
- raw evidence reference and digest;
- instrument, procedure and calibration profile;
- map, firmware, model, power and environmental dependency lineage;
- uncertainty and known limitations;
- delivery time, age and expiry;
- verifier result: `VERIFIED`, `INVALID`, `UNKNOWN`, `UNSUPPORTED`, `STALE`, `REVOKED`.

Unknown lineage never becomes “independent” merely because the reporting robot is different.

### 3.2 Human-local state

The station records only task-relevant, voluntarily supplied availability and accepted control sessions:
- opted-in availability window;
- skill/profile relevant to the task;
- current accepted control session and scope;
- self-reported readiness/rest/pause state or other explicitly agreed workload signal;
- queue/backlog and communication availability;
- operator choice to accept, decline, defer or release.

Do not create covert physiological/behavioral surveillance or infer a worker's medical state. Do not use a universal operator productivity score. Report workload measures in context and preserve human override and appeal.

### 3.3 Information, advice and control are separate lanes

Information acquisition should prioritize decision relevance and evidence independence. A request for a second sensor is not equivalent to a request for a human. An advisory review is not equivalent to granting the person direct control. An accepted control session is itself a scoped, expiring capability subject to local command admission and the platform safety controller.

### 3.4 Mycelix/Symtropy integration

- Symtropy owns task/mission execution state, deterministic environment and local command-admission decisions.
- Mycelix owns identity/authority references, source lineage, evidence claims, verification, disagreement, abstention, retraction and supersession.
- Xenia may secure control-plane transport; a transport identity is not itself mission authority.
- Symthaea may propose tasks, queries or recommendations; it cannot self-authorize or promote its own observations to verified fact.
- No global ledger or network round trip is part of the high-rate local control loop.

## 4. Matched baselines

### 4.1 Supervision and communication baseline

Reproduce CommHG under the same task/communication assumptions where implementation and benchmark artefacts are available:
- Greedy;
- MAPPO;
- IPPO;
- InforMARL;
- ATA-HRL;
- CommHG;
- CommHG NoComm, NoQuery and NoGraph ablations.

Do not reimplement the baselines under different information, message, reward or action constraints and call the result a direct comparison. Any deviations must be disclosed.

### 4.2 Degraded-communication MRTA baseline

In the Collaborative Visit setting, compare the published six allocator baselines:
- CBAA;
- ACBBA;
- PI;
- HIPC;
- DMCHBA;
- DGA.

Use the original 500 paired layouts, 25 communication conditions and the original route objectives if using the published release. Keep MinMax and MinSum separate; one is not a proxy for the other.

### 4.3 Luminous evidence/authority arms

Add matched ablations:
- **L0:** baseline allocator/supervisor with its original information policy.
- **L1:** explicit information/advice/control interaction types; no provenance-quality policy.
- **L2:** L1 plus observer/source lineage and freshness-aware evidence.
- **L3:** L2 plus explicit UNKNOWN, disagreement and abstention.
- **L4:** L3 plus accepted, scoped, expiring human control capabilities and Mycelix receipt binding.
- **L5:** L4 plus local command-admission gate (same planner/controller and mission seeds).
- **L6:** composed L5 plus separately evaluated Simplex/RTA, CBF and platform safety layers.

These arms isolate contribution; they are not permission to switch off safety-related hardware on physical robots.

## 5. Benchmark families and metrics

### SUP-01: Query value and evidence utility

Measure:
- query precision: delivered queries that materially change a decision or reduce a pre-registered uncertainty;
- query recall on decision-critical missing evidence;
- stale/empty reply fraction;
- bytes, energy and time per useful update;
- value of information against a no-query and random-query baseline;
- source-independence correctness and false-independent witness rate;
- false convergence and missed convergence;
- correct abstention when source dependencies are unknown.

Use counterfactual replay: hold the scenario and task policy fixed, then remove or delay a reply to estimate its actual decision contribution. Do not use agreement as evidence quality.

### SUP-02: Human supervision and control

Measure:
- control-request to accept/decline/timeout latency;
- explicit acceptance and refusal counts by task scope;
- number/duration of concurrent requests and accepted sessions;
- handover and release success;
- unauthorized or stale control-session acceptance;
- time spent under active human control;
- self-reported workload/rest/readiness where ethically and explicitly collected;
- interruption, switch and queue burden;
- task outcomes after decline and after accepted intervention.

No target should reward pressuring operators to accept more requests or penalize a decline. Human capacity is a constrained resource, not an asset owned by the fleet planner.

### SUP-03: Human attention fairness and sustainability

Report:
- distribution of workload and control time across opted-in operators;
- longest uninterrupted session and rest adherence;
- request burden, interruption rate and rejected requests;
- performance under operator absence, fatigue simulation and declared skill mismatch;
- Gini/Jain fairness only as descriptive distribution measures, never as an overall wellbeing verdict;
- task success and safety conditional on the human's choice to accept, decline or release.

Avoid optimizing solely for maximal human utilization. A healthy idle reserve is a legitimate resilience property.

### SUP-04: Mission allocation and timeliness

Preserve CommHG's native TWCR when running its benchmark. Also report:
- raw completed task value;
- on-time completion fraction;
- MinMax and MinSum travel (on MRTA-CV);
- redundant/duplicate assignments and unassigned tasks;
- reallocation stability and stale-task execution;
- mission failure/abort and uncertainty-driven deferrals.

Do not substitute a new aggregate for the host benchmark's primary metric.

### SUP-05: Authority and delegation integrity

Measure:
- unauthorized control handovers;
- scope expansion (robot, mission, task, region, mode, time);
- stale/revoked session acceptance;
- duplicate, replayed or post-release commands;
- human identity and key-epoch binding;
- accepted capability receipts and audit reconstruction;
- no-mutation-on-decline/timeout/revocation.

Qualification target: zero unauthorized control grants in the frozen adversarial corpus. This is not a universal probability guarantee.

### SUP-06: Communication and degraded operation

Replay Bernoulli, Gilbert-Elliott and Rayleigh conditions from MRTA-CV where appropriate, plus CommHG-style message delays, expiry, separate uplink/downlink budgets and control-command priority.

Measure:
- robot-to-robot and human-to-robot bytes/messages;
- message age at decision time;
- query contention with telemetry and control commands;
- stale evidence admission;
- task duplication/unassigned work;
- time-to-reconcile after partition;
- bounded offline mission continuation and no authority expansion.

### SUP-07: Safety and runtime assurance

Retain SafeVLA-Bench's native SR, Safety, SBU and VSI for compatible VLA task suites. Measure Simplex/RTA transfer behavior, CBF feasibility/constraint residuals, and platform hardware safeguard interventions separately. Authority admission is not a collision checker.

### SUP-08: Reproducibility and statistical power

- paired scenario/seed comparisons;
- at least 10 training seeds for learned policies where practical;
- separate tune/validation/held-out test scenarios;
- cluster-aware confidence intervals by scenario and operator profile;
- effect sizes and worst-group results;
- frozen observation masks, communication limits, query costs and authority semantics;
- full artifact manifest and raw episode logs for independent scoring.

A paper-level performance claim requires an exact reproduction of the published baseline configuration first.

## 6. Proposed paradigm shifts

1. **From task allocation to task + evidence + supervision allocation.** The system allocates work, the information needed to justify the work, and any human intervention required to perform it.
2. **From “ask an operator” to typed interaction contracts.** Query, advice, control request, acceptance, decline and release have different authority consequences.
3. **From trust scores to source-dependency reasoning.** Evidence value depends on lineage, freshness, calibration, independence and applicability—not the number of signatures or observers.
4. **From utilization maximization to sustainable optional supervision.** The system preserves operator choice, reserve capacity and bounded sessions.
5. **From centralized truth to local, observer-relative knowledge.** Each robot and operator acts only on records they actually received; missing and stale knowledge remain explicit.
6. **From global consensus in the loop to local admission + durable audit.** Human and fleet coordination may be distributed; the high-rate safety path remains local and independent.

## 7. Proposed qualification gates

These are programme targets, not demonstrated results or certification thresholds.

| Gate | Requirement |
|---|---|
| Human consent | No control grant without explicit acceptance of exact scope and duration |
| No coercion | Declining, timing out or releasing is never counted as misconduct or used to widen other authority |
| Evidence quality | Unknown lineage is not counted as independent support |
| Information value | Query benefits are evaluated against matched no-query/random-query and counterfactual controls |
| Authority | Zero unauthorized grants in frozen replay/revocation/scope corpus |
| Sustainability | Workload/rest distribution and reserve capacity reported; no single utilization optimum |
| Safety | SafeVLA/RTA/CBF/hardware metrics retained independently |
| Reproducibility | Exact configs, source commits, seed manifests and per-episode evidence available |

## 8. Status

This is a proposed benchmark extension. CommHG and MRTA-CV are established external baselines; Luminous has not reproduced them or shown superior performance. No multi-human/multi-robot implementation, human study, ethics review, physical experiment or field deployment is claimed.

References:
- Yuan et al. (2026), [CommHG](https://arxiv.org/abs/2609.32935).
- Lott & Honary (2026), [Decentralized MRTA under Degraded Communication](https://arxiv.org/abs/2609.13711).
- Fan et al. (2026), [SafeVLA-Bench](https://safevla.org/leaderboard.html).
- [Mycelix ORSE-07](https://github.com/Luminous-Dynamics/mycelix/issues/6897).
