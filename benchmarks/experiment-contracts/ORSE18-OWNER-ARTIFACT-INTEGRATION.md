# OIRB / ORSE-18 owner-artifact integration

## Purpose

WORLD-EXPERIMENT-CONTRACT-001 references owner-native evidence artifacts. It does not copy or reinterpret the source system's evidence graph. This additive manifest extension permits two Mycelix artifact kinds:

- evidence_independence_profile: the OIRB v0.5 canonical-origin and evidence-polarity profile.
- typed_dependency_assessment: the ORSE-18 claim-specific typed failure-dependency assessment.

The artifact bytes, signatures, canonical origins, policy and dependency graph remain owned by Mycelix. Symtropy stores references, content digests, visibility and authority metadata only.

## Experiment use

A matched experiment manifest may list the OIRB profile and ORSE-18 assessment under artifacts, then reference them from the appropriate claim evidence_refs. The assessment must bind the same claim digest as the OIRB profile. The receiving comparator must preserve the distinction between:

- OIRB canonical origins and evidence polarity;
- ORSE-18 typed provenance dependencies and claim-specific independent-origin lower bounds;
- statistical correlation and covariance (for example, the separate correlation-aware tolerance decision work);
- Symtropy's own model/experiment comparability decision.

None of these records independently establishes the empirical truth of a claim, physical safety, or action authority.

## Digest and visibility requirements

Actual campaign manifests must use SHA-256 over the exact retrieved artifact bytes, with the owner system's content-addressed or immutable reference. The checked-in ORSE-18 fixture uses all-zero placeholder digests, matching the existing minimal-fixture convention; it is schema-only and must never be treated as a real receipt.

Use owner_internal or evaluator_only visibility for restricted Mycelix artifacts. Never expose private dependency graph contents as candidate-visible input unless a deliberate privacy/security review authorizes that projection.

At comparison time, verify both artifact existence and digest bytes, then validate the claim digest and assessment/profile compatibility. If a referenced artifact is missing, stale, private to the comparator, or fails digest verification, mark the evidence dependency as unavailable/unknown and do not promote a claim.

## Scope

This change only extends the allowed evidenceRef.kind enum and adds a fixture/check. It does not add a second provenance store, compute typed dependency independence inside Symtropy, or change the WORLD-EXPERIMENT-CONTRACT pair-comparability semantics.
