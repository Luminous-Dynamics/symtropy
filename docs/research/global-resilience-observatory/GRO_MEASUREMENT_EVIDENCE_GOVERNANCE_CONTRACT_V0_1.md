# Measurement evidence and metrological traceability contract — v0.1

**Status:** structural schema and synthetic test vectors authored; no Rust semantic validator or external JSON Schema validation is claimed.

## Why this contract exists

The site manifest already records evidence publishers, products, retrieval dates, licences, checksums and limitations. Its v0.1 contract intentionally does not establish the metrological validity of an individual sensor measurement.

This contract closes that gap at the record level. A measurement used to support a service-floor decision must preserve not only a value and sensor identifier, but also:
- the defined measurand, unit and system boundary;
- measurement, receipt and decision timestamps, clock status and an explicit maximum-age policy;
- the sensor's state and its power and communications failure domains;
- calibration events and the reference standards to which they trace;
- a stated uncertainty basis and uncertainty value;
- the raw payload digest and transformation lineage;
- quality flags and environmental context where relevant.

NIST's metrological-traceability guidance is especially important here: traceability is a property of a **measurement result**, not a badge attached to an instrument or certificate. A calibration record alone does not make every subsequent measurement traceable. See [NIST's policy and FAQ](https://www.nist.gov/metrology/metrological-traceability) and the related ISO/IEC 17025 provisions on maintenance history and documented traceability chains.

## Record design

- Structural schema: `GRO_MEASUREMENT_EVIDENCE_SCHEMA_V0_1.json` (Draft 2020-12).
- Positive example: `GRO_MEASUREMENT_EVIDENCE_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json`.
- Adversarial cases: `GRO_MEASUREMENT_EVIDENCE_VALIDATION_CASES_V0_1.json` (13 cases; RFC 6902 patches).
- The schema is a structural contract only. It does not run the semantic cases, authenticate a certificate, establish accreditation scope, verify a publisher, or prove the physical measurement.

## Semantic qualification rules

A later semantic validator should fail closed unless all of these conditions hold:

1. **Chronology:** canonical UTC timestamps; measured_at <= received_at <= decision_time. The transformation chain cannot execute after the decision time.
2. **Freshness:** decision_time - measured_at <= max_age_seconds. Missing time or age is unknown, not fresh.
3. **Calibration validity:** each calibration event has calibrated_at < valid_until, and the measurement time lies inside the relevant validity interval. Overdue, unknown or not-applicable calibration cannot silently qualify a measurement as current.
4. **Metrological linkage:** the calibration chain points to an identified reference standard and a traceability reference, with an accreditation-scope reference that covers the actual measurand/range. String presence is not authentication.
5. **Uncertainty:** the record states a method, basis, value and unit. An unknown uncertainty basis cannot qualify a measurement for a quantitative service-floor claim. Uncertainty contributions must be combined with a declared method; they must not be casually added or treated as independent.
6. **Clock integrity:** clock source, synchronization status and an offset bound are explicit. A policy must set an allowable offset relative to the system dynamics and decision lead time; the schema does not invent one universal tolerance.
7. **Failure-domain identity:** power and communications dependencies are first-class identifiers, enabling common-cause and correlated-failure analysis. Independent device IDs do not establish independent failure domains.
8. **Data integrity and lineage:** raw payload digest, every transformation's version and output digest, and input references are present. Cryptographic signatures and external records require separate verification.
9. **Quality flags:** suspect, stale, drifting, calibration-due, unsynchronized, substituted or otherwise degraded measurements remain visibly qualified; an ingestion pipeline must not silently overwrite these states.
10. **Missingness:** a missing or invalid measurement is never replaced with zero. It is represented as unknown/unavailable and propagated into the decision's belief set.

## Connection to the sensor-domain benchmark

The persistent-domain recovery fixture models power-domain failure and a safe repair action. This measurement contract gives the next implementation phase a compatible evidence model: a sensor may be powered but stale, synchronized but overdue for calibration, or calibrated but disconnected from a trustworthy raw-payload lineage.

The next evaluator should combine sensor-health state with measurement admissibility. An invalid or stale reading must widen the possible-state set or become unavailable; it must never be accepted as a fresh point estimate. Calibration, clock and provenance status therefore become inputs to the same robust viability calculation, not decorative dashboard metadata.

## Industry and research comparison

- **Metrology:** NIST traceability and ISO/IEC 17025 require documented calibration chains and uncertainty contributions. GRO operationalizes those ideas at the individual observation/evidence-record level and binds them to a decision deadline.
- **POMDP/value of information:** current condition-monitoring work treats continuous imperfect monitoring and costly inspection as decision inputs; GRO should compare its conservative set-valued track with probabilistic POMDP baselines wherever probabilities are calibrated and defensible ([2026 condition-monitoring POMDP study](https://www.sciencedirect.com/science/article/abs/pii/S095183202601478X)).
- **Dynamic sensor reliability:** recent work models multi-state sensor reliability with functional dependencies; GRO should preserve a deterministic bounded-fault track while adding a separate probability-calibrated track rather than mixing the two ([2026 dynamic Bayesian network study](https://www.sciencedirect.com/science/article/pii/S1570870525003737)).

## Qualification targets

For later field-evidence qualification:
- 100% of decision-used observations have explicit measurand, units, boundary, timestamps and max-age policy;
- 100% of quantitative measurements used for qualified service claims carry a stated uncertainty method and calibration/traceability status;
- zero stale, expired-calibration or unsynchronized observations are silently promoted to current evidence in the frozen adversarial suite;
- 100% of used raw payloads and deterministic transformations have verifiable digests and provenance edges;
- 100% of sensor records identify power and communications failure domains when those dependencies can affect availability;
- measurement freshness and traceability are evaluated at **decision time**, not only at ingestion time.

These are contract targets, not field results. Schema validity does not establish measurement truth, certificate authenticity, laboratory competence, legal authority or decision safety.


## Reference-case replay

A small independent JavaScript semantic reference checker was run against the 13 frozen RFC 6902 cases. It matched all 13 expected rule-code sets, including the positive control. This checks the written rule intent against the cases only. It does **not** validate the JSON Schema with a Draft 2020-12 engine, authenticate external material, or constitute a Rust semantic validator.
