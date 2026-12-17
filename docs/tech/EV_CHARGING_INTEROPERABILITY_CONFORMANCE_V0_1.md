# EV charging interoperability conformance contract v0.1

**Status:** research/test-design contract; not an implementation or conformance claim  
**Date:** 28 November 2026  
**Tracking:** #7962; general EV benchmark #2164; depot optimization #2139; vehicle mission #7941  
**Normative references:** ISO 15118-20:2022 and ISO 15118-20:2022/Amd 1:2026

## 1. Purpose and boundary

This contract defines how Luminous should investigate and test charging-protocol interoperability for the commercial EV family. It deliberately separates:

1. protocol negotiation and message conformance;
2. identity, authorization, certificate and security behavior;
3. EVCC/SECC implementation interoperability;
4. electrical power transfer and energy metrology;
5. grid/DER interconnection and export authorization;
6. vehicle homologation and public-road approval.

Passing one layer does not imply passing another.

ISO published ISO 15118-20:2022/Amd 1:2026 in July 2026. The amendment title identifies AC DER service, MCS service and an improved security concept. The amendment applies to ISO 15118-20:2022; the base standard and amendment must be read together. Catalogue abstracts are not sufficient for clause-level interpretation.

Official source records:
- https://www.iso.org/standard/77845.html
- https://www.iso.org/standard/87920.html

The standards are copyrighted normative documents. This contract does not reproduce their text. A qualified reviewer must use legitimately obtained copies and record exact clause references and interpretation.

## 2. Applicability matrix

Do not assume all services apply to all vehicle classes.

| Service / capability | LC-02 N1 van | LC-03 N1 bakkie | MC-07.5 / MC-12 | Depot/site | Status |
|---|---|---|---|---|---|
| ISO 15118-20 base protocol profile | To assess | To assess | To assess | EVSE counterpart | Unresolved |
| AC DER service | Optional study | Optional study | Optional study | Primary site/DER investigation | Unresolved |
| MCS service | Not assumed | Not assumed | Future heavy-commercial lane | MCS EVSE lane | Unresolved |
| Improved security concept | Applicable profile to assess | Applicable profile to assess | Applicable profile to assess | EVSE/security counterpart | Unresolved |

Each cell must become one of: APPLICABLE, NOT_APPLICABLE_WITH_RATIONALE, BLOCKED_ON_NORMATIVE_REVIEW, or NOT_ASSESSED. Never infer applicability from a product label, connector, voltage class or vehicle category alone.

## 3. Roles and evidence objects

Keep the following identities separate:

- Vehicle and exact variant identity.
- EVCC hardware, firmware and protocol implementation revision.
- EVSE identity, SECC hardware, firmware and protocol implementation revision.
- Trust anchors, certificate chain, authorization backend and credential lifecycle revision.
- Site topology, grid connection, DER resources, protection and export permissions.
- Test harness, simulator/HIL fixture and test-vector corpus revision.
- Meter identity, calibration evidence, measurement plane and uncertainty.

Every run must bind the complete configuration with a canonical manifest and digest. A digest establishes byte identity, not authenticity, calibration validity or physical truth.

Minimum test receipt fields:

- run ID, test case ID and test-vector version;
- exact endpoint and site configuration identities;
- base standard and amendment revision plus clause applicability record;
- initial state, negotiated service/capabilities and session outcome;
- timestamps, timeout/retry behavior and event sequence;
- authorization/security disposition and reason codes;
- requested, negotiated and measured power/energy as separate fields;
- named meter planes, instrument IDs, calibration references and uncertainty;
- raw artifact digests, evaluator revision and canonical report digest;
- status: PASS, FAIL, BLOCKED, NOT_RUN or INDETERMINATE;
- claim ceiling and unresolved limitations.

## 4. Test corpus

### 4.1 Positive controls

- Valid EVCC and SECC negotiate a mutually supported profile.
- Supported service is negotiated with all required parameters represented.
- Session ends normally and both endpoints produce consistent session records.
- Communication interruption is handled according to the applicable normative behavior.
- A DER-related scenario is evaluated only after its service applicability and site authorization have been reviewed.
- MCS test vectors are kept in a separate heavy-commercial lane and are not used as evidence for LC-02.

### 4.2 Negative and adversarial controls

