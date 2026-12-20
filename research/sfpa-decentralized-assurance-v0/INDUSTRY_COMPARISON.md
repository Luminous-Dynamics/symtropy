# Industry Anti-Cheat Comparison — Publicly Documented Boundaries

**Scope:** Publicly documented product architecture only. This document does not claim access to proprietary implementation details, detection rates, internal false-positive rates, or vendor threat models beyond what each source states.

## 1. Executive distinction

Commercial anti-cheat suites primarily address the **player endpoint and game-service enforcement boundary**. FAS primarily addresses the **distributed game-state authority and evidence boundary**.

Those functions overlap, but they are not substitutes:

- Endpoint controls can detect or constrain local tampering, privileged cheats and unauthorized drivers.
- Server-side game logic can validate whether an action or state transition is plausible and authorized.
- FAS adds independent multi-operator validation and quorum-certified game-state finality.
- Information minimization reduces the private information a player endpoint can steal in the first place.
- Independent evidence and appeals reduce dependence on a single vendor's opaque detection decision.

FAS should integrate optional endpoint integrity evidence without making every player's device or a single commercial provider the root of game-state truth.

## 2. Public product comparison

| System | Publicly documented mechanisms | Primary assurance boundary | What FAS should learn / not assume |
|---|---|---|---|
| Riot Vanguard | User-mode client, kernel-mode driver and platform service. Riot states the driver validates memory/system state and protects the client from tampering; it starts at system boot. Riot's 2026 support page says Vanguard includes a client active while games are active and a kernel-mode driver. Riot also describes a Runtime Driver Attestation Report that measures on-demand drivers into the TPM. | Endpoint integrity, driver/system-state observation, and platform-controlled game admission/enforcement. | Strong endpoint telemetry is valuable against local cheats. It does not itself provide decentralized validator quorum, confidential verification of hidden state, or independent multi-operator finality. Treat attestation as scoped evidence, not proof that every game action was legitimate. |
| Valve Anti-Cheat (VAC) | Valve describes VAC as an automated system detecting identifiable cheats installed on a user's computer, using cheat signatures. Valve states that detected cheat software on a VAC-secured server can result in a game ban; server admins cannot themselves VAC-ban players. | Local cheat identification plus platform-owned sanction/enforcement. | Detection-signature systems are a useful operational baseline, but the public description does not define a distributed game-state verification protocol or a publicly reproducible adjudication proof. FAS should preserve evidence and an appeal path instead of treating a private detection result as a state-transition certificate. |
| FACEIT Anti-Cheat | FACEIT publicly describes three components: an app required during protected play, a kernel-mode driver loaded at PC boot, and a server-side SDK that confirms the anti-cheat is running during a match. | Endpoint trust/monitoring tied to a protected match service. | The client/server handshake is a useful admission/evidence signal. It does not show that the server's game-state authority is decentralized or that hidden state remains confidential from all operators. |
| Easy Anti-Cheat (EAC) | Epic describes EAC as a layered, evolving service with tiered offerings. The public services page advertises game-specific detection, developer cheater reports, investigation workflows and developer-controlled sanctions through its portal/API. | Vendor-operated detection and developer-integrated enforcement, with service tiers. | Behavioural and analyst review can be combined with FAS receipts, but a vendor model or report must not be elevated into unilateral game-state authority. Public service descriptions are not evidence of internal kernel design, algorithmic accuracy or false-positive performance. |
| Tirith (ACM CCS 2026) | Research architecture runs games inside Protected Virtual Machines and uses a virtualization monitor trusted by both player and game developer to monitor external behavior, aiming to avoid an untrusted ring-0 anti-cheat driver. The authors report near-native rendering/performance for their measured Linux workloads, while identifying VM stack security/performance challenges. | Client endpoint isolation and privacy-conscious observation. | A promising optional endpoint profile. It does not solve FAS quorum finality, multi-operator independence, cross-shard atomicity or validator confidentiality. Its workload results must not be compared directly with match settlement latency. |

## 3. Threat coverage matrix

Legend:
- **Direct:** the public design explicitly addresses the area.
- **Partial / complementary:** contributes signals or controls but does not establish the full property.
- **Not established:** the public material reviewed does not establish the property. This does not mean the product has no undisclosed capability.

