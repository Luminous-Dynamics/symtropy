# Maritime Run Evidence — interoperability and benchmark crosswalk

**Date:** 18 December 2026  
**Status:** research note for Symtropy PR #8213 / issue #4276  
**Evidence class:** standards crosswalk and proposed software benchmarks; not field validation

## 1. Positioning

The Symtropy maritime run-evidence adapter should not become another simulator, event ledger, GIS, identity system, provider registry, or generic provenance ontology. It should bind a model-run result to exact owner-native inputs, outputs, applicability and limitations, then make that bounded claim portable to independent consumers.

The current v0.1 crate provides a strict typed result contract, a deterministic disposition reducer, a read-only validator CLI and a cross-language digest check. Its positive fixture is synthetic. It does not yet emit a result from a real maritime solver path.

## 2. Existing standards and systems

| External baseline | What it already provides | Symtropy relationship | What must not be claimed |
|---|---|---|---|
| **NIST IR 8536 (September 2026)** | Industry-neutral manufacturing supply-chain traceability meta-framework: linked and temporally ordered provenance, cryptographically verifiable links, templates/tailoring, decentralized exchange and selective disclosure. | Reuse its structural traceability principles for the lineage around a run; map domain objects to its shareable provenance concepts. | Do not call the v0.1 artifact NIST IR 8536 conformant. No NIST mapping or implementation assessment has yet been completed. |
| **W3C PROV-O** | Interoperable provenance model with Entity, Activity and Agent as foundational classes; domain vocabularies can specialize it. | Map source/run/result/build references to entities, model execution to an activity and the responsible engine/operator to an agent in a future adapter. | Do not create a competing universal provenance ontology or equate an asserted agent string with authenticated identity. |
| **DCSA Port Call 2.0.0** | Vendor-neutral JSON/REST/OpenAPI interface standard for operational information exchange, with a formal publisher/subscriber conformance suite, timestamp and move-forecast scenarios, schema/response checks and custom event-field validations. | Consume the exact DCSA role/version/scenario conformance receipt and preserve E-R-P-A timestamps; add only cross-owner run/authority claim-boundary tests. | DCSA message conformance is not physical feasibility, live capacity, accepted berth reservation, navigation clearance or delivered service. Port Call scope does not replace weekly berth planning or cargo-operation workflows. |
| **SLSA v1.2** | Build and source tracks with provenance and verification requirements at increasing levels of assurance. | Bind the exact engine build and source revision. Later, verify the build attestation against declared expectations instead of trusting a free-form build reference. | A build attestation says how software was produced; it does not prove that a physical model is valid or that its input data are true. |
| **RFC 8785 JCS** | Cross-runtime deterministic JSON serialization for hashing/signing, including recursive property sorting, UTF-16 property ordering and UTF-8 output. | Use a deliberately restricted JCS profile: fixed schema, no floating-point fields and safe integers only. Compare Rust output against an independent Python implementation. | A digest proves byte/content identity under the profile, not signature, issuer identity, authenticity, measurement truth or independent corroboration. |
| **Symtropy #7519 / #7521** | Exact enumerable resource-feasibility and Pareto references for small time-indexed resource portfolios; solver tournament belongs to the existing owner. | Consume exact solver/oracle outputs by reference and preserve per-constraint feasibility. | Do not duplicate the resource oracle or compare solver performance using a different workload or unsupported optimality claim. |
| **Mycelix #5974 / PR #6976** | Cross-owner golden-trace corpus and independent handoff/composition oracle. | Replace synthetic owner-result declarations only after the owner systems emit pinned, separately qualified artifacts. | Passing a synthetic composition corpus is not proof that real owner implementations emitted the declarations. |

### Practical baseline conclusion

The standards landscape already has strong building blocks. The differentiator is not a novel wire format. It is **non-escalating composition**: a source projection remains spatial evidence, a solver report remains a model result, a participant commitment remains a participant-owned commitment, and a decision brief remains a recommendation. One subsystem must never silently promote another subsystem's claim.

## 3. Executable comparison: NIST IR 8536 reference implementation v0.3.1

The NIST NCCoE announced the public reference implementation on 16 December 2026. The GitHub repository's latest published release is v0.3.1 (14 August 2026); NIST describes the implementation as a research/laboratory MVP, intended for experimentation rather than production deployment.

### What the NIST reference implementation already does

