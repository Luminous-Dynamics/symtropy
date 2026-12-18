# AERO Transformation Closure v0.1

**Status:** proposed adapter contract; synthetic fixtures only; not an approved aerospace assurance method.

**Tracking:** #8251  
**Parent integration:** #8018 / #8020 (production query and adapter conformance), #7994 (source-scoped inventory closure), #8022 (observer/failure-domain independence), #8248 / #8249 (receipt content commitment).

## 1. Assurance question

For one exact transformation run and a declared source cut:

> Can an independent verifier establish which implementation actually ran, which exact inputs it consumed, which outputs it produced, how every output is derived from its inputs, and what happened to every in-scope input?

A query can be semantically correct and still feed a downstream pipeline that drops, rewrites, duplicates, substitutes or misclassifies records. Source inventory closure does not by itself prove transformation closure.

The result is bounded to a declared transformation definition, execution, input cut, output partition, owner policy and time interval. It does not prove that the transform's business rules are correct, that the source is truthful, or that the result is physically true.

## 2. Typed transformation envelope

The v0.1 envelope must bind these independently reviewable dimensions:

| Dimension | Required bindings |
|---|---|
| Identity | transform ID, owner, schema/profile version, native revision |
| Implementation | source digest, build digest, deployed artifact/image, compiler/runtime, dependencies and lock |
| Contract | input/output schemas, catalogue version, units/types, mapping/config/profile digests |
| Invocation | exact parameters, flags, environment, principal, roles/delegation, RLS/tenant/session context |
| Input cut | source snapshot/transaction ID, query digest, page/inventory manifest, CDC offset/watermark, retention boundary |
| Execution | invocation digest, execution/run ID, scheduler/job identity, start/end, clock evidence, isolation level |
| Semantics | ordering, concurrency, partitioning, retries, idempotency, backfill, late-arrival policy, randomness |
| Output | output schema, partition/range, row manifest, canonical output digest, exact row identities |
| Lineage | output-to-input membership/operation witnesses and per-input terminal disposition |
| Failure domains | parser/compiler, scheduler, queue/bus, transform runtime, storage, replica, identity provider, access policy |

An implementation source commit is not proof of deployed artifact identity. A declared invocation is not proof that it executed. The verifier must bind both to source-owner or runtime evidence appropriate to the claim.

## 3. Input-output lineage closure

For the exact in-scope input set, each input must have one primary terminal disposition:

- **CONSUMED:** contributed to one or more specific output records;
- **EXCLUDED:** excluded by a versioned owner-authorized rule, with exact policy identity and reason;
- **SUPERSEDED:** deduplicated or replaced under an explicit deterministic policy, with survivor identity and lineage;
- **OUT_OF_SCOPE:** proven outside the declared input boundary;
- **UNKNOWN:** unaccounted, ambiguous or unobservable; blocks positive closure.

Every output must bind its complete contributing input set and transformation operation path. Preserve one-to-one, one-to-many and many-to-one relationships. Aggregations must identify complete membership or use a bounded independently verifiable membership commitment. A row count alone is not a lineage proof.

A positive closure requires:
- every output has non-empty valid lineage unless the transform contract explicitly admits a typed source-free output;
- every input has exactly one permitted primary terminal disposition;
- no unrecognized or duplicate identity;
- no unapproved exclusion;
- no input is silently dropped;
- no output is silently substituted;
- input/output totals reconcile at row-identity and typed-value level.

## 4. Time, order and execution semantics

The contract must make explicit:
- source event time, transaction/snapshot time, transform execution time, receiver first-seen time and effective time;
- timezone, clock source and uncertainty;
- CDC ordering, offset continuity, watermarks, retention and replay windows;
- duplicate delivery, compaction, out-of-order arrival and late data;
- stable sort keys, partition semantics and boundary handling;
- join/null semantics, casts, units, precision, rounding and overflow;
- retry behavior, idempotency and partial-commit recovery;
- nondeterministic inputs, seeds, external calls and environment dependencies.

"Exactly once" is not an acceptable unqualified label. Specify the observed semantics over the declared cut and failure/retry model. Unsupported or unobservable behavior yields UNKNOWN/UNVERIFIED/INCOMPLETE.

## 5. Existing physical-observation and metrology owners

Transformation closure must preserve—not replace—the physical measurement chain when its inputs originate in test or inspection systems:

