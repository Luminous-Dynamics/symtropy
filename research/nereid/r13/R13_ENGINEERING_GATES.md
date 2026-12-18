# R1.3 Engineering gates and evidence semantics

## Evidence dimensions

Evidence state and approval are separate dimensions:

- MISSING: no record.
- DRAFT: authored, not reviewed.
- EXECUTED: computation/test ran; no verification implied.
- VERIFIED: implementation or numerical verification passed for a declared scope.
- VALIDATED: physical reference agreement demonstrated within uncertainty and applicability domain.
- INDEPENDENTLY_REVIEWED: reviewer and review basis recorded.
- AUTHORITY_ACCEPTED: explicitly scoped acceptance by applicable flag/class/statutory authority.
- STALE: relevant inputs/configuration/software/environment/applicability changed.
- REJECTED: failed or superseded.

A solver can be verified but not physically validated. Validation at one speed or load case does not validate all speeds and cases. Authority acceptance never transfers between Mode A and Mode B without explicit applicability review.

## Hard stops

1. Candidate comparison requires identical frozen service-contract digests.
2. Mass/CG closure fails if any required mass, location, loading state or uncertainty is missing.
3. Stability conclusions require complete loading, tank, free-surface and applicable damage cases.
4. Battery discharge is storage depletion, not primary generation.
5. Wind-assist claims include device auxiliaries, leeway, rudder, propeller interaction and whole-vessel penalties.
6. Fuel pathways require complete well-to-wake boundaries and sourced factor provenance.
7. Port PASS requires controlling depth/tide, air draft, beam, berth, approach and restrictions to be sourced.
8. TTR percentiles require every task stage and its distribution.
9. Stale, synthetic, draft or unvalidated evidence cannot authorize operation.
10. No cross-branch evidence inheritance without explicit applicability and authority acceptance.
11. Safety-critical functions must not rely solely on internet/cloud/GNSS or one common failure domain.
12. No class/statutory compliance claim is produced by this research package.

## Change invalidation

Each result records configuration hash, service-contract digest, load-case digest, environment digest, solver/code version, settings, mesh/discretization, source-data provenance and evidence state. A dependency graph maps changed inputs to affected analyses. Unknown dependencies invalidate the affected claim conservatively.

## Scope

The R1.3 validator checks data completeness and arithmetic invariants only. It cannot determine naval-architecture or safety truth. Missing specialist analysis returns UNKNOWN, never PASS.
