# Preservation Objective Coverage — v0.1

**Programme:** PRESERVATION-OBJECTIVE-COVERAGE-001  
**Tracking:** Symtropy #8229  
**Consumer:** preservation-objective-coverage-reference

## Objective

Map dependency loss to the exact preservation claims and essential properties it affects. The output is a property × claim-domain coverage vector, not a file-level health flag.

A document may retain exact bytes and text extraction while losing a font needed to interpret a layout-sensitive table. A trust-root failure may block authenticity verification while leaving semantic interpretation available. A reader outage may prevent independent qualification without proving that the content changed. Those cases must remain distinguishable.

## Paradigm: objective observability

The consumer evaluates:

community requirement → essential property → verification obligation → owner-qualified dependency path

The dependency owner supplies canonical transitive closure and exact path witnesses. Symtropy consumes those identities; it does not traverse the graph or calculate cut sets.

## Owner interfaces and non-duplication

| Owner | Responsibility |
|---|---|
| Mycelix LEX-NET-030 #1243 | Canonical evidence-dependency and corroboration relation semantics |
| Mycelix ASSURE-DEPENDENCY-PROJECTION-001 #6124 | Read-only closure projection with source/path witnesses, completeness and currentness |
| Mycelix ASSURE-PORTFOLIO-CUT-002 #5762; reference PR #5765; receiver PR #6121 | Multi-valued identities, completeness, common-cause and fault-domain semantics |
| Symtropy Semantic Recovery #7707 / PR #8228 | Significant-property definitions and semantic recovery dispositions |
| Symtropy Preservation Watch #7654 | Monitoring/freshness and intervention proposals |
| Symtropy Robust Portfolio #7703 | Scenario-aware intervention selection |
| This issue #8229 | Property-to-projected-dependency impact calculation |

The upstream transitive reference and receiving change remain draft/stacked work. The proposed projection adapter is a versioned interface under development, not a deployed service.

## Consumer contract

The request binds exact projection and graph snapshot IDs/digests, claim/profile/object IDs/digests, an as-of time, and the owner's overall closure disposition. Each dependency retains its canonical dimension, identity digest, effect, currentness, source evidence, and owner-produced closure witnesses.

Each essential property binds a Designated Community requirement and significance rationale. Each verification obligation declares its claim domain, method qualification, property-scoped dependency completeness, loss consequence, and either one all-required path or an owner-qualified alternative-path group.

Claim domains remain separate: semantic preservation, authenticity/provenance, format conformance, operational closure and accessibility. Authenticity failure cannot silently become semantic loss, and semantic PASS cannot repair an authenticity failure.

## Status semantics

- PASS: all mandatory obligations for the property/domain have current evidence and a viable qualified path.
- FAIL: a required capability is known lost and the profile declares that loss demonstrates property/claim failure.
- INCOMPLETE: inventory, path, freshness, dependency evidence, method qualification or alternative qualification is unresolved.
- NOT_EVALUATED: the scenario or the specific obligation was not evaluated.

Loss consequences are profile-owned. A missing reader can make independent verification incomplete; a missing units schema may demonstrate failure of a structured-units property. The consumer does not infer that distinction from the dependency label.

Alternative paths are accepted only when a separate owner qualification assessment is supplied with its own ID/digest and PASS disposition. The consumer does not invent OR/fallback semantics. Optional or redundant/fallback dependencies used as ordinary all-required dependencies produce INCOMPLETE.

## Frozen synthetic scenarios

The corpus covers:
1. All required dependencies available.
2. Missing font affects layout but not text extraction.
3. Reader A unavailable while Reader B remains.
4. Shared upstream runtime dependency unavailable.
5. Private color plug-in lost, affecting only the property that requires it.
6. Schema/units loss affecting structured data.
7. Trust-root loss without conflating authenticity and interpretability.
8. Human review not performed.
9. Partial property closure.
10. Owner-qualified alternative reader remains viable.
11. Stale dependency evidence.
12. Unrun scenario retains its entire denominator.
13. Duplicate/replayed dependency observation is rejected.
14. Unknown property-to-dependency reference is rejected.
15. Unsupported fallback semantics cannot pass as an all-required path.
16. Separate scenarios remain independent snapshots.
17. A known-failed reader with another unresolved qualified reader remains INCOMPLETE; it becomes FAIL only when every candidate path is ruled out.

## Benchmarks and acceptance targets

The fixtures qualify contract behavior only. Prospective scale panels vary 10–10,000 properties, 1–5 claim domains per property, 1–20 obligations per property/domain, 10–100,000 projected dependencies, scenario coverage and owner-supplied closure depth.

Measure exact property × domain × scenario denominator, false PASS, false impact attribution, incomplete/abstention rate, path-witness coverage, runtime p50/p95/p99, memory and receipt size. Later physical trials should measure time/cost/energy to restore independently accepted property coverage.

Targets:
- 100% exact agreement with an independent oracle on frozen cases.
- Zero false PASS on lost, stale, revoked, unknown or unsupported required dependencies.
- Zero false attribution to properties with no declared dependency path.
- 100% explicit property × claim-domain × scenario accounting.
- Deterministic results under ordering and duplicate-input mutations.
- No PASS for unknown/partial property closure or missing human review.
- No scalar trust/resilience score and no cut-set algorithm in this consumer.

## Evidence ceiling

A synthetic PASS validates only this finite projection/scenario contract. The consumer checks reference shapes and binds owner-provided IDs/digests, but does not authenticate graph bytes, source records, signatures or issuers; prove owner-inventory completeness; establish statistical or organizational independence; infer outage likelihood; or demonstrate production recovery.

A production claim requires the canonical Mycelix graph/adapter contract, independently qualified readers, real fault injection, human adjudication where required, and separate bitstream/authenticity/offline qualification.