- Three example ecosystems: microelectronics manufacturer (ME-001), OT integrator (OT-001), and critical-infrastructure acquirer (CI-001).
- Five event classes: Make, Ship, Receive, Assemble and Employ, linked into a multi-ecosystem example trace.
- A shared traceability-record model with record identity, event-occurrence time, event-recorded time, organization/subunit and event type.
- Traceability links with a resource URL, parameter block and resource hash; supplemental links for external documents and evidence.
- Python/Pydantic example models and FastAPI endpoints; interchangeable JSON text-file and CouchDB storage backends.
- Hash verification by recomputing SHA-256 over the exact stored serialized bytes when records are fetched.

Primary implementation locations:
- [NIST reference README](https://github.com/usnistgov/ir8536-reference-implementation/blob/main/README.md)
- [Data model and class structure](https://github.com/usnistgov/ir8536-reference-implementation/blob/main/docs/data-model-and-class-structure.md)
- [Technical details and governance](https://github.com/usnistgov/ir8536-reference-implementation/blob/main/docs/technical-details-and-governance.md)
- [Pydantic event models](https://github.com/usnistgov/ir8536-reference-implementation/blob/main/code/ecosystem/ecosystem_models.py)
- [Text-file backend](https://github.com/usnistgov/ir8536-reference-implementation/blob/main/code/ecosystem/router_text_based.py)
- [Test plan](https://github.com/usnistgov/ir8536-reference-implementation/blob/main/TESTPLAN.md)
- [Published releases](https://github.com/usnistgov/ir8536-reference-implementation/releases)

### What the current implementation does not yet demonstrate

These are scope observations from the current public code and documentation, not claims that the NIST meta-framework itself lacks the corresponding concepts:

- The event model provides a useful shared superclass and event-specific subclasses, but event-specific payloads include flexible key/value data blocks rather than a domain-independent physical model-run contract.
- The pretend_validate_record function in the text backend explicitly marks substantive validation as unfinished; it checks the event type and leaves additional validation as a placeholder.
- The text backend's fetch-all endpoint warns that it should probably be removed in production.
- The link creator currently populates the resource URL and resource hash; the conceptual accessHash mechanism discussed in the data-model documentation is not emitted by that function.
- The public test plan describes manually running the examples and dashboard and comparing results to README output. The inspected public main tree at commit 3473784a95161ecd9f79cd17dca9e080b860d038 contains TESTPLAN.md but no tests/ directory or GitHub Actions workflow. It does not document a frozen automated adversarial corpus, property-based tests, cross-language canonicalization vectors, or p50/p95/p99 performance results.
- The backend hashes the exact serialized bytes it stores. The JCS profile in this PR is a separate canonical content identity for the typed run-evidence payload; do not rewrite or reinterpret a NIST resource hash as a JCS digest.



NIST implementation snapshot used for this comparison: [main at 3473784a95161ecd9f79cd17dca9e080b860d038](https://github.com/usnistgov/ir8536-reference-implementation/tree/3473784a95161ecd9f79cd17dca9e080b860d038). NIST's 16 December 2026 announcement describes the public RI as a laboratory tool for research, prototyping and experimentation; the README likewise labels it an early-stage, non-production MVP.

### Executable DCSA comparator: Port Call 2.0.0 conformance

The DCSA Port Call 2.0.0 conformance framework supplies a much closer operational-protocol comparator than generic HTTP/OpenAPI support. The official implementation guide points adopters to DCSA's Port Call reference implementation, periodic conformance framework, sandbox and published scenario/validation catalogue. Publisher and subscriber roles are distinct: publishers implement GET /events; subscribers implement POST /events.

The published Port Call 2.0.0 conformance scenarios specify:

| Role / direction | Scenario | Required evidence checks |
|---|---|---|
| Event publisher | Supply filter parameters and GET events containing timestamp data | At least one event; correct timestamp/classifierCode and timestamp/serviceDateTime; endpoint, response and schema validations |
| Event publisher | Supply filter parameters and GET events containing move forecasts | At least one event; correct moveForecasts use with a restow, load or discharge unit structure and applicable nested unit attributes |
| Event subscriber | POST timestamp event to registered callback | At least one event delivered to sandbox; same timestamp-specific custom validations as publisher |
| Event subscriber | POST move-forecast event to registered callback | At least one event delivered to sandbox; same move-forecast custom validations as publisher |

The scenario catalogue includes default URL/response/schema checks and custom field checks. For move-forecast payloads, conditional checks inspect the load/discharge/restow unit objects and their nested total, laden, empty, plugged-reefer, out-of-gauge, and 20/40/45-foot size-unit fields where those objects are present. DCSA's certification guide says certification is limited to the exact full standard version, role and module (where applicable); passing does not certify the entire product or its live production deployment.

The Port Call standard also has a defined semantic scope. It standardizes operational event exchange beginning with communicated operational ETA at berth before reaching the Pilot Boarding Place and Berth; weekly berth planning and cargo-operation communications are parallel processes outside this standard's scope. Its E-R-P-A pattern distinguishes Estimated, Requested, Planned and Actual event times. A Planned time is the provider's confirmation of a requested time, while Actual is the execution of the planned event. These states must not be conflated. DCSA's 2026.Q1 Vessel Journey blueprint also states that move forecasts support planning during the port-call window and do not cover the exchange of official or binding information about final moves to be performed. A move forecast is therefore not a final cargo instruction or proof of cargo execution.

#### What Luminous should consume and what it must add

1. **Do not duplicate the DCSA protocol suite.** A future adapter should consume relevant Port Call v2.0.0 event payloads and the exact DCSA conformance result for its publisher/subscriber role. DCSA remains the owner of Port Call message schemas and scenario semantics.
2. **Preserve role/version/scope.** A conformance receipt must bind Port Call 2.0.0, the exact publisher or subscriber role, selected scenario suite, and tested endpoint/implementation revision. A passing publisher suite does not imply subscriber conformance.
3. **Preserve E-R-P-A.** Do not map Estimated, Requested, Planned and Actual into one timestamp or generic confirmed flag. Event occurrence, message publication, receiver retrieval and later correction remain separate temporal facts.
4. **Do not infer physical or contractual outcomes.** Successful event exchange is not proof that a berth is physically available, that a pilot/tug/shore-power resource has capacity, that a provider accepted an obligation, or that cargo/service was delivered.
5. **Add a Luminous-specific composition challenge.** Take DCSA-conformant timestamp and move-forecast events plus a Symtropy run-evidence record. Freeze positive controls for each GET/POST role and for timestamp/move-forecast payloads. Add hard negatives for missing classifierCode, missing serviceDateTime, wrong event timestamp phase, a Planned time misread as Actual, moveForecasts total-unit mismatch, missing/invalid nested size-unit counts, and duplicate/out-of-order event correction. Independently mutate the model/config digest, resource-capacity result, source currentness and Mycelix commitment state. The composed consumer must preserve the DCSA conformance result while downgrading only unsupported model/authority/service claims. A conformant event must never make a nonconformant or unsupported solver result feasible.

Proposed matched benchmark dimensions: publisher/subscriber scenario coverage; default and custom validation parity; role/version/suite binding; timestamp phase preservation and correction handling; event replay/idempotency at the consuming boundary; schema mutation rejection; cross-owner claim-escalation false-positive rate; and p50/p95/p99 exchange and verification latency. Do not claim DCSA conformance for the Symtropy run-evidence crate: it does not currently implement Port Call endpoints or emit DCSA conformance certificates.

### The appropriate division of labour

| Layer | NIST IR 8536 reference | Symtropy / Mycelix / Symthaea contribution |
|---|---|---|
| Cross-ecosystem event chain | Make → Ship → Receive → Assemble → Employ; predecessor references and trace-back | Preserve NIST records and links as owner-native provenance inputs; do not create another generic event store |
| Record integrity | Resource hash detects byte changes on retrieval | Bind exact NIST link/hash values as external evidence references; keep the run-evidence digest a distinct, versioned content identity |
| Source and issuer trust | Framework describes signatures, access control and ecosystem governance; reference MVP is illustrative | Consume owner-qualified identity, rights, revocation and signature verification; do not treat a hash or repository URL as issuer authentication |
| Model-run evidence | Not the target of the generic event model | Bind exact scenario, model/build/capability, per-constraint outcomes, unsupported physics and claim ceiling |
| Operational resource authority | Traceability events document lifecycle assertions | Mycelix remains authority/commitment owner; offer, reservation, execution and observed delivery remain distinct |
| Independent decision support | Not a cognitive decision engine | Symthaea consumes the pinned run/source references, preserves unknowns and abstains when evidence is incomplete |

The key improvement is a specialized **typed model-run evidence envelope attached to owner-native provenance**, not a replacement for the NIST traceability chain. A later adapter should preserve the NIST record's exact byte hash and access mechanism as supplied, while separately carrying the run evidence's own schema ID/version, canonical digest, source ancestry and model claim ceiling.

### Matched benchmark proposal against NIST RI

Compare the same three-ecosystem event chain, not unrelated synthetic cases:

1. **Round-trip and integrity:** create, retrieve and trace back the Make/Ship/Receive/Assemble/Employ chain; check byte-exact hash verification, missing-link handling and altered-record rejection.
2. **Schema/input attacks:** unknown event type, missing mandatory event fields, malformed predecessor links, duplicate record IDs, wrong resource hash, altered link parameters and invalid timestamp forms. Preserve positive controls; rejecting all inputs is not a pass.
3. **Temporal semantics:** preserve event-occurrence time separately from record-recorded time; test delayed, out-of-order and corrected records without rewriting an earlier as-known-at view.
4. **Authorization:** distinguish URL reachability, access-token validity, organization authority, subject/resource/purpose scope and revoked authority. A valid hash is not proof of signer authority.
5. **Cross-backend parity:** run the same workload through the text-file and CouchDB backends; compare event meaning and link retrieval, while retaining the backend's exact stored-byte hash semantics.
6. **Cross-owner model-result composition:** attach one pinned Symtropy run result and verify that it cannot upgrade a NIST traceability record into physical qualification, provider commitment or service delivery.

Report separate measures: false accepted malformed links, false hash acceptance, duplicate record/edge rate, replay and revision errors, unauthorized disclosure, temporal reconstruction parity, backend parity, and p50/p95/p99 latency/storage. The NIST test plan documents manual example execution; quantitative baselines must be measured before any superiority claim is made.

## 4. V0.1 coverage and explicit gaps

A current-main Symtropy repository tree audit on 18 December 2026 found no path named for maritime, port-call, berth or resource-oracle work. The generic luminous-sim-core report is not a qualified maritime run-result producer. The exact resource oracle in #7519 / draft PR #7521 remains unmerged and based on an older main. This explains why v0.1 is a contract/validator with a synthetic fixture rather than an owner-produced maritime simulation output. The missing producer is an explicit integration dependency, not hidden by this adapter.

The current crate binds:

- exact repository, commit, path, SHA-256 and schema references;
- scenario, configuration, execution-window and parameter-profile references;
- engine build and capability-profile references;
- source artifact references and SE-SEM quantity references;
- per-constraint profile/result references and typed outcomes;
- declared model applicability and unsupported-physics references;
- a fixed no-action-authority claim ceiling;
- deterministic JCS-subset bytes and SHA-256 content identity.

The following remain deliberately external or incomplete:

1. **Issuer and signer authentication.** Repository/path/digest identifies content; it does not establish who issued or authorized the content. Use the relevant owner trust/identity layer and signed attestations.
2. **Time semantics and knowledge cutoffs.** The execution-window reference is an opaque exact reference. Its timestamp meaning, clock uncertainty, source availability and as-of reconstruction remain with the temporal/source owners.
3. **Dependency and common-mode closure.** Source ancestry and correlated dependencies must be consumed from Mycelix owner-native dependency outputs. A model report cannot declare itself independent.
4. **Physical model validity.** The adapter records the declared capability/applicability envelope; it does not independently validate the model or prove real-world accuracy.
5. **External effects.** No dispatch, reservation, booking, mutation, operator authorization or physical command is performed.
6. **Actual owner-produced artifacts.** The current fixture uses fictitious commits and digests. It is a synthetic positive control only.
7. **NIST TraceabilityLink adapter.** V0.1 ArtifactRef is a Git-repository locator (owner/repository/commit/path/digest). It does not yet encode a NIST resource URL plus parameter block. A later adapter must preserve the NIST record's original resource hash and retrieval semantics without copying access tokens or treating the NIST hash as a JCS digest.
8. **Cross-language JCS generality.** The v0.1 profile is constrained to the schema's ASCII identifiers, fixed properties, arrays and safe integers. Broader string/number coverage requires separate RFC 8785 vectors and independent implementations before the profile expands.

## 5. Benchmark programme

Report distinct dimensions. Do not collapse the result into one readiness or trust score.

| Benchmark | Proposed gate | Baseline / comparison |
|---|---|---|
| Schema and semantic conformance | 100% agreement among JSON Schema, Rust validator and independent references on the frozen corpus. Unknown fields and malformed/trailing input reject. | Separate Rust and Python implementations; later add Go consumer parity. |
| Canonicalization | Byte-identical Rust/Python digests for all admitted values; exact RFC 8785 vectors for the supported profile; deterministic output across repeated runs. | RFC 8785 test vectors and independent runtime output. |
| Claim non-escalation | Zero UNKNOWN, UNSUPPORTED, NOT_EVALUATED, stale, conflicting or out-of-envelope cases promoted to model-feasible. | Frozen hard negatives and mutation testing. |
| Constraint correctness | Zero false model-feasible outcomes on the frozen hard-negative set; every definitive outcome has an exact result reference. | Independent hand-authored oracle for enumerable cases. |
| Positive utility | Positive controls must remain accepted; report accepted-positive coverage and abstention rate alongside false-feasible rate. | Prevent the trivial strategy of rejecting every input. |
| Evidence integrity | 100% exact source/build/configuration/capability/schema reference binding; zero path traversal, digest-shape or revision-substitution acceptance. | Mutated commit/path/digest/owner/schema corpus. |
| Unsupported-physics handling | Every unsupported phenomenon maps to known affected constraints; no affected constraint can be marked definitive. | Unknown, missing and contradictory model-capability cases. |
| Portability | Independent verifier reconstructs the same disposition and content digest from the serialized artifact. | Rust producer, Python reference, later Go verifier. |
| Runtime cost | Publish p50/p95/p99 validation and digest latency, memory, bytes and dependency count at 1 / 10 / 100 / 1,000 constraints and 1 / 10 / 100 source references. | Same pinned hardware/toolchain and exact fixture generator. |
| Integration cost | Measure adapter implementation and maintenance effort for a new source, model and consumer without custom forks. | DCSA/PROV-O/SLSA owner adapters, not a new universal schema. |

### Statistical discipline

A target of zero false-feasible outputs on 3,000 frozen hard negatives is a software conformance target. If the cases were independent and representative, zero failures in 3,000 would give a one-sided 95% binomial upper bound close to 0.1%; synthetic fixtures are not representative field samples, so this bound must not be presented as operational reliability.

For any public baseline comparison, publish the workload, source/case manifests, hardware, toolchain, run count, confidence intervals, evaluator version and exact artifact digests. Compare solver performance only under the #7519/#3683 owner tournament with matched constraints and valid bounds.

## 6. Integration sequence

1. Qualify this contract and the independent canonicalization/disposition checks on the exact PR head.
2. Generate one owner-native Symtropy run-result artifact from a current-main maritime feasibility path; bind the exact run/config/model/capability and source references.
3. Have Mycelix #5974 consume that pinned artifact in place of the corresponding synthetic owner-output declaration, without duplicating its oracle.
4. Add the corresponding Symthaea read-only DecisionBrief reference; require abstention when a mandatory owner artifact is missing, stale, unsupported or conflicting.
5. Add Sol-Atlas source projection artifacts only after its owner-native asset/provenance/validation interfaces are present on a current base.
6. After software qualification, assess independently governed replay datasets and operator-approved read-only pilots. Do not infer field performance from synthetic evidence.

## 7. Sources

- NIST, *IR 8536 — Supply Chain Traceability: Manufacturing Meta-Framework* (September 2026): https://csrc.nist.gov/pubs/ir/8536/final
- NIST NCCoE announcement of the public reference implementation (16 December 2026): https://www.nccoe.nist.gov/news-insights/nist-open-source-reference-implementation-supply-chain-traceability-meta-framework
- NIST IR 8536 reference implementation, release v0.3.1 (14 August 2026): https://github.com/usnistgov/ir8536-reference-implementation/releases/tag/v0.3.1
- NIST reference implementation test plan: https://github.com/usnistgov/ir8536-reference-implementation/blob/main/TESTPLAN.md
- NIST reference implementation source: https://github.com/usnistgov/ir8536-reference-implementation/tree/main/code/ecosystem
- W3C, *PROV-O: The PROV Ontology*: https://www.w3.org/TR/prov-o/
- DCSA, *Port Call 2.0.0 — Purpose & Scope*: https://reference.dcsa.org/content/standards/releases/port-call/v2/pc-v2-purpose-and-scope
- DCSA, *Industry Blueprint 2026.Q1 — Vessel Journey*: https://reference.dcsa.org/content/standards/industry-blueprint/current/industry-blueprint-vessel-journey
- DCSA, *Port Call 2.0.0 — Implementation Guide*: https://reference.dcsa.org/content/standards/releases/port-call/v2/pc-v2-implementation-guide
- DCSA, *Port Call 2.0.0 — Conformance Scenarios and Validations*: https://reference.dcsa.org/content/standards/releases/port-call/v2/pc-v2-conformance-scenarios
- DCSA, *Conformance framework scope and certification*: https://reference.dcsa.org/content/standards/guidelines/conformance
- SLSA v1.2, *Tracks*: https://slsa.dev/spec/v1.2/tracks
- RFC 8785, *JSON Canonicalization Scheme*: https://www.rfc-editor.org/rfc/rfc8785.html
