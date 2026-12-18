# Mobile Lifecycle Assurance Programme v0.1

**Status:** research specification and synthetic data contract. Not a handset design release, certification method, safety approval, statutory conformity assessment, or measured claim.

**Parent:** [MOBILE-LIFECYCLE-001](https://github.com/Luminous-Dynamics/symtropy/issues/8086)

## 1. Objective

Establish a smartphone-specific, reproducible benchmark for serviceability, successful restoration, security-support continuity, compute/thermal performance, owner control, and whole-life resource use.

Initial scope: mainstream smartphones with a conventional slab form factor. Tablets, laptops, wearables, and rugged terminals are later profiles.

The benchmark must compare exact physical SKUs and configurations under matched procedures. It must keep vendor-declared, published, synthetic, simulated, internally measured, and independent-laboratory evidence as distinct classes.

## 2. Governing paradigm shifts

### 2.1 Restorability, not replaceable-part count

A replaceable part is only a potential repair path. A repair outcome requires the exact physical unit to return to a declared functional state, with required security and data-integrity controls restored.

Freeze the expected repair-attempt denominator independently of observed attempts. Include successful, failed, aborted, unavailable-part, abandoned, and incomplete attempts. Never drop a difficult repair from the denominator because the repairer or manufacturer did not complete it.

Report at least:
- functional restoration;
- secure restoration;
- data-integrity restoration;
- boot/attestation restoration;
- identity and credential continuity;
- ingress state;
- return-to-service disposition;
- active labour time, diagnosis time, parts wait, total outage and cost;
- induced damage and 30/90-day recurrence.

These are separate outcomes. A working screen does not prove data integrity. A completed repair does not prove ingress retention.

### 2.2 Service-access fairness

Compare repair access for the device owner, independent repairer, authorised repairer, and manufacturer-only service path. Record required tools, diagnostic access, documentation, skill, account/authorization requirements, software pairing, parts price, lead time, geographic coverage and warranty consequences.

A path that is technically possible but blocked by unavailable parts, inaccessible diagnostics, undisclosed authorization, or unreasonable logistics is not equivalent to a practical service path.

### 2.3 Ingress as a per-unit maintained property

Opening a sealed boundary invalidates the inherited ingress claim for that specific unit until the applicable service and requalification procedure is completed. A service procedure or a technician checkbox is not itself proof that the individual unit retains an IP rating.

Record exact IEC 60529 edition/profile, exposure, depth/pressure, duration, fluid, temperature, orientation, assembly state, sample identity and post-test inspection. IPX8 conditions are specific to the test agreement; do not turn the label into a universal depth/duration promise.

### 2.4 Whole-graph support horizon

A compute-board replacement does not automatically extend secure service life. Build a dependency graph for the exact hardware configuration, including modem/baseband, secure element, boot chain, power-management controller, battery-management controller, Wi-Fi/Bluetooth, GNSS, display/touch, camera ISP and any other security-critical firmware or hardware dependencies.

The support horizon is bounded by the earliest-expiring critical dependency with a credible support commitment. Unknown is not supported. A supplier marketing statement is not a component-level commitment.

### 2.5 Reliability and repairability are distinct

Report failure incidence/exposure, recurrence, time-to-diagnosis, active repair time, parts delay, total outage and secure return-to-service separately. A highly repairable device can still fail frequently; a highly reliable device can still be practically unrepairable.

### 2.6 Useful work and lifecycle impact

For on-device intelligence, report quality-qualified accepted tasks per measured Wh, with failed and abstained tasks retained in the denominator. Also report latency, memory, sustained throughput, thermal state, throttling and measured network egress.

For environmental comparison, use a declared ISO 14040/14044-consistent functional unit and system boundary. Report embodied materials/manufacturing, repairs and replacements, service logistics, use-phase electricity, refurbishment/reuse, and end-of-life separately. Candidate functional unit: 1,000 supported-and-functional device-hours under a named workload profile. Do not claim avoided emissions without a defensible counterfactual.

### 2.7 No scalar score

Keep hard safety/security gates non-compensatory. Use matched-method Pareto comparisons and uncertainty intervals. Do not make a candidate appear superior by averaging away a failed security, safety, privacy or evidence requirement.

## 3. Existing Luminous ownership boundaries

Compose existing work; do not duplicate it.

- Symtropy [SOC-DSE-001 #2706](https://github.com/Luminous-Dynamics/symtropy/issues/2706) owns system-level phone/laptop CPU, GPU, accelerator, memory, power and thermal Pareto analysis. This programme consumes its manifests and results; it does not create a second optimizer.
- Symthaea [SOC-DESIGN-001 #8459](https://github.com/Luminous-Dynamics/symthaea/issues/8459) owns canonical workload/task semantics and compute evidence. Local-AI task identity and quality criteria must be consumed from that owner.
- Mycelix [MOBILITY-COMMONS-002 #3709](https://github.com/Luminous-Dynamics/mycelix/issues/3709) provides relevant configuration, physical-article, substitution and lifecycle-lineage principles. Mobile-device identity semantics must be explicitly reconciled; phone identity is not silently treated as vehicle identity.
- Mycelix [AEROCOMMONS-004 #3669](https://github.com/Luminous-Dynamics/mycelix/issues/3669) requires reuse of the existing Public Evidence/provenance substrate. This programme must not create a second general-purpose evidence ledger or commitment authority.
- Mycelix [MOBILITY-BATTERY-PASSPORT-001 #6062](https://github.com/Luminous-Dynamics/mycelix/issues/6062) owns category/date-specific statutory battery-passport projections. A smartphone battery must not be labelled as requiring the full statutory Battery Passport by default; only applicable portable-battery and product-information requirements should be mapped.
- Symtropy [AERO-SERVICE-LOOP-001 #4056](https://github.com/Luminous-Dynamics/symtropy/issues/4056) contains useful inspect/diagnose/remove/repair/replace/test/return-to-service task decomposition. Its aircraft-specific authority and maintenance model are not imported as a phone standard; adapt only semantics that survive domain review.
- Mycelix [MYC-DIR-FABRIC-001 #6428](https://github.com/Luminous-Dynamics/mycelix/issues/6428) distinguishes people, devices, workloads, services and applications as separate subjects. Person identity, device identity, board attestation and workload identity must remain separate.

## 4. Candidate reference architectures

Freeze exact SKU, configuration, software, parts and revision before comparison. These are research candidates, not product claims.

| ID | Architecture | Main question |
|---|---|---|
| A0 | Sealed conventional slab | What is the actual reliability, support, repair and total-cost baseline? |
| A1 | Serviceable rear cover and replaceable battery | Does a familiar serviceable design improve secure restoration without unacceptable mass, cost or ingress penalties? |
| A2 | Localized battery hatch with separately protected electronics core | Can the highest-frequency owner repair be isolated from the primary electronics sealing boundary? |
| A3 | Serviceable complete mainboard with retained chassis/display | Does board-level replacement materially improve useful device-years and security support? |
| A4 | Successor compute/radio board with explicit cross-generation interface | Can a new platform extend service without hidden modem, RF, thermal, antenna, carrier, SAR, EMC, boot-chain or waterproofing incompatibility? |

A4 is a stretch study. Do not assume a successor board is compatible merely because its connector or nominal dimensions match.

## 5. Benchmark tracks

### MLR-01 — serviceability-path completeness
For every frozen failure-class × repair-actor stratum, pre-register expected attempts independently of observed repair rows. Record parts, tools, diagnostics, documentation, skill, authorization, cost, lead time, failure/abort, induced damage and outcome.

### MLR-02 — functional and secure restoration
Separate functional, data-integrity, boot/attestation, identity/credential, firmware-support and ingress outcomes. Freeze a component-specific post-repair obligation matrix before testing.

### MLR-03 — post-service ingress and environmental integrity
Test fully assembled physical units under declared exposure and method. Report pre-service and post-service data separately. Only a competent independent laboratory can support an external IP rating claim.

### MLR-04 — component and firmware support graph
Capture exact component IDs/revisions, firmware identity, supplier and upstream/OEM roles, update channels, vulnerability handling, support start/end, evidence and dependencies. Report minimum support horizon and unresolved critical dependencies.

### MLR-05 — compute, thermal and local-AI efficiency
Consume SOC-DSE-001 and Symthaea workload manifests. Measure accepted quality, joules/task, throughput, p50/p95 latency, memory, sustained throughput, thermal state, throttling and network egress. Include failed/abstained tasks. Do not compare dissimilar workloads or peak TOPS alone.

### MLR-06 — battery metrology and endurance
Preserve rated, typical and measured capacity as distinct fields; record voltage and Wh, temperature, cycle definition, discharge rate, end point, instrument and calibration. Compare only identical methods. Battery safety and endurance are separate claims.

### MLR-07 — repair economics and parts access
Report repair cost, parts availability, p50/p90/p95 lead time, service-region coverage, repairer class, tool/diagnostic cost, downtime, induced damage and whole-life ownership burden.

### MLR-08 — environmental lifecycle
Use explicit functional unit, lifecycle boundary, allocation and sensitivity assumptions. Report materials/manufacturing, repair parts, logistics, use electricity, refurbishment/reuse and end-of-life separately.

### MLR-09 — independent reproducibility
Require exact sample/SKU, lot, firmware, method, calibration, raw-evidence references and independent analysis. Preserve evidence maturity class. A second run by the same lab or a related organization is not automatically independent.

## 6. Initial target hypotheses

These are research hypotheses, not achieved specifications or universal statutory thresholds.

- Battery endurance: 1,800 cycles to at least 80% rated capacity; 2,000-cycle stretch under a named matched method. This is deliberately above the OnePlus Nord 6 EPREL reference of 1,600 cycles and Fairphone FP5's 1,300 cycles; it remains a hypothesis until exact method and physical samples are matched.
- Repeated drops: 300 minimum; 360 stretch under the exact applicable method.
- Ingress: IP68 only if the selected enclosure and post-service procedure are independently qualified.
- Repairability: target the maximum EU Class A index of 5.00/5 under the applicable method; separately report owner/independent/authorized repair access and actual secure restorability. OnePlus Nord 6 currently records 5.00/5 in EPREL.
- Owner battery replacement: p90 ≤ 180 seconds; 90-second stretch, measured from a defined start and end state.
- Critical firmware inventory: 100% of a frozen critical-component list identified and support-evidenced. Unknown is a coverage failure.
- Secure restoration: zero false-return-to-service dispositions in the frozen adversarial corpus. Physical false-accept claims require a justified independent sample plan.
- Local-only AI: zero undeclared egress in a frozen capture suite across declared interfaces/radios; quality and energy measured together.
- Ten-year security strategy only where every critical dependency has a credible component-complete commitment. Twelve-year useful life is conditional on successor-board and spare-parts qualification.

## 7. Statistical and evidence requirements

- Five units may support exploratory engineering only; they do not establish low field-failure probability.
- Freeze the sample plan, independent unit/lot definition, exclusions, acceptance criteria and analysis before unblinding.
- Repeated cycles on one device are not independent device trials.
- Retain censored, failed, aborted, unavailable and missing outcomes.
- Report distributions and uncertainty, not best-case examples alone.
- Use simultaneous uncertainty control or an explicitly justified multiplicity plan for multi-endpoint superiority claims.
- Do not use synthetic data as physical measurement.
- A hash binds bytes; it does not prove a measurement is correct.
- A valid schema or Holochain entry does not establish physical truth or certification.
- No aggregate score may compensate for a failed hard gate.

## 8. Regulatory and external reference anchors

- EU smartphone ecodesign Regulation (EU) 2023/1670: https://eur-lex.europa.eu/eli/reg/2023/1670/2025-06-20/eng
- EU smartphone energy-label Regulation (EU) 2023/1669: https://eur-lex.europa.eu/eli/reg_del/2023/1669/oj
- NIST SP 800-88 Rev. 2, media sanitization: https://csrc.nist.gov/pubs/sp/800/88/r2/final
- GrapheneOS device support and OEM firmware dependency: https://grapheneos.org/faq
- Uptane Standard: https://uptane.org/docs/standard/uptane-standard
- IETF SUIT architecture and manifest information: https://www.rfc-editor.org/rfc/rfc9019 and https://www.rfc-editor.org/rfc/rfc9124
- ISO 14040 / ISO 14044 lifecycle assessment principles and requirements.
- IEC 60529 ingress protection; exact test conditions must be declared.
- IEC 62133-2 portable sealed secondary lithium battery safety, where applicable.

## 9. Claim ceiling

This is a research and benchmark specification. It is not a production handset design, physical test result, IP rating, battery-safety qualification, security certification, statutory conformity assessment, supplier commitment, legal Battery Passport, or proof that Luminous outperforms a commercial device. No implementation or device claim is qualified until its exact evidence, method, sample, uncertainty and authority requirements are satisfied.
