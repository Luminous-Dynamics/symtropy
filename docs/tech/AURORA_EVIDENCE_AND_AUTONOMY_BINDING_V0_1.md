# AURORA Evidence, State and Autonomy Integration Binding v0.1

**Parent:** Symtropy issue #8188  
**Purpose:** compose Mycelix and Symthaea primitives without duplicating them or promoting evidence beyond its scope.

## Mycelix: provenance and evidence independence

### OIRB v0.5 — Mycelix PR #7000

The open PR adds a provenance-aware evidence-independence gate:
- assertions bind to an exact claim digest;
- canonical origins and common-origin derivatives are normalized through a verifier adapter;
- evidence polarity is explicit (Supports, Refutes, Mixed, Contextual, Unclear);
- only verified supporting origins contribute to the lower bound;
- counterevidence remains visible;
- an authenticated upper bound is required where used;
- metadata-only assertion receipts preserve unique evidence references without embedding raw payloads;
- a versioned schema-v1 export aligns with Symthaea's expected wire fields.

**Claim ceiling:** PR body says 25 Rust tests are authored but not executed. The production cryptographic OriginVerifier adapter is not implemented, and the Knowledge hApp `get_truth` path is not wired to enforce the gate. Distinct publications do not prove distinct datasets, measurement pipelines or laboratories. The exporter does not sign/authenticate receipts. Therefore AURORA may design an adapter contract, but must not claim production-verified evidence independence from this PR alone.

### Manufacturing temporal capacity — Mycelix PR #6993

Adds deterministic piecewise-constant capacity assessment with interval semantics, identity and unit checks, overflow and duplicate reservation rejection, and a discrete-tick oracle over 82,944 small-domain combinations in its authored tests.

**Claim ceiling:** this is a snapshot arithmetic checker. It does not authenticate capacity, provide an authoritative reservation, implement distributed serializable locking, or solve concurrent booking races. The PR body says tests are authored but not executed. At the observed head, D6S canonical reference qualification failed and the other listed jobs were skipped. AURORA should consume it as a candidate temporal-capacity primitive after its focused CI/domain review, not treat it as proven fleet reservation authority.

### Evidence-bearing manufacturing feasibility — Mycelix PR #7011

Adds seven fail-closed feasibility dimensions: product specification, material availability, regulatory/designated compliance, routing completeness, process qualification, temporal capacity and supply evidence. Overall result distinguishes Infeasible, Incomplete and Feasible.

**Claim ceiling:** the module is additive and not yet wired into `run_mrp`; it validates reference structure, not truth/authority of referenced evidence. The PR body reports 20 tests authored but not run. At the observed head D6S canonical qualification failed and the other listed jobs were skipped. AURORA should use the seven dimensions as a requirements crosswalk, not assert manufacturing feasibility from the schema alone.

## Symthaea: state and bounded decision support

### Evidence-bound SystemStateGraph V1 — PR #1102

Provides typed entities/relations/observations, source/schema/artifact provenance, event time separate from ingestion time, explicit Fresh/Stale/Indeterminate currentness, immutable observations, relation endpoint validation and dependency traversal.

**Claim ceiling:** state graph validity is not physical truth, and diagnosis is not authority. Exact-head workflows were predominantly skipped/cancelled at review; do not represent them as green.

### Environment-scoped durable state identity — PR #2688

Adds a validated environment scope for graph-local entity/relation/observation identifiers and revision-pinned coordinates. It specifically demonstrates that equal revision coordinates across divergent graph contents are not content commitments.

**Claim ceiling:** environment identity is a provenance coordinate, not proof that the environment label is truthful; revision equality is not cryptographic content equality; this is not a global asset registry or authorization grant. Exact-head checks were skipped/cancelled at review.

### Safe active-diagnosis oracle — PR #2043

Provides a symbolic oracle where probes are admitted only if safe in every hidden world consistent with the current belief; unsafe informative probes are excluded; unresolved diagnosis blocks action.

**Claim ceiling:** PR reports a local Python self-test, but exact-head repository workflows were skipped/cancelled and mergeability was false at review. This is not a POMDP, physical diagnostic procedure, electrical transient solver, reliability model or hardware controller.

## AURORA composition contract

AURORA should bind:
1. Mycelix claim digest, origin, polarity, independence outcome, authenticated/unauthenticated state and assertion references.
2. Symthaea observation identity, subject/environment, source time, ingestion time, currentness and dependency graph revision.
3. Symtropy physical asset/configuration, calibrated measurement, operating envelope, test procedure, model credibility and independent physical acceptance.
4. Mission authority and operational state, with explicit distinction between plan, authorization, command, observation, action and independent acceptance.

No one layer may silently upgrade another:
- provenance does not calibrate a sensor;
- a state graph does not prove a measured physical condition;
- a diagnostic plan does not authorize actuation;
- capacity arithmetic does not make a booking authoritative;
- feasibility schema status does not qualify a manufacturing process;
- a dashboard receipt does not prove a physical service.

The AURORA mission gate accepts only scope-matched, current, configuration-bound and independently verified evidence from the domain authority. Missing or out-of-domain evidence remains Unknown/Indeterminate and blocks critical service promotion.