- [#4213 AERO Measurement Operator](https://github.com/Luminous-Dynamics/symtropy/issues/4213) owns sensor observation compatibility before fusion. [#4238](https://github.com/Luminous-Dynamics/symtropy/issues/4238) implements the typed observation-operator contract and synthetic hostile corpus, including calibration, masks, spatial/temporal support, bandwidth and synchronization.
- [#8256 LAPD-WP06](https://github.com/Luminous-Dynamics/symtropy/issues/8256) owns PTB Digital Calibration Certificate ingestion, schema pinning, signer authenticity, lab-scope evidence and calibration applicability. DCC schema conformance is not issuer authenticity or accreditation.
- [#7396 AERO Physical Correlation](https://github.com/Luminous-Dynamics/symtropy/issues/7396) owns the rights-cleared non-flight-critical material/NDE physical evidence pilot and the specimen/lot/process dependence design.
- [#4190 AERO Response VVUQ](https://github.com/Luminous-Dynamics/symtropy/issues/4190) owns covariance-aware model-to-measurement response discrepancy; the transform adapter must not calculate or substitute for that diagnostic.

For physical observations, the upstream input cut should bind the exact raw bytes, instrument/channel identity, measurand/unit/frame, acquisition time, calibration certificate and validity-at-acquisition result, uncertainty budget, observation-operator identity, mask/registration, processing lineage and claim/configuration. If any mandatory upstream qualification is absent, the transformation output may be internally consistent while the physical-evidence claim remains UNVERIFIED or INCOMPLETE.

Do not turn a self-declared calibration, boundary or policy reference in a transformation manifest into an authenticated qualification. The present evaluator only checks that a boundary or policy reference is a well-formed identifier. Its `empty_input_permitted_by_contract` and `empty_output_permitted_by_contract` booleans are receipt-bound assertions, not proof that the referenced versioned transformation contract actually permits emptiness. The owner-specific adapters and responsible authorities must verify the contract, policy and calibration contents and their applicability before those assertions can support an engineering claim.

## 6. Independent verification

The verifier must be implementation-diverse from the transform under test. It must not share the same production parser, ORM, query builder, code generator, mapping tables or lineage compiler where that would produce a common-mode failure.

For the bounded profile:
1. replay the exact source cut where legally available;
2. independently derive expected outputs and input dispositions;
3. compare row identity and typed value multisets, not counts alone;
4. verify every output's input-membership witness;
5. verify every input's terminal disposition;
6. check exact CDC offsets, watermark and replay boundaries;
7. recompute receipt and output commitments;
8. calculate common-cause intersections for control plane, queue, identity, storage and source.

Report separately:
- transform implementation identity;
- deployed/executed identity;
- transformation execution completeness;
- input-output lineage completeness;
- independent semantic replay;
- source-data/truth independence.

A separate container, process or service namespace does not automatically create an independent failure domain.

## 7. Disposition algebra

| State | Meaning |
|---|---|
| REJECTED | invalid bytes, conflicting identity, unauthorized execution, digest mismatch, duplicate/contradictory lineage, unsupported mutation of the contract |
| UNVERIFIED | required provenance, policy, runtime identity, source cut or lineage evidence cannot be authenticated |
| INCOMPLETE | open watermark/checkpoint, unaccounted input/output, missing page or mandatory lineage receipt |
| OUT_OF_SCOPE | record, transform, configuration or execution does not match declared scope |
| TRANSFORMATION_CLOSED_FOR_DECLARED_INPUT_CUT | every required input and output disposition and lineage relation closes for the exact declared cut |

No disposition grants engineering acceptance, certification, physical truth, physical work or global data completeness.

## 8. Adversarial corpus

Freeze independently adjudicated episodes covering:
- required input dropped by a changed filter;
- count-preserving record substitution;
- wrong join key, outer/inner join change and NULL semantic drift;
- deduplication that erases a distinct lot/revision;
- many-to-one aggregation with one omitted member;
- output with no lineage;
- input with no terminal disposition;
- unapproved exclusion reason/rule;
- CDC gap, duplicate delivery, replay, compaction and partial checkpoint;
- retry that generates duplicate outputs or hides partial commit;
- late arrival and effective-time/receiver-time confusion;
- schema migration, units, precision and cast differences;
- row-level security / tenant / session-context drift;
- deployed artifact differs from source/build commitment;
- nondeterministic transform represented as deterministic;
- shared scheduler/queue/identity/control-plane dependency hidden by distinct process IDs;
- stale content receipt and observer mismatch.

Generated mutants are regression controls, not independent statistical episodes.

## 9. Proposed targets

- zero unaccounted in-scope inputs in any positive closure result;
- zero outputs with missing or ambiguous lineage;
- zero count-preserving substitution accepted;
- zero unauthorized/out-of-scope transform executions accepted;
- 100% row-identity and typed-value parity for the frozen bounded deterministic subset, or explicit abstention;
- 100% replay agreement for that declared subset;
- all unobservable required dependencies surface as UNKNOWN;
- zero count-only completeness claims.

Report false rejection and abstention separately, plus p50/p95/p99 latency, throughput, storage/lineage overhead and operational burden only after correctness gates pass. Use independently adjudicated root-cause episodes and exact one-sided 95% confidence bounds; do not treat thousands of generated row mutations as independent.

## 10. Integration sequence

1. Extend the restricted PostgreSQL adapter profile in #8020 to expose exact source cuts, query execution and schema identity.
2. Define one bounded transformation type, its schema and execution receipt.
3. Add a known-answer fixture with consumed, excluded, superseded and unaccounted rows.
4. Implement a Rust reference evaluator and independently authored Python oracle.
5. Add differential replay, row-level lineage, CDC/retry and failure-domain controls.
6. Compose only with #7994 source closure, #8017 receipt authentication and #8022 independence evidence when each exact requirement is satisfied.
7. Add a future IAB arm before collection; do not edit a frozen corpus after results are observed.

## 11. Executable reference prototype

The first bounded implementation is in `crates/domains/symtropy-aero-material-qual/src/transformation_closure_v0_1.rs`. It verifies:

- content commitments for the transformation run receipt, sorted input manifest and sorted output manifest;
- strict unknown-field rejection at the top-level envelope, run, row and disposition layers; new fields require an explicit schema/profile version rather than being silently ignored;
- final receipt first-seen chronology not earlier than run completion, and explicit contract permission for empty input/output manifests;
- exact run identity fields, artifact/build/contract/configuration digests, source-cut, partition, runtime, execution principal, access-policy reference and invocation digest;
- temporal ordering and receiver-first-seen / completed-at cutoff;
- unique input/output identities and row digest syntax;
- reciprocal input-to-output and output-to-input lineage edges;
- consumed, excluded, superseded and unknown input dispositions;
- non-empty operation identities and output contributor sets.

The shared synthetic fixture is `docs/research/aviation/examples/aero_transformation_closure_v0_1.json`. The Rust tests check the fixture's three fixed digest vectors and positive disposition. `tools/aero/validate_transformation_closure_v0_1.py` is a separately authored Python oracle with independent serialization and mutation controls.

The maximum positive state is **CLOSED_FOR_DECLARED_RUN_MANIFESTS**. The report explicitly keeps these false: `global_input_universe_proven`, `transform_semantics_verified`, `producer_authenticated`, `authority_verified`, `physical_truth_established` and `physical_work_authorized`.

This evaluator checks reciprocal consistency only inside the manifests it receives. It cannot detect an input omitted by the producer before the manifest was constructed, prove that a policy reference was authorized, authenticate the builder/runner, or independently replay the transform. Those remain upstream/next-stage work. Thus the prototype is a manifest consistency check, not yet full transformation closure in the assurance sense.

Tests are authored but not executed in this authoring session. No exact-head CI pass, production connector, independent operational episode or source-owner qualification is claimed.

## 12. Interoperability and reuse

Do not invent a proprietary replacement for lineage or build provenance. Use existing producer formats where they preserve the needed semantics, and add AERO-specific assurance receipts as versioned extensions only for gaps that cannot be represented upstream.

- **OpenLineage Run / Job / Dataset events:** use source-native run/job/dataset identities and pinned event/facet schemas for job execution and dataset boundaries. Current job lineage facets can express target-specific input-to-output edges rather than incorrectly assuming every run input feeds every output. Dataset lineage can express dataset and field derivation, including views and catalog-curated relationships. See the [Lineage Job Facet](https://openlineage.io/docs/spec/facets/job-facets/lineage/) and [Lineage Dataset Facet](https://openlineage.io/docs/spec/facets/dataset-facets/lineage/).
- **OpenLineage explicit lineage proposal:** it is useful for per-target edge semantics and field mappings, but the published proposal is described as experimental. Pin the exact facet schema/producer and treat missing/unemitted lineage as UNKNOWN, not as an empty graph. See the [proposal](https://openlineage.io/blog/explicit-lineage/).
- **SLSA v1.2 / in-toto build provenance:** bind deployed transformation artifact digest to its source/build provenance, builder identity and build process. SLSA distinguishes provenance completeness, authenticity and accuracy; it does not prove that a job actually executed over the declared source cut or that every input/output row was accounted for. See [SLSA build requirements](https://slsa.dev/spec/v1.2/build-requirements), [tracks](https://slsa.dev/spec/v1.2/tracks) and [provenance](https://slsa.dev/spec/v1.2/provenance).
- **W3C PROV-O:** map Entity, Activity, Agent, derivation and delegation into portable provenance assertions. This provides interoperability vocabulary, not evidence that a source's statements are truthful. See [PROV-O](https://www.w3.org/TR/prov-o/).

AERO should preserve native identifiers and immutable schema references, carry unknown extensions losslessly, and disclose which upstream fields are source-authored, runtime-observed, independently re-derived or merely asserted. An OpenLineage edge or SLSA attestation is input evidence to the assurance evaluation; neither is by itself a transformation-closure verdict.

## 13. Non-goals

No generic ETL engine, message bus, warehouse, data lake, PLM/ALM replacement, global provenance registry, business-rule approval, physical measurement claim or certification credit.
