# Mountainheart Evidence Model v0.1

## Purpose

Trace claims from site statements and design intent through model results, professional review, construction, commissioning, and measured operation. This is a proposed contract, not a deployed evidence service.

## Core entities

- **Asset:** parcel, building, room, system, component, landscape feature, water feature, or monitoring point.
- **Claim:** bounded statement with subject, predicate, scope, validity period, and acceptance criteria.
- **Evidence record:** source observation, calculation, model run, document, review, test, or measurement.
- **Method:** procedure, standard, instrument, software, version, and limitations.
- **Agent:** responsible person / organization, role, competence, and identity reference.
- **Configuration:** design revision, asset revision, operating state, and dependency set.
- **Decision:** accepted, rejected, deferred, or conditional outcome with rationale and authorizing role.

## Evidence classes

Seller / agent statement; legal / cadastral record; field observation; survey measurement; laboratory result; geotechnical interpretation; simulation / analytical model; professional judgement; statutory approval / licence; construction inspection; commissioning test; operational measurement; independent verification.

These classes are not interchangeable. A model output cannot become a field observation. A seller statement cannot become a verified water right. A concept cannot become an approved building.

## Claim states

- **PROPOSED** — authored claim or design intent.
- **SUPPORTED** — relevant evidence exists, but acceptance is not established.
- **REVIEWED** — identified reviewer assessed evidence against stated scope.
- **ACCEPTED** — authorized decision-maker accepted claim for a defined purpose and configuration.
- **REJECTED** — evidence contradicts the claim or acceptance criteria fail.
- **INCOMPLETE** — required evidence missing or insufficient.
- **NOT_EVALUATED** — no evaluation has been run.
- **INVALIDATED** — dependency, configuration, source, or validity period changed.
- **SUPERSEDED** — newer claim/configuration replaces this one without erasing history.

INCOMPLETE, NOT_EVALUATED, and INVALIDATED are never pass. ACCEPTED is always scoped: accepted for what decision, by whom, on which evidence, at what time, and against which configuration?

## Minimal JSON Schema contract

The following Draft 2020-12 schema validates record shape only. It does not authenticate source bytes, signatures, issuer authority, measurement truth, or professional competence.

~~~~json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://luminousdynamics.io/schemas/mountainheart/evidence-record-v0.1.schema.json",
  "title": "Mountainheart Evidence Record v0.1",
  "type": "object",
  "additionalProperties": false,
  "required": ["evidence_id", "subject_id", "evidence_class", "claim_scope", "method", "observed_at", "recorded_at", "status", "provenance"],
  "properties": {
    "evidence_id": {"type": "string", "minLength": 1},
    "subject_id": {"type": "string", "minLength": 1},
    "evidence_class": {"enum": ["seller_statement", "legal_record", "field_observation", "survey_measurement", "laboratory_result", "geotechnical_interpretation", "model_result", "professional_judgement", "statutory_authorisation", "construction_inspection", "commissioning_test", "operational_measurement", "independent_verification"]},
    "claim_scope": {"type": "string", "minLength": 1},
    "method": {
      "type": "object",
      "additionalProperties": false,
      "required": ["name", "version"],
      "properties": {
        "name": {"type": "string", "minLength": 1},
        "version": {"type": "string", "minLength": 1},
        "instrument_or_tool": {"type": "string"},
        "limitations": {"type": "array", "items": {"type": "string"}}
      }
    },
    "observed_at": {"type": ["string", "null"], "format": "date-time"},
    "recorded_at": {"type": "string", "format": "date-time"},
    "status": {"enum": ["PROPOSED", "SUPPORTED", "REVIEWED", "ACCEPTED", "REJECTED", "INCOMPLETE", "NOT_EVALUATED", "INVALIDATED", "SUPERSEDED"]},
    "provenance": {
      "type": "object",
      "additionalProperties": false,
      "required": ["source_type", "source_reference"],
      "properties": {
        "source_type": {"type": "string", "minLength": 1},
        "source_reference": {"type": "string", "minLength": 1},
        "source_digest": {"type": ["string", "null"]},
        "issuer_or_observer": {"type": ["string", "null"]},
        "location_reference": {"type": ["string", "null"]}
      }
    },
    "units": {"type": ["string", "null"]},
    "value": {},
    "uncertainty": {"type": ["string", "number", "object", "null"]},
    "valid_until": {"type": ["string", "null"], "format": "date-time"},
    "supersedes": {"type": ["string", "null"]},
    "invalidated_by": {"type": "array", "items": {"type": "string"}}
  }
}
~~~~

## Mandatory semantic controls for a future validator

1. Duplicate evidence IDs rejected.
2. Missing required provenance produces INCOMPLETE, never ACCEPTED.
3. Model result cannot satisfy field-observation requirement.
4. Seller statement cannot satisfy statutory-authorisation requirement.
5. Expired or superseded evidence cannot support a current claim without revalidation.
6. Changed design configuration invalidates dependent calculations / approvals where scope requires.
7. Measurement without units, calibration context, and location/time context cannot satisfy quantitative acceptance.
8. Signature or digest proves neither truth nor authority without separate trust rules.
9. Independent verification requires a declared independence assessment; different names alone do not prove independence.
10. Synthetic fixtures are labelled synthetic and cannot satisfy a real-site gate.

## Evidence chain

**Intent → Authority → Execution → Observation → Independent verification → Reproducible evidence**

Intent is the design requirement and option revision. Authority is land-use permission, water authorisation, professional appointment, or approved decision. Execution is survey, calculation, construction, or commissioning. Observation is a measurement with instrument, method, time, and location. Independent verification is competent review against a stated claim and configuration. Reproducible evidence retains inputs, methods, outputs, digests, and decision history.

## Safety and governance

Life-safety systems remain independently engineered, fail-safe, and compliant with applicable standards. Optimization or AI may advise within bounded authorization; it cannot self-authorize construction, abstraction, access-control, or safety-system changes. No automatic actuation of pumps, gates, structural systems, fire systems, or critical utilities is in scope. Personal data collection requires separate privacy, cybersecurity, and legal review. Consensus does not convert a claim into truth.

## Acceptance status

This is a human-authored research proposal. The schema has not been executed by a JSON Schema validator in this contribution. No Rust implementation, CI workflow, site evidence, professional review, or operational measurement is claimed.