| Threat / property | Vanguard | VAC | FACEIT | EAC public service description | Tirith | FAS target |
|---|---|---|---|---|---|---|
| Local process/memory tampering | Direct | Direct via cheat signatures (documented at high level) | Direct / complementary | Game-specific detection | Direct through pVM isolation for its evaluated threat set | Supplement with endpoint evidence; do not rely on it as the final authority |
| Kernel/driver abuse | Direct via kernel driver and driver/boot checks | Not established by cited public FAQ | Kernel driver and boot-loaded app | Not established by cited service page | Directly addresses host-admin and external-driver observation through pVM/monitor design | Optional endpoint evidence; protocol safety must survive an untrusted client |
| Automated/behavioral cheating | Partial / product detections | Signature-based description; behavioral extent not established | Product's public article does not quantify coverage | Game-specific detection and analyst workflows | Not the primary stated contribution | Calibrated, abstaining evidence with independent corroboration |
| Hidden game-state disclosure | Not established by cited public product summaries | Not established by cited public FAQ | Not established by cited public article | Not established by cited service page | Endpoint isolation can protect guest state within its assumptions, but does not establish distributed hidden-state confidentiality | Information minimization, cumulative query budget, recipient projection, compartmentalization/MPC/ZK where justified |
| Invalid game-state transition | Platform/game-side validation may complement it; no public distributed transition proof described | Not established by cited public FAQ | Server SDK handshake is not a game-state proof | Developer-side detection/sanctions, not a public state-machine proof | Not the primary contribution | Deterministic transition verification and independently checked certificate |
| No unilateral operator authority | Not established | Platform-owned sanctioning | FACEIT service boundary | Vendor/developer enforcement | Not the primary contribution | Distinct validators, f-fault safety, no proposer or operator unilateral finality |
| Cross-operator Byzantine finality | Not established by cited public descriptions | Not established | Not established | Not established | Not established | FAS BFT quorum, membership/epoch binding and independent verification |
| Independently reproducible sanction evidence | Public descriptions do not expose full reproducible proof | Valve states detailed detection records exist but does not disclose detected cheat signatures | Not established in cited article | Developer portal/report workflow documented; public reproducibility not established | Attestation/VM evidence is a different assurance object | Evidence receipt, replay artifacts, calibrated decision trail, appeal and independent verifier |

This matrix is intentionally conservative. “Not established” means the public source reviewed does not substantiate the property; it is not a claim that a vendor lacks private capabilities.

## 4. What a FAS product should combine

FAS should not try to rebuild every kernel anti-cheat feature. A better architecture is layered:

1. **Protocol prevention:** clients only receive the state they are entitled to know; intent is not authoritative state; competitive mutations are bound to transition proofs and certificates.
2. **Distributed finality:** independent validator operators verify the same canonical transition and provide distinct quorum signatures. Shared build/key/operator domains remain in the threat model.
3. **Endpoint evidence adapter:** optionally ingest measured boot, driver attestation, protected-VM status, client integrity and trusted input signals. Each claim includes source, freshness, attestation chain, platform limits and confidence. Unknown or unavailable evidence should be classified, not silently treated as clean.
4. **Behavioural corroboration:** features and model versions are bound to the match/evidence record. Models may abstain and request human review; they do not unilaterally ban or alter certified state.
5. **Independent adjudication:** immutable receipts, privacy-scoped replay, external verifier, contestability and appeal. Do not publish secrets or personal device data to a public DHT.

A platform attestation can say something about a platform measurement. It cannot prove that a player did not receive a teammate's wallhack stream, collude with an observer, exploit game design, or manipulate an unmeasured sensor. A certified transition can prove the validators accepted a specified state change under a ruleset; it cannot prove a human legitimately produced the input. Keep these claims separate.

## 5. Matched evaluation programme

Do not benchmark FAS against vendors using unrelated numbers. Run the same game trace, map, ruleset, hardware class, attack scripts, network conditions and base rates through a common evaluation harness.

### A. Endpoint profiles
- Unprotected client.
- Conventional user-mode client monitor.
- Kernel-driver profile (where licensed and ethically testable).
- TPM/measured-boot/runtime-driver-attestation profile.
- Tirith-like protected-VM profile, separately measured.