- Unsupported service or capability is requested.
- EVCC/SECC protocol revision or capability mismatch.
- Unknown, malformed or duplicated fields.
- Stale, invalid, revoked or untrusted credential.
- Certificate-chain, identity or authorization mismatch.
- Replay, downgrade, tampering or message-order violation.
- Timeout, dropped message, duplicate response or interrupted session.
- Endpoint reboot or firmware/configuration change mid-session.
- Session state is ambiguous after communication loss.
- Requested power exceeds negotiated or separately qualified envelope.
- Site import/export authorization is absent or inconsistent.
- Meter data is missing, stale, misaligned or uses an incompatible measurement plane.
- Simulator output is presented as physical test evidence.
- A successful protocol handshake is incorrectly promoted to delivered-energy, grid-compliance or vehicle-safety evidence.

All negative controls must have explicit expected dispositions and reason codes before candidate evaluation. Unknown outcomes remain INDETERMINATE and do not authorize a subsequent state-changing action until reconciled.

## 5. Staged verification

| Stage | Activity | Permitted claim |
|---|---|---|
| S0 | Normative clause/applicability review | Documented interpretation only |
| S1 | Offline frozen test vectors and schema validation | Evaluator behavior on authored vectors |
| S2 | Independent simulator implementations | Simulator interoperability within stated model |
| S3 | Low-voltage HIL/emulator | Exact emulator configuration behavior |
| S4 | Accredited/qualified lab test with approved equipment | Exact tested configuration and scope |
| S5 | Vehicle/depot integration under required approvals | Exact integrated configuration and test conditions |

No stage is automatic promotion to the next. A software evaluator does not command contactors, authorize grid export, bypass EVSE protection or provide road-use authority. Hardware-local protection and qualified human/site authority remain independent.

## 6. Benchmark metrics

Report these independently:

### Protocol and session
- supported-case completion rate;
- failure detection and correct rejection rate;
- negotiation latency distribution;
- interrupted-session recovery and indeterminate-state frequency;
- compatibility by exact EVCC/SECC pair and firmware revision.

### Security
- correct rejection of invalid/revoked/untrusted credentials;
- downgrade/replay/tamper negative-control detection;
- credential rotation and trust-store change behavior;
- fail-closed behavior under missing security evidence.

### Energy and power
- requested versus negotiated versus delivered power;
- session duration and energy at each named meter plane;
- conversion loss and site-side energy balance residual;
- instrument uncertainty and time-alignment error.

### Operational integration
- successful departure readiness under declared charging window;
- service shortfall and missed mission impact;
- grid import/export envelope and DER constraints;
- recovery after EVSE, communication or site outage.

Never combine protocol success, energy efficiency, safety or service performance into one weighted score. Report the Pareto frontier and every hard-gate violation.

## 7. Initial software acceptance targets

- 100% of applicability rows have a justified disposition or remain visibly unresolved.
- 100% of accepted results bind exact endpoint, firmware, trust and test-vector identities.
- 100/100 deterministic input-order transformations reproduce the canonical report.
- Zero false acceptance in the frozen negative-control corpus.
- Zero promotion of protocol-only evidence into electrical safety, grid approval, homologation or physical delivered-energy claims.
- Every test has an expected result, evidence class and claim ceiling.
- NOT_RUN, BLOCKED, FAIL and INDETERMINATE remain distinct; queued or skipped workflows are not passes.

These are software-contract targets, not achieved test results or standard requirements.

## 8. Reuse and ownership

- #7962 owns amendment-specific charging protocol applicability and conformance.
- #2164 owns the general EV comparison methodology, evidence classes and robustness harness.
- #2139 owns depot scheduling, grid capacity, storage and service resilience.
- #7941 / #7950 own cargo mission outcomes and vehicle-level mission evidence.
- #7946 owns body-converter electrical/data interfaces and as-built identity.
- #7889 owns vehicle-family architecture and class-specific product applicability.

Do not create another generic benchmark harness, fleet optimizer, battery model or provenance system.

## 9. Open questions blocking normative implementation

1. Obtain the full base standard and amendment through authorized access.
2. Record exact clause-level changes and implementation options with qualified review.
3. Determine which service profiles are relevant to each exact Luminous vehicle and site.
4. Identify candidate EVCC/SECC stacks and their conformance evidence.
5. Establish lab/HIL equipment, certification scope, security test capability and budget.
6. Confirm South African grid-interconnection, export and electrical installation requirements independently of ISO 15118 protocol conformance.

## 10. Claim ceiling

This document is a research and test-design contract. It does not establish that a Luminous vehicle, EVCC, EVSE, charger, DER system or MCS implementation conforms to ISO 15118-20 or its amendment. No bidirectional power operation, grid export, energization, homologation or public-road deployment is authorized by this document. Clause-level requirements remain blocked until the normative text and applicability are reviewed.
