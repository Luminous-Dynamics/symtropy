---
title: Evidence Derivation Lineage
version: 0.1
status: research-contract
date: 2026-12-18
---

# Evidence Derivation Lineage v0.1

## Why this layer exists

A composite claim can depend on a derived value such as litres per kilogram, yield per square metre, irrigation efficiency, a soil-carbon stock estimate, or a modeled thermal benefit. A receipt for the final value is not enough. The system must know which observations were consumed, which method and software produced the value, which parameters were used, and which accountable agent executed the activity.

The lineage evaluator turns the evidence dependency graph into a qualification boundary. A derived result cannot be treated as supported merely because its own source file and metric/unit fields look plausible.

## Data model

An evidence receipt is an entity: a measured observation, literature record, expert assessment, assumption, derived value, or model estimate.

An EvidenceDerivation is an activity that creates one derived receipt. It records:

- output evidence ID;
- stable method ID and immutable method version;
- SHA-256 digest of the method specification or executable artifact;
- software/tool ID and immutable software version;
- SHA-256 digest of the exact software/build/container artifact;
- accountable agent ID and role;
- SHA-256 digest of canonicalized parameters/configuration;
- execution timestamp;
- explicit input links.

Each EvidenceDerivationInput binds one parent receipt ID to its own EvidenceRequirement. That requirement must specify the input metric, unit, allowed evidence origin and applicable source, spatial, temporal, sample, calibration and uncertainty constraints.

This is important: dependency identity is not semantic qualification. A value measured in litres cannot satisfy a requirement for kilograms just because the graph link is valid.

## Qualification semantics

- SUPPORTED: the receipt source integrity is verified; all method, software, parameter and accountable-agent identities are present and well-formed; execution time is present; every named parent exists; every parent satisfies its declared EvidenceRequirement; and all parent lineage is supported.
- UNASSESSED: a required derivation record, source identity, timestamp, parent receipt, method/software/agent identity or qualification field is absent or unverified.
- NOT_SUPPORTED: known integrity failure, malformed digest, or a parent whose declared evidence policy is known to fail.
- Model errors: duplicate receipt IDs, duplicate derivation records, unexpected derivation records on root evidence, duplicate input links, dangling output IDs and dependency cycles are rejected as malformed graph structure.

DerivedMeasurement and ModelEstimate receipts require a derivation record. DirectMeasurement, PublishedLiterature, ExpertReview and Assumption receipts are roots in this v0.1 model. Every ancestor must have a verified source-integrity assertion before the lineage is SUPPORTED.

The graph evaluator is deterministic, memoized and bounded to 256 dependency levels. Deeper graphs are rejected explicitly rather than allowed to recurse without a bound.

## Claim integration

Use qualify_claim_with_lineage when a claim may depend on a DerivedMeasurement or ModelEstimate. It first applies the ordinary claim contract, then requires supported lineage for each linked derived receipt. Missing lineage cannot pass a claim.

The older qualify_claim remains available for claims that directly link receipts and do not require derivation-chain qualification. Callers should make this distinction explicit in product and assurance policy.

## Interoperability mapping

The structure is intentionally compatible in concept with the W3C PROV family:

- receipt → prov:Entity;
- derivation execution → prov:Activity;
- activity input links → prov:used;
- output receipt → prov:wasGeneratedBy / prov:generated;
- responsible agent → prov:wasAssociatedWith;
- output/input relation → prov:wasDerivedFrom.

W3C PROV-DM supplies the conceptual entities/activities/agents model; PROV-O expresses provenance chains in an ontology. The LGC Rust contract is not a full PROV implementation, but a constrained domain model that can later emit PROV-compatible records.

Observation interoperability should be handled by adapters rather than embedding an external API dependency into the calculation kernel. OGC SensorThings API 2.0 is the current OGC observation API standard and aligns with OGC/ISO observation, measurement and sample concepts. A future adapter can import Things, Sensors, Datastreams, Observations and Features of Interest into LGC evidence receipts while preserving source identifiers and original payload hashes.

## Security and scientific limits

A 64-character SHA-256 string is only a syntactic digest check. This module does not recompute hashes from bytes, verify signatures, authenticate source URIs, prove software build reproducibility, establish agent identity, or establish that a method is scientifically appropriate. A trusted ingest/attestation boundary must verify bytes and identities before setting SourceIntegrityState::Verified.

The method digest should identify the exact protocol/formula artifact; the software digest should identify the tool/build/container; the parameters digest should identify canonicalized inputs and configuration. The source receipt digest identifies the actual output artifact. A production implementation should sign the derivation attestation and record the attestation issuer and verification chain.

The input EvidenceRequirement is the policy for each parent. It does not itself prove independence between parent measurements, causal attribution, uncertainty propagation or statistical validity. The derivation method must account for those issues; a future uncertainty-propagation layer should be independently tested.

## Example: water productivity

A ratio claim of kg edible harvest per litre of supplemental irrigation would declare two parent inputs:

1. edible harvest mass: metric edible_harvest, unit kg, verified direct harvest measurement, with crop/harvest-part identity, site, season, sample and uncertainty policy;
2. supplemental irrigation volume: metric irrigation_volume, unit L, verified meter observation for the same growing zone and crop-cycle interval.

A derivation activity would pin the ratio formula, code/build, normalized parameters, accountable operator/service and execution time. The result receipt would use metric water_productivity and unit kg/L. The lineage evaluator checks that the exact harvest and water receipts exist, satisfy their respective policies and have supported ancestors.

Even if this graph passes, the evaluator has not measured water savings. The ratio is valid only within the declared area/time/crop boundary and the quality of the measurement protocol.

## Next compatible extensions

- signed provenance attestations with key rotation, revocation and trust policy;
- explicit agent identity verification and role authorization;
- derivation output digest binding to an immutable artifact;
- formula-specific uncertainty propagation and dimensional analysis;
- multiple-input aggregation and correlated sensor error models;
- PROV-O export and OGC SensorThings API 2.0 import/export adapters.