Report attack coverage by class, detection delay, frame-time overhead, CPU/RAM, boot/startup impact, crashes, false blocks, privacy surface, supported hardware/OS coverage and recovery behavior.

### B. Protocol profiles
- Centralized authoritative baseline.
- Current Symtropy lockstep baseline.
- FAS plaintext replication plus recipient projections.
- FAS compartmentalized-state profile.
- FAS MPC/ZK transition profile for the same hidden-state action.

Measure invalid transitions accepted, conflicting certificates, hidden-state exposure, cumulative query leakage, quorum availability, correlated-domain capture, p50/p95/p99 checkpoint finality and cost per certified action.

### C. Adjudication profiles
- Detector-only threshold.
- Detector plus analyst/telemetry corroboration.
- FAS receipt plus independently replayable evidence.
- FAS receipt plus behavioural review and appeal.

Report false-positive confidence bounds at realistic base rates, subgroup FPR/precision, calibration drift, abstention rate, time-to-review, appeal overturn rate and proportion of decisions independently reproducible.

### D. Non-compensatory gates
A candidate fails regardless of speed if it:
- accepts an invalid transition;
- certifies without 2f+1 distinct authorized validators;
- leaks unauthorized hidden fields;
- silently resets cumulative visibility budgets during handover;
- treats missing dependencies as accepted evidence;
- permits a model-only irreversible ban;
- cannot reproduce its claimed cryptographic certificate with the independent verifier.

## 6. SOTA positioning

The defensible differentiator is not “more detection” or “stronger anti-cheat.” It is the composition of:
- decentralized multi-operator finality;
- information minimization before endpoint detection;
- cumulative privacy across repeated observations and authority handovers;
- optional endpoint trust evidence without making a single kernel driver/vendor the root of truth;
- cryptographically bound, independently reproducible transitions;
- calibrated behavioural corroboration with abstention and appeal.

No one item makes FAS novel by itself. Peer consensus, hidden-information protocols, protected-VM anti-cheat, BFT state machines and statistical detectors all have prior art. Any SOTA claim must show a matched end-to-end system that improves a clearly defined property without weakening another.

## 7. Primary public sources

- Riot Games Support, [What is Vanguard?](https://support.riotgames.com/en-us/riot/performance/what-is-vanguard) (June 2, 2026): current high-level component summary.
- Riot Games, [A Message About Vanguard From Our Security & Privacy Teams](https://www.riotgames.com/en/news/a-message-about-vanguard-from-our-security-privacy-teams): client/driver/platform architecture and the role of the kernel driver.
- Riot Games, [Vanguard On-Demand](https://www.riotgames.com/en/news/vanguard-on-demand): runtime driver attestation, TPM measurement and the boot-to-game trust continuity problem.
- Valve Steam Support, [Valve Anti-Cheat (VAC) System](https://help.steampowered.com/en/faqs/view/571A-97DA-70E9-FF74): high-level cheat signature detection and platform enforcement boundary.
- FACEIT Support, [What is FACEIT Anti-cheat and how does it work?](https://support.faceit.com/hc/en-us/articles/9394666828188-What-is-FACEIT-Anti-cheat-and-how-does-it-work): app, boot-loaded kernel driver and server-side SDK (article updated October 23, 2025).
- Epic, [Easy Anti-Cheat services](https://www.easy.ac/services): public service tiers, game-specific detection and developer report/sanction workflows.
- Narayanan et al., [Tirith / You Shall Not Pass into Ring-0!](https://www.microsoft.com/en-us/research/publication/you-shall-not-pass-into-ring-0-a-user-privacy-friendly-anti-cheat-architecture-for-personal-computers/), ACM CCS 2026.
- Stanford, [OpenConflict](https://cs.stanford.edu/people/dabo/pubs/abstracts/onlinegames.html): peer-to-peer hidden-information game protocol and original RTS workload result.

## 8. Claim ceiling

This document compares only publicly documented mechanisms. Vendor-internal designs, detection accuracy, false-positive rates, costs, security audits and performance under identical workloads are not public in the sources cited here. No vendor ranking or superiority claim is made. FAS's potential advantage remains a hypothesis until the matched evaluation programme is run.
