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
| **DCSA Port Call 2.0.0** | Vendor-neutral JSON/REST/OpenAPI interface standard for operational information exchange among carriers, terminals, port authorities and service providers; explicit port-call event/timestamp semantics. | Use DCSA identifiers and event semantics as input references when an admitted scenario uses them. Keep the run artifact separate from port-call operational messages. | DCSA message conformance is not physical feasibility, live capacity, accepted berth reservation, navigation clearance or delivered service. Its scope is not a replacement for weekly berth planning or cargo-operation workflows. |
| **SLSA v1.2** | Build and source tracks with provenance and verification requirements at increasing levels of assurance. | Bind the exact engine build and source revision. Later, verify the build attestation against declared expectations instead of trusting a free-form build reference. | A build attestation says how software was produced; it does not prove that a physical model is valid or that its input data are true. |
| **RFC 8785 JCS** | Cross-runtime deterministic JSON serialization for hashing/signing, including recursive property sorting, UTF-16 property ordering and UTF-8 output. | Use a deliberately restricted JCS profile: fixed schema, no floating-point fields and safe integers only. Compare Rust output against an independent Python implementation. | A digest proves byte/content identity under the profile, not signature, issuer identity, authenticity, measurement truth or independent corroboration. |
| **Symtropy #7519 / #7521** | Exact enumerable resource-feasibility and Pareto references for small time-indexed resource portfolios; solver tournament belongs to the existing owner. | Consume exact solver/oracle outputs by reference and preserve per-constraint feasibility. | Do not duplicate the resource oracle or compare solver performance using a different workload or unsupported optimality claim. |
| **Mycelix #5974 / PR #6976** | Cross-owner golden-trace corpus and independent handoff/composition oracle. | Replace synthetic owner-result declarations only after the owner systems emit pinned, separately qualified artifacts. | Passing a synthetic composition corpus is not proof that real owner implementations emitted the declarations. |

### Practical baseline conclusion

The standards landscape already has strong building blocks. The differentiator is not a novel wire format. It is **non-escalating composition**: a source projection remains spatial evidence, a solver report remains a model result, a participant commitment remains a participant-owned commitment, and a decision brief remains a recommendation. One subsystem must never silently promote another subsystem's claim.

## 3. V0.1 coverage and explicit gaps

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
7. **Cross-language JCS generality.** The v0.1 profile is constrained to the schema's ASCII identifiers, fixed properties, arrays and safe integers. Broader string/number coverage requires separate RFC 8785 vectors and independent implementations before the profile expands.

## 4. Benchmark programme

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

## 5. Integration sequence

1. Qualify this contract and the independent canonicalization/disposition checks on the exact PR head.
2. Generate one owner-native Symtropy run-result artifact from a current-main maritime feasibility path; bind the exact run/config/model/capability and source references.
3. Have Mycelix #5974 consume that pinned artifact in place of the corresponding synthetic owner-output declaration, without duplicating its oracle.
4. Add the corresponding Symthaea read-only DecisionBrief reference; require abstention when a mandatory owner artifact is missing, stale, unsupported or conflicting.
5. Add Sol-Atlas source projection artifacts only after its owner-native asset/provenance/validation interfaces are present on a current base.
6. After software qualification, assess independently governed replay datasets and operator-approved read-only pilots. Do not infer field performance from synthetic evidence.

## 6. Sources

- NIST, *IR 8536 — Supply Chain Traceability: Manufacturing Meta-Framework* (September 2026): https://csrc.nist.gov/pubs/ir/8536/final
- W3C, *PROV-O: The PROV Ontology*: https://www.w3.org/TR/prov-o/
- DCSA, *Port Call 2.0.0 — Purpose & Scope*: https://reference.dcsa.org/content/standards/releases/port-call/v2/pc-v2-purpose-and-scope
- SLSA v1.2, *Tracks*: https://slsa.dev/spec/v1.2/tracks
- RFC 8785, *JSON Canonicalization Scheme*: https://www.rfc-editor.org/rfc/rfc8785.html
