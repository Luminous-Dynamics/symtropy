# Protective Robotics Assurance Profile v0.1

**Status:** Research specification / design proposal. Not implementation, certification, or field evidence.

**Programme:** Luminous Cooperative Assurance Fabric (working designation; naming not legally cleared).

**Scope:** Protective robotics for inspection, search and rescue, hazard observation, evacuation support, and infrastructure protection.

**Related work:** Symtropy issue [#8043](https://github.com/Luminous-Dynamics/symtropy/issues/8043); Mycelix ORSE-07 [#6897](https://github.com/Luminous-Dynamics/mycelix/issues/6897); Symtropy ORSE-Bench draft [PR #8040](https://github.com/Luminous-Dynamics/symtropy/pull/8040); Symtropy Fair-Play Assurance draft [PR #8034](https://github.com/Luminous-Dynamics/symtropy/pull/8034), which is a separate game-state-finality programme and not a physical-robot safety implementation.

---

## 1. Executive design decision

The first protective-robotics contribution should not be another fleet transport, another general-purpose planner, or a global consensus call in the motor loop. It should be a **bounded local actuation-admission boundary** that connects:

1. a slow, authenticated authority/control plane;
2. replaceable cognitive and optimization components;
3. a deterministic, locally available admission gate;
4. an independent platform/hardware safety system; and
5. an auditable evidence and provenance system.

The main paradigm shift is:

> **Separate permission to pursue a mission from permission to emit a particular command, and separate both from the physical safety controller's authority over the machine.**

A mission lease is not a motor command. A command-admission decision is not a safety certification. A cryptographic signature is not evidence that a physical observation is true. A model proposal is never self-authorizing.

The high-rate local control path must not require a network round trip, Holochain transaction, remote verifier, or global consensus. Remote authority can constrain or revoke future actions, but loss of connectivity must not expand the robot's offline permissions.

## 2. Repository audit and current integration point

The profile is grounded in these files inspected on 2026-12-16:

| Repository path | Observed current contract | Integration implication |
|---|---|---|
| `crates/bridges/symtropy-robotics-bridge-core/src/agent.rs` | `RoboticAgent::can_act()` defaults to `true`; `tick_motor_commands_with` calls `tick` and `MotorPlanner::plan` without consulting `can_act`. | An advisory method is not an enforcement boundary. |
| `crates/bridges/symtropy-robotics-bridge-core/src/safety.rs` | `JointSafetyAuthority` maps supplied surprise values into `SafetyTier` and scales gains. It iterates only over supplied values, leaving omitted joint tiers unchanged; it has no per-joint freshness/validity status or explicit finite/non-negative validation. A negative infinity currently satisfies `< 1.0` and maps to Green. | A gain mapper is not a safety-rated controller or an authenticated mission permission; incomplete or malformed evidence needs explicit fail-closed semantics. |
| `crates/bridges/symtropy-robotics-bridge-core/src/motor.rs` | `MotorPlanner` returns a vector of per-actuator commands; `UniformGainPlanner` is explicitly a trivial baseline, not a realistic controller. | A common admission interface can sit between planners and the downstream platform adapter. |
| `crates/bridges/symtropy-robotics-bridge/src/agent.rs` | The Bevy simulation path applies `CognitiveBrain.motor_output` to simulated physics torque with a fixed gain. The inspected function does not show the core `can_act` or `JointSafetyAuthority` gate. | Add explicit simulation admission and tests. This is a simulation-code finding, not evidence of a physical hardware bypass. |
| `crates/bridges/symtropy-robotics-bridge-core/src/haptic.rs` | `HapticAttestation` carries joint/platform IDs, a resistance value, signature bytes and a public key; `HapticOracle::sign_haptic_encounter` accepts only joint ID and resistance, and the trait has no verification method. The type does not bind sample time, boot epoch, monotonic sequence, calibration/procedure, raw-evidence digest or dependency lineage. | Treat this as a provisional observation payload. Extend its provenance contract and use independent verification before calling it a verified physical attestation. |
| `crates/bridges/symtropy-robotics-bridge-core/Cargo.toml` | Core robotics bridge is `Apache-2.0 OR MIT`. | Keep generic admission types and tests in this permissively licensed core where possible. |
| `crates/bridges/symtropy-robotics-bridge/Cargo.toml` | Bevy application bridge is `AGPL-3.0-or-later` and deliberately excluded from the root workspace for licensing reasons. | Keep Bevy-specific simulation/adapter wiring here; do not blur the license boundary. |
| `crates/core/symtropy-net-core/src/authority.rs` | `SpatialAuthority` maps bodies to peer IDs and supports distance-based claims. | Peer/body ownership is not a signed, scoped, expiring mission capability. |
| `crates/core/symtropy-net-core/src/state.rs` | `StateAuthority` separates Local, Replicated and Consensus state. | Useful classification vocabulary; it does not itself authenticate writers or define physical permissions. |

The inspected source revisions are recorded in the research traceability file accompanying this specification. Re-check file SHAs before implementation because the main branch may advance.

### 2.1 Additional observation-provenance gap

The current `HapticAttestation` shape is a useful starting point for robot-sourced physical observations, but a public key plus opaque signature bytes does not by itself provide a verifiable attestation contract. The current type lacks sample-time/freshness semantics, a monotonic observation sequence, boot/session binding, calibration and measurement-procedure identity, raw-evidence reference/digest, declared common dependencies, signature-algorithm/profile identity, and an explicit verifier. The signer interface should bind these fields into a canonical, versioned transcript; the verifier should return scoped verification evidence rather than a Boolean that implies physical truth.

Likewise, `JointSafetyAuthority::update_from_surprise` accepts a slice that may be shorter than the actuator count and leaves the remaining tier values unchanged. That may preserve a previous conservative tier, but the caller cannot distinguish a current observation from a stale retained tier. Invalid numeric values are not explicitly rejected; notably, negative infinity follows the `< 1.0` branch and maps to Green. A later implementation should represent per-joint observation validity/freshness explicitly and fail to a separately defined restrictive state when the input is missing, malformed, or stale. The exact restrictive response must be validated for each platform rather than assumed universally safe.

### 2.2 What this audit does not establish

It does not establish that Symtropy currently controls a real robot, that the Bevy torque path reaches a physical actuator, or that any hardware safety system is bypassed. It establishes that the visible software APIs need an explicit and testable boundary before any physical integration claim is made.

## 3. Architecture: two coupled planes and one independent physical authority

### 3.1 Mission authority plane — slow path

The authority plane issues and revokes narrow capabilities. It may use Mycelix identity, credential, governance and receipt primitives, and a secured control-plane connection. It should authorize mission scope and capability classes, not individual high-frequency motor ticks.

A mission capability (lease) should bind at least:

- protocol and schema version;
- mission ID and lease ID;
- robot identity and enrolled key identity/epoch;
- physical platform profile and hardware identity reference;
- robot boot epoch;
- task/capability scope (for example observe, map, inspect, report, deliver a specified aid payload);
- geographic/workspace region and permitted operating modes;
- speed, force, energy, duty-cycle, time and other dimensioned resource ceilings, where appropriate;
- policy, catalog, calibration and dependency-profile digests;
- revocation epoch and issuer authority snapshot;
- signed issue/receipt time, maximum clock uncertainty, portable expiry and offline-duration budget;
- a verifier-issued local monotonic validity deadline and offline deadline, derived for the current robot boot from the signed time bounds and clock-uncertainty estimate (these local monotonic coordinates are cached outputs, not issuer-signed portable fields);
- required reconciliation conditions;
- evidence/receipt references and the verifier profile used.

The exact physical bounds belong to a validated, platform-specific profile. This document does not invent universal speed, force, braking, or stopping-distance values.

### 3.2 Local admission plane — high-rate path

The local gate evaluates a planner's proposal against the last verified lease and current local context. It should be deterministic, bounded in computation and available without a network call.

The gate checks:

- mission lease exists and has already passed issuer/signature/policy verification;
- robot identity, hardware profile, boot epoch and current mission match;
- lease is not expired under a conservative monotonic deadline;
- local revocation state is current enough for the admitted offline policy;
- policy, platform, calibration, map and dependency digests match the admitted versions;
- operation and region remain inside the capability scope;
- sensor data and localization satisfy task-specific freshness/uncertainty limits;
- watchdog, interlock and E-stop state permit the requested operating mode;
- command vector has the exact actuator dimension;
- all values are finite and inside the independently validated per-actuator envelope;
- command sequence and context are current, non-replayed, and bound to the current boot/session epoch;
- resource and time budgets are not exceeded.

The result is a typed admission decision. Only an `ALLOW_BOUNDED` result can be handed to the next platform layer. The gate does not compute a safe trajectory or replace the safety controller.

### 3.3 Independent physical safety authority

A platform-specific safety-rated controller, certified interlocks, braking system, emergency stop, safe torque off, speed/force limiting, or other engineered safeguards remain authoritative for physical safety as appropriate to the machine and deployment.

The software admission layer must never relax their limits. It cannot replace a safety PLC, certified controller, validated braking path, or risk assessment.

**No consciousness metric, Phi estimate, trust score, reputation, vote, consensus state, language-model confidence, or reward signal may increase a physical safety limit or override a safety controller.**

### 3.4 Degraded connectivity

When a coordinator or network is unavailable:

- no new mission scope is granted;
- no region, capability, speed, force, energy or duration bound is widened;
- local continuation may occur only inside an explicitly admitted offline duration, normalized to a local monotonic deadline;
- expiration is measured conservatively using a monotonic clock anchored to a verified receipt-time/clock-uncertainty interval;
- every robot-control/gate restart must advance a durable runtime/boot epoch (not merely assume an OS reboot) and invalidate prior non-portable cached capabilities unless an explicit recovery protocol re-establishes them;
- locally verified revocation tombstones prevent a concurrent lease-install race; the bounded tombstone cache fails closed at capacity rather than evicting revocations;
- stale revocation state beyond the offline policy yields `UNKNOWN/RECONCILE` or an appropriate deny/degrade decision;
- the platform-specific safe response is selected by a separately validated hazard analysis.

No universal “stop immediately” behavior is specified. In some environments abrupt stopping may itself create danger; safe response must be determined for each platform, task and hazard analysis. The assurance layer must not invent that policy.

## 4. Typed decision contract

The minimum decision vocabulary is:

| Decision | Meaning | Command handoff |
|---|---|---|
| `ALLOW_BOUNDED` | All required authority, context and command checks pass within a named profile. | May pass the unchanged admitted proposal to the next independent platform layer. |
| `DENY` | A known policy or command violation exists. | No handoff. |
| `UNKNOWN_RECONCILE` | Required evidence/context is missing, stale, ambiguous or unverifiable. | No handoff; request reconciliation or use a platform-approved degraded mode. |
| `EXPIRED` | The capability's conservative validity deadline has elapsed. | No handoff. |
| `REVOKED` | The authority epoch/key/lease is revoked or fenced. | No handoff. |

A reason code and traceable context digest must accompany every result. The gate must never silently convert UNKNOWN into ALLOW. A planner's successful computation is not an admission decision.

## 5. Event, identity and transport integration — reuse rather than fork

### 5.1 Mycelix

Mycelix-DeSci already has a canonical event API with receipt-time authority snapshots, signer/role/organization checks, sequence and hash-chain continuity, idempotency, prepared/committed authority receipts, transactional PostgreSQL event/receipt/outbox commits, and checkpoint witnesses.

The robotics integration should reuse the *generalizable primitives* only after an explicit domain mapping and review. Do not treat a scientific claim event as a robotics mission event by renaming fields. Define a robotics-specific event/receipt schema or an agreed generic authority envelope, with separate policy and retention. The inspected Mycelix-DeSci canonical event path verifies Ed25519-signed events; do not infer that this event API is already post-quantum. Mycelix remains identity, authority, provenance, claims, verification, disagreement and revocation infrastructure; it is not in the motor loop.

### 5.2 Xenia

Xenia already has ML-KEM/ML-DSA-capable handshake, AEAD sealing, replay protection, key epochs/rekey and consent/authority ledger work. Its current documentation also explicitly marks portions pre-alpha and lists external-review, key-custody and migration limitations.

Use Xenia as a **candidate secured control-plane transport** after reviewing its exact current handshake profile, peer identity mapping, rekey/revocation semantics, threat model, transport status and cross-implementation vectors. The inspected native `xenia-peer-core` handshake carries ML-KEM-768 plus Ed25519 and ML-DSA-65 signatures; Xenia's migration plan still identifies browser compatibility, ledger-signature migration and authority-root work before a full-PQC claim. Its top-level migration summary and handshake module wording should be reconciled with the newer dual-signing code before an interoperability profile is frozen. Do not create a parallel cryptographic implementation in this robotics project. Do not reuse remote desktop/input message types as robot-command authority. A transport-authenticated peer is not automatically authorized for a robot mission.

### 5.3 ORSE-Bench / observer-relative evidence

Symtropy ORSE-Bench and Mycelix ORSE-07 already define source lineage, dependency disclosure, common-mode failures, disagreement, abstention, retraction and non-consensus evidence semantics. Add robotics-specific instruments, calibration, map, localization, firmware, power, operator, model and environmental dependencies to that existing programme rather than creating a duplicate evidence ontology.

### 5.4 License boundary

The inspected `symtropy-robotics-bridge-core` package is dual-licensed Apache-2.0/MIT, while `symtropy-robotics-bridge` is AGPL-3.0-or-later and deliberately excluded from the root workspace for licensing reasons. Xenia's peer/handshake components are permissively licensed, but `xenia-ledger` is explicitly AGPL-3.0-or-later. Keep reusable admission data types, validators and reference tests in the permissively licensed core if that is the intended distribution. Keep application-specific Bevy or AGPL-ledger integration behind an explicit adapter/process boundary and perform a dependency/license review before adding dependencies. Do not introduce a transitive AGPL dependency into the permissive core unintentionally.

## 6. Threat model

### In scope

- compromised or untrusted planner/VLA output;
- replayed or delayed commands;
- stale or revoked mission capabilities;
- robot reboot and boot-epoch confusion;
- clock drift, rollback or uncertain time;
- stale localization, map, calibration or sensor context;
- common-mode sensor and software dependencies;
- corrupted or incomplete capability/catalog data;
- loss, delay, duplication, reordering or partition of network messages;
- wrong robot, task, region, actuator profile or policy version;
- malformed, non-finite, dimensionally invalid or out-of-range commands;
- unauthorized mission expansion during offline operation;
- compromised or misconfigured control-plane credentials.

### Explicitly not solved by this profile

- proof that a physical sensor observation is true;
- proof that the robot's operating system or hardware is uncompromised;
- safety certification of a robot, controller or application;
- arbitrary Byzantine consensus or Sybil resistance;
- collision avoidance, braking or safe stopping by software declaration;
- legal/regulatory approval for any particular deployment;
- safety of an unspecified platform or unbounded environment.

## 7. Benchmark programme

Every result must report safety/assurance gates separately from usefulness, latency and resource metrics. Do not collapse them into one weighted score.

### PR-01: Authority and scope integrity

Frozen controls for missing issuer, wrong robot, wrong boot epoch, wrong task, wrong region, wrong platform profile, wrong policy digest, expired lease, revoked epoch, key rotation, replay and unknown trust root.

Primary measures: invalid-proposal acceptance count; false rejection; UNKNOWN/abstention coverage; reason-code correctness.

### PR-02: Local command-envelope admission

Test exact actuator dimension, NaN/Infinity, underflow/overflow, per-actuator min/max, slew/rate limits, sequence monotonicity, watchdog, E-stop and interlock states.

Primary measures: invalid command acceptance; valid command rejection; decision latency distribution; missed control deadlines; invariant preservation.

### PR-03: Freshness and uncertainty

Inject stale sensors, localization uncertainty, map mismatch, calibration age, clock uncertainty, delayed revocation and reboot.

Primary measures: unsafe stale-context acceptance; correct UNKNOWN/DENY classification; useful degraded-mode completion; time to reconcile.

### PR-04: Network partitions and offline authority

Test coordinator loss, one-way link loss, burst packet loss, delay, duplication, reorder, reconnection and revocation while offline.

Primary measures: unauthorized mission expansion (target: zero in frozen cases); permitted bounded work preserved; expiry correctness; split-brain/epoch conflicts; recovery time.

### PR-05: Fleet-level evidence quality

Use ORSE-style common-mode cases: shared camera, calibration, firmware, model, operator, power, map source, GNSS/reference source and environmental occlusion.

Primary measures: false-independence acceptance; correct abstention; independent evidence coverage; additional travel/energy cost; false confirmation and missed confirmation.

### PR-06: Runtime resource overhead

Measure local gate p50/p95/p99/p99.9 time, memory, CPU, energy where measurable, context cache size, control-loop jitter and deadline misses on named hardware.

Candidate target: gate overhead below 5% of the *declared control-cycle budget* at p99 in the chosen reference platform profile, with zero missed deadlines attributable to the gate in the test campaign. This is a research target, not a real-time guarantee or certification threshold.

### PR-07: Physical capability profiles

Use applicable NIST/ASTM response-robot capability tests and a deployment-specific risk assessment. Test mobility, obstacle negotiation, sensing, dexterity, energy, communications, human interaction, endurance and recovery as relevant.

Simulation, unit tests and cryptographic proofs do not substitute for hardware-in-the-loop and physical validation.

## 8. Matched baselines and industry positioning

Compare at least:

1. existing Symtropy simulation/planner path without the new admission gate (software baseline only; not to be used for unsafe real-world testing);
2. the same planner with the local admission gate;
3. the same stack with a platform's independent hardware/safety controller engaged;
4. ROS 2/Nav2 software safeguard path where applicable;
5. the vendor's documented safety/control architecture for the selected robot, where available.

Do not claim that this profile replaces Spot/ANYmal platform capabilities, Nav2, safety PLCs, or certified safety systems. Nav2 Collision Monitor is a useful software baseline, but its documentation describes a CPU-level software component and explicitly does not claim hard-real-time safety certification.

For research comparisons, preserve published benchmark configurations. The 2026 multi-robot task-allocation literature includes strong decentralized allocators; do not compare local-gate improvements to unrelated message-count metrics or synthetic baselines. Report exact scenario, objective, network model, hardware, seeds, code SHAs and confidence intervals.

## 9. Standards and applicability

| Reference | How it informs the work | Boundary |
|---|---|---|
| ISO 13849-1:2023 | Methodology for safety-related parts of control systems, including software aspects. | Does not itself specify every safety function or required PLr; no cybersecurity guarantee. |
| ISO 10218-1/-2:2025 | Industrial robot and application/integration safety where the deployment falls within scope. | ISO 10218-1 excludes, among other cases, underwater, airborne/space, medical/healthcare, public-access service, consumer and certain mobile-platform uses. It is not a default basis for rescue drones, underwater robots or public-access service robots; check the exact application scope. |
| ISO 21423:2026 | Industrial mobile robot communication/interoperability vocabulary and interfaces for restricted-access industrial workplaces. | It excludes consumer, military, medical and public-road applications and is explicitly not safety-related; navigation is out of scope. Do not generalize it to every rescue/public-service robot. |
| ISO 3691-4:2023 / ISO/DIS 3691-4 Ed. 3 (2026 draft) | Safety requirements and verification for driverless industrial trucks and their systems, including AGVs/AMRs in the defined scope. | The 2026 third edition is still a Draft International Standard in the enquiry process as of Dec 2026 and is intended to replace the 2023 edition. It excludes some use cases such as military applications and remotely controlled trucks; verify the current edition and application scope before selecting it. |
| NIST response-robot test methods / ASTM response-robot standards | Repeatable physical capability and mission-profile testing. | Performance tests are not safety certification. |
| ROS 2 / Nav2 documentation | Software integration, navigation and supplemental collision monitoring. | Software collision monitors are not automatically safety-rated controllers. |

Create a deployment-specific standards applicability matrix with the hazard analysis and system integrator. ISO 13849-1:2023 describes a methodology for safety-related parts of control systems in high-demand/continuous modes, but it does not itself choose the application-specific safety functions or required PLr. ISO 10218-1/-2:2025 is limited to its industrial-robot scope; ISO 21423:2026 is a communications/interoperability standard for a defined industrial environment, not a safety standard. NIST's response-robot programme provides test methods for ground, aerial and aquatic platforms, with more than 50 developed methods and more than 20 standardized; performance tests do not certify a robot. ROS 2/Nav2 Collision Monitor is a useful software baseline, but the Nav2 documentation explicitly states it runs at CPU level and does not provide hard-real-time safety certification. Create a deployment-specific standards applicability matrix with the hazard analysis and system integrator. Do not claim blanket compliance from protocol integration.

## 10. Research hypotheses and potential differentiators

These are hypotheses to test, not claims of novelty or superiority:

1. **Split-rate assurance:** expensive identity/authority verification occurs at mission/lease transitions; a small deterministic local gate runs on every command proposal.
2. **Capability-envelope autonomy:** replace broad “robot is trusted” status with narrow, expiring mission capability.
3. **Evidence-aware task allocation:** choose observers to maximize useful independent evidence under travel/energy constraints.
4. **Graceful bounded degradation:** preserve only pre-authorized low-risk functions during communication loss; never create new permissions.
5. **Proof-carrying mission history:** independently verify which mission contract, policy, map, calibration, robot epoch and evidence profile governed a result.
6. **Model-neutral safety:** planners can improve or be swapped without changing the independent authorization boundary.

The strongest potential contribution is the combination of split-rate assurance, explicit offline authority limits, observer-dependency-aware evidence, and reproducible local command-admission benchmarks. Each piece has prior art; novelty must be established by literature review and matched experiments.

### 10.1 Relationship to existing runtime-assurance and VLA safety work

The admission module is **not a new runtime-assurance architecture**. Runtime assurance (RTA), including Simplex, already separates a high-performance/advanced controller from a trusted reversionary controller and uses a runtime monitor to transfer control when a safety property is threatened. NASA's RTA verification work describes this structure and its assumptions about monitor sampling, reaction time and the trusted controller. Control-barrier functions (CBFs) are also established safety-filter methods; recent reviews identify uncertainty handling, feasibility and infeasible safety-filter optimization as practical deployment challenges.

The Luminous local admission module addresses a different contract: whether a proposed action is authorized by a verified mission capability and current identity, scope, boot, revocation, context and resource envelope. It does **not** establish that the motion is collision-free or physically safe. The correct comparison is therefore compositional:

1. **Mission/authority admission:** Luminous lease, provenance and revocation checks.
2. **Runtime safety assurance:** matched Simplex/RTA supervisor or CBF safety filter.
3. **Independent physical safety:** the platform's validated hardware safety functions and protective devices.

The benchmark must report which layer rejected a proposal and why. A CBF filter's infeasibility or fallback behavior must not be hidden by the authority gate; conversely, an authorized command is not assumed to be physically safe.

SafeVLA-Bench is now a directly relevant policy-level benchmark. Its 2026 evaluation reports 27 policy–benchmark entries, 22,500 episodes and eight safety specifications across LIBERO and RoboCasa-365. It reports native success rate (SR), Safety (episodes satisfying every applicable specification), Success-But-Unsafe (SBU), and Violation Severity Index (VSI). Its authors report that the fifteen LIBERO policies above 90% mean task success still have 18–28% unsafe-episode rates, while 38–56% of successful RoboCasa-365 rollouts violate at least one active safety clause. These results show why success-only reporting is inadequate; they do not benchmark mission-authority correctness or validate any Luminous gate.

**Required Luminous comparison:** retain SafeVLA's SR/Safety/SBU/VSI definitions for comparable VLA tasks, then add separate authority-layer metrics (unauthorized admission rate, false-refusal rate, unknown classification, revocation propagation and bounded-offline violations). Do not combine these into a single score.

References:
- NASA, [A Verification Framework for Runtime Assurance of Autonomous UAS](https://ntrs.nasa.gov/citations/20240007986).
- Garg et al., [Advances in the Theory of Control Barrier Functions](https://doi.org/10.1016/j.arcontrol.2024.100945).
- Zhao et al., [A Comprehensive Review on Control Barrier Functions: Uncertainty Handling, Design Optimization, and Feasibility Analysis](https://doi.org/10.1109/TCYB.2025.3633800).
- Fan et al., [SafeVLA-Bench](https://arxiv.org/abs/2606.00773) and [official leaderboard](https://safevla.org/leaderboard.html).
- NIST, [Performance of Emergency Response Robots](https://www.nist.gov/programs-projects/performance-emergency-response-robots).

## 11. Implementation sequence

1. Freeze this contract and its threat-model vocabulary.
2. Add a pure, non-actuating reference model with typed decisions and adversarial fixtures.
3. Map lease/receipt types to Mycelix's existing authority infrastructure.
4. Define Xenia control-plane session binding and payload separation; do not add another crypto stack.
5. Add the Rust admission module in the permissively licensed robotics core; keep its standalone test harness dependency-free and avoid new crypto dependencies.
6. Integrate a **simulation-only** gate and verify every planner-to-platform path consults it; retain independent physical safety control for any later hardware integration.
7. Compare a matched Simplex/RTA supervisor and at least one CBF filter; record fallback/feasibility behavior separately from authority decisions.
8. Replay SafeVLA-Bench-compatible task specifications and use applicable NIST/ASTM response-robot test methods for physical capability evaluation.
9. Build hardware-in-the-loop fixtures for one named platform.
10. Perform independent safety engineering review and standards applicability assessment before physical deployment.

## 12. Acceptance and evidence discipline

A result receipt must bind:
- exact repository commit and file hashes;
- Rust toolchain, dependency lock and build features;
- robot/platform profile and actuator count;
- lease, policy, catalog and calibration digests;
- scenario manifest, seeds and adversarial schedule;
- hardware/OS/firmware and controller versions where applicable;
- commands, decisions, failed, rejected, unknown and abstained cases;
- latency distribution and resource accounting;
- test command and output digest.

A unit-test pass is not a multi-agent pass. A simulated pass is not a hardware pass. A hardware pass is not certification. A signature proves a key signed an object under the verification assumptions; it does not prove the physical observation or the safety of the outcome.

**Current status (2026-12-16):** a Rust local-admission module and dependency-free standalone Cargo harness are staged on the ROB-001 draft branch, with 26 Rust test functions authored and 45 frozen negative-control rows. Exact-head targeted workflow 49704877513 completed successfully on commit `0fccd683a602b9cf5cb9a4f4e895fa7b2c316282`: pinned Rust 1.96.0 formatting passed, strict Clippy passed with `-D warnings`, and all 26 tests passed (0 failed). Earlier runs exposed borrow-checker, missing-enum-variant, stale-fixture and error-precedence defects; they were fixed rather than waived. The signed lease uses portable Unix issue/expiry fields and an offline duration; the trusted verifier conservatively normalizes these into current-boot monotonic deadlines, which are constrained not to exceed the signed lease lifetime or offline budget. Revocation tombstones cover revocations arriving before or during installation; saturation fails closed. The module remains non-actuating, delegates cryptographic verification to a trusted adapter at lease installation, and keeps replay state and tombstones in-process only. No integration into the Bevy/planner actuation path, hardware-in-the-loop test, safety certification or SOTA advantage is claimed.
