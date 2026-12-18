# Oikometry Evidence and Environmental Integration Boundary

**Status:** Design note for the Oikometry/Symtropy boundary  
**Oikometry status:** Separate provisional product; trademark/domain clearance pending  
**Symtropy integration status:** Optional adapter only; no dependency is introduced by this document

## 1. Why the boundary is explicit

Oikometry is a residential environment engineering platform. It owns IFC ingestion, model-bound spatial contracts, accessibility requirements, task-and-motion planning, household preferences, environmental observation records, lifecycle evidence, and requirement/provenance evaluation.

Symtropy remains a general physics and simulation engine. It may provide optional rigid-body simulation and collision/CCD primitives if the exact crate, API, licence, numerical assumptions and matched benchmark results justify adoption.

A physics simulation must not become an authority for:
- IFC schema validity;
- project or national building-code compliance;
- accessibility interpretation;
- environmental/health thresholds;
- structural product qualification;
- instrument calibration;
- occupant comfort or wellbeing claims.

Those claims have separate domain owners and independent evidence requirements.

## 2. Evidence model belongs to Oikometry

Oikometry's model-bound evidence records bind:
- exact IFC source bytes by SHA-256;
- requirement bundle and facts digests;
- evaluator version;
- source artifact and method references;
- uncertainty and calibration metadata;
- full entity/rule coverage;
- explicit outcomes for unsupported or unexecuted stages.

Its verdict vocabulary distinguishes valid, missing, empty, suspect, requirement gaps, non-applicability, defective specifications, reliable nonconformance, and not-evaluated outcomes.

Hash chaining is tamper-evident relative to a retained report, but is not an identity signature. Symtropy outputs can be referenced as derived evidence, but do not establish instrument authenticity or physical conformity.

## 3. Residential IEQ is a separate domain

The ATLAS residential IEQ paper (Building and Environment, 1 October 2026) is a useful external baseline. It integrates Air, Thermal, Lighting and Acoustics domains, uses logarithmic aggregation and Bayesian updates of occupant priorities, and demonstrates its method with 1.5 years of measurements across ten occupied apartments. It reports that acoustics often limited scores and that objective IEQ scores correlated weakly with self-reported satisfaction.

Reference: https://doi.org/10.1016/j.buildenv.2026.114985

Oikometry should keep calibrated physical observations and occupant reports separately queryable. Symtropy's physics engine is not an IEQ measurement, rating or health-assessment system.

## 4. Current optional crate candidates (repository snapshot 18 December 2026)

The public Symtropy manifests and `docs/LICENSING.md` show:

| Crate | Observed version | Declared package licence | Proposed treatment |
|---|---:|---|---|
| `symtropy-math` | 0.2.1 | Apache-2.0 OR MIT | Candidate optional adapter dependency |
| `symtropy-physics` | 0.2.1 | Apache-2.0 OR MIT | Candidate optional adapter dependency |
| `symtropy-bevy-core` | 0.1.1 | Apache-2.0 OR MIT | Only if a Bevy frontend is actually selected |
| `symtropy-bevy` | 0.2.0 | AGPL-3.0-or-later | Exclude from a proprietary Oikometry core unless separately approved/licensed |
| `symtropy-consciousness-physics` | AGPL-3.0-or-later | AGPL-3.0-or-later | Not required by Oikometry |
| `symtropy-robotics-bridge` | AGPL-3.0-or-later | AGPL-3.0-or-later | Do not use without a separate product/licence decision |

This is a snapshot of declared crate metadata, not legal advice or a complete dependency audit. Before distribution, audit the exact resolved crate versions, full transitive dependency graph, license texts, notices, feature flags and the target product's distribution model.

Oikometry should prefer an optional adapter boundary around the reviewed permissive core crates and must remain buildable and verifiable without Symtropy.

## 5. Required matched evaluation before adoption

Compare:
1. Oikometry's native geometric and task/motion implementation;
2. OMPL in a declared SE(2) state space;
3. RVG where exact upstream source, dependencies and licensing permit reproduction;
4. a Symtropy physics adapter for dynamic rigid-body/handling subproblems;
5. an independent geometry oracle for static collision/containment.

Use identical geometry, start/goal poses, collision margins, compute budgets and timeouts. Record preprocessing separately from query time. Report success rate, false collision acceptance, false rejection, path length, angular travel, clearance, p50/p95 time, memory, determinism and oracle disagreement.

Retain Symtropy only if measured results show material benefit on a specific problem class. Do not claim that a physics engine replaces configuration-space planning or accessibility checks.

## 6. Non-goals

- No Symtropy code, runtime dependency, crate manifest or API is changed.
- No residential-design application is added to Symtropy.
- No Mycelix identity, governance or consensus dependency is introduced.
- No claim of SOTA superiority is made.
- No simulation result is labelled as building-code compliance, product safety, accessible design, or occupant wellbeing proof.

## 7. Research sources

- Oikometry's coverage-accounted IFC validation baseline: Lee et al. (2026), https://doi.org/10.3390/buildings16214263
- Residential IEQ baseline: Du et al. (2026), https://doi.org/10.1016/j.buildenv.2026.114985
- buildingSMART IFC 4.3.2.0: https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/index.html
- buildingSMART validation scope: https://technical.buildingsmart.org/services/validation-service/
- Symtropy crate licensing: https://github.com/Luminous-Dynamics/symtropy/blob/main/docs/LICENSING.md

---

This document is a proposal and audit checklist only. It does not alter Symtropy's implementation or establish an Oikometry/Symtropy runtime integration.


## 8. Oikometry Workbench v0.9.1 evidence refinements (18 December 2026)

A separate local Oikometry workbench prototype now demonstrates the following design refinements; these are not changes to Symtropy and are not included as executable code in this documentation-only PR:

- Coverage declarations can be scoped to an exact IFC GlobalId/property or STEP-instance/property. Type-level and legacy entity-type/property declarations are fallback only. A per-entity unsupported/incomplete declaration overrides a broad complete declaration.
- Each entity-rule result records the resolved coverage key and scope. The report verifier reconstructs the entity × rule Cartesian product, rejects duplicate or missing pairs, recomputes verdict/per-rule/hard-gate summaries, checks stage accounting, and binds the run ID and input digests to the hash-chained ledger.
- Numeric minimum/maximum rules require an explicit expected unit. A deliberately limited unit registry uses Decimal conversion for length, area, time, temperature and relative humidity. Unknown units or dimension mismatches fail closed as suspect evidence; unsupported rule units become specification defects. Numeric equality without an explicit interval/tolerance model is rejected.
- Physical IEQ observations and occupant-reported experience remain separate evidence axes. The ATLAS residential IEQ method (Du et al., 2026; DOI 10.1016/j.buildenv.2026.114985) is an external baseline, not a method claimed as original to Oikometry.

The v0.9.1 local workbench records 55 passing Python tests, but the scale benchmark uses synthetic STEP-like inputs (5,994 entities and 89,910 pairs) and does not execute IFC geometry extraction or a production-model accuracy comparison. This is prototype evidence only; it is not a building-code, accessibility, physical product, health or certification conclusion.

Reference: https://doi.org/10.3390/buildings16214263


## 9. Oikometry Workbench v0.10.0: streaming evidence (18 December 2026)

The independent Oikometry v0.10.0 workbench adds a disk-backed NDJSON evaluator and incremental stream verifier. It writes an ordered entity manifest, one evaluation row per entity-rule pair, hard-gate blocker rows, a manifest, and a hash-chained run/batch event file.

The streaming verifier reads events and result rows incrementally. It reconstructs the entity × rule sequence, checks the full Cartesian coverage, validates canonical result/batch digests, re-computes verdict/fact-coverage/per-rule summaries, and rejects tampered/trailing rows, path traversal, and symlinked stream artifacts. The manifest distinguishes `results_sha256` (canonical JSON-array result digest, identical to the in-memory evaluator) from `evaluations_file_sha256` (SHA-256 of the literal NDJSON bytes); both are bound into the completion event.

Synthetic matched fixture:
- 5,994 indexed STEP-like records × 15 rules = 89,910 pairs.
- In-memory median evaluate+verify: 2.265 seconds; streaming: 2.188 seconds, in two timed runs after warm-up.
- Traced evaluator allocation: 114,383,789 bytes in-memory versus 41,483 bytes streaming, approximately 99.964% lower in this fixture.
- Identical result digest; both modes independently verified; zero dropped pairs.

The timing and allocation values are local synthetic microbenchmark results, not production IFC performance or accuracy claims. The traced memory figure excludes the shared in-memory semantic index and measures evaluator allocation only; Oikometry does not yet stream IFC parsing/indexing from disk. The stream hash chain is unsigned.

The v0.10.0 workbench records 69 passing Python tests. IFC geometry extraction, official buildingSMART/IDS validation, physical room and occupant trials, and matched OMPL/RVG comparisons remain unexecuted.

The independent workbench release package is available from the conversation artifact; no Oikometry source code or runtime dependency is added to Symtropy by this documentation PR.


A separate streaming-only stress probe evaluated 5,994 synthetic indexed entities × 100 rules = 599,400 pairs in 13.232 seconds total (6.490 s evaluation + 6.741 s verification), approximately 45,301 pairs/s including verification. Coverage was closed with zero dropped pairs; the temporary output bundle occupied 237,373,886 bytes. No equivalent in-memory result matrix was created, so this is not a matched speed comparison. It demonstrates only that the disk-backed stream path can evaluate and verify a larger synthetic matrix without materializing all result-row dictionaries.


## 10. Oikometry v0.11.1: limited IFC extrusion geometry and scalar metrics (18 December 2026)

A separate local Oikometry workbench now adds a deliberately narrow IFC4X3_ADD2 geometry subset:
- selected IfcProduct placement chains using IfcLocalPlacement / IfcAxis2Placement3D;
- IfcExtrudedAreaSolid with IfcRectangleProfileDef or IfcArbitraryClosedProfileDef whose outer boundary is a simple closed 2D IfcPolyline;
- product/solid transform composition and SI metre normalization;
- fail-closed statuses for invalid, partial, and unsupported representation cases;
- conservative AABB and convex XY projection output;
- per-solid profile-area and swept-volume scalars.

For supported simple extrusions, profile area is computed from the source rectangle dimensions or polygon shoelace area. Swept volume is profile area multiplied by the absolute displacement component normal to the profile plane. For an oblique extrusion, the local-Z component of the normalized ExtrudedDirection is used. A product-level total is only the sum of individual solid volumes; no Boolean union, material intersection or overlap subtraction is performed.

Local qualification snapshot:
- 93 Python tests passed; Python compile and geometry/evidence/stream schema checks passed.
- Seven synthetic fixture products: four approximate extractions, one partial, two not evaluated, zero invalid.
- Five runs × 1,000 generated rectangle extrusions: 5,000/5,000 Shapely convex-projection agreements and 5,000/5,000 generator-known scalar metric agreements. Median extraction was 0.226 seconds per 1,000 products (~4,419 products/second) in this environment.
- CLI returns exit code 3 for partial output by default and 0 only when the caller explicitly supplies the allow-partial flag.

This remains a synthetic, declared-subset result. It is not an IfcOpenShell comparison, production IFC geometry result, full IFC geometry implementation, official IFC schema/EXPRESS validation, room-boundary model, accessibility decision, code-compliance or physical-performance claim. Unsupported representations remain visible as not evaluated. The source workbench is not part of the Symtropy repository; this PR documents only the optional integration boundary and its research status.


## 11. Oikometry v0.12.0: geometry-to-evidence integration (18 December 2026)

The separate local Oikometry Workbench v0.12.0 connects the qualified v0.11.1 geometry report to the coverage-accounted requirement evaluator. The new bridge validates:
- exact IFC model SHA-256 and IFC4X3_ADD2 schema binding;
- geometry backend identity/version;
- exact candidate product set and matching STEP id, GlobalId and IFC type;
- recomputed per-product extraction status counts and overall report status;
- exact raw geometry-report bytes via a registered geometry-report artifact digest.

It maps categorical extraction status and supported numeric model-derived facts (AABB dimensions, convex plan-envelope area, per-solid profile-area sum and swept-volume sum) into the evidence bundle. Numeric facts do not receive fabricated zero uncertainty: threshold evaluations remain SUSPECT / UNCERTAINTY_NOT_QUANTIFIED until a separately justified uncertainty/tolerance model is provided. Incomplete numeric extraction remains NOT_EVALUATED.

The final evidence report now includes geometry-stage candidate, unidentified, eligible, extracted, partial, not-evaluated, invalid, processed, failed, unsupported and excluded counts. The report verifier recomputes the count relationships, binds the geometry stage to the exact source model digest and rejects invalid status/count derivations.

Synthetic end-to-end fixture:
- 50 indexed STEP entities × 3 rules = 150 entity-rule pairs.
- 7 geometry candidates: 4 approximate, 1 partial, 2 not evaluated, 0 invalid; 43 entities excluded.
- zero dropped pairs; evidence report self-verification and v0.12 report schema passed.
- the explicit complete-subset rule marks the single partial wall NONCONFORMING; four extracted wall volume facts remain SUSPECT without uncertainty; one partial wall volume remains NOT_EVALUATED.

The v0.12.0 local workbench records 106 passing Python tests. The installed console entry points were executed; installed CLI output matched the Python-wrapper output byte-for-byte. The geometry report, geometry-bound evidence report, requirements fixture and stream manifest passed their JSON Schemas. A separate streaming CLI fixture evaluated 72 pairs, dropped zero, and passed incremental stream verification.

This is a synthetic declared-subset result, not full IFC geometry, official schema/EXPRESS validation, accessibility or building-code compliance, physical product qualification or environmental/human performance evidence.


## 12. Oikometry v0.12.2: independent corpus report verification (18 December 2026)

The separate Oikometry Workbench v0.12.2 adds a standalone corpus-report verifier command. It checks exact manifest bytes and digest, record ordering/count, each output row's source-manifest identity/path/hash/licence/rights/source/split/tags, rights-gate outcomes, status-count reconstruction, closed coverage, run ID and canonical result digest. The corpus preflight command verifies its generated report before writing it.

Local qualification:
- 122 Python tests passed.
- Positive report-verification CLI and negative metadata-rebinding/coverage/status/digest/rights-gate tamper cases passed.
- Synthetic smoke report independently verified as CORPUS_REPORT_VERIFIED; 1/1 record retained, zero dropped, status PARTIAL_GEOMETRY.
- Editable package install and four console entrypoints passed using locally available build tooling.

This verifier establishes internal consistency and tamper evidence relative to retained manifest/report artifacts. It is not a digital signature, author authentication, legal-rights determination or independent re-execution of every IFC operation.

### Corpus sources under consideration

The Oikometry corpus-curation plan now separates:
- buildingSMART sample/test files for focused schema/representation examples;
- IfcOpenShell regression files for adversarial geometry and known failure modes;
- IFC-Bench's authored model/semantic QA pool, preserving each source model's own licence;
- the June 2026 Zenodo catalogue entry describing 73,303 procedurally generated IFC4 residential models (scale corpus, not an authored-production substitute);
- a separate OBJ-derived collection of 884,008 construction objects for object-level geometry only.

No external corpus files have been downloaded or redistributed in v0.12.2. The active manifest contains one internal synthetic smoke model only. Per-file licence review and split manifests are required before external model use.

The v0.12.2 local workbench records 122 passing Python tests. The source package has not been added as executable code or runtime dependency to Symtropy; this PR remains documentation-only.


## 13. Oikometry Workbench v0.13.0: IfcOpenShell adapter hardening (18 December 2026)

The separate Oikometry v0.13.0 workbench hardens its optional IfcOpenShell geometry diagnostic boundary:

- The optional dependency is pinned to `ifcopenshell==0.9.0.post1`; runtime version drift is rejected.
- The adapter uses the geometry iterator with explicit `use-world-coords=True` and `convert-back-units=False`.
- Geometry coordinates are already in SI metres under this setting. The IFC project-unit conversion factor is retained as metadata and is **not** multiplied into the returned vertices. This avoids corrupting millimetre-based models.
- Every selected candidate receives one result row, including iterator omissions, unavailable entity types, malformed mesh buffers, and missing/duplicate GlobalIds.
- Backend parser schema support is distinct from Oikometry qualification. The Oikometry-qualified schema set remains empty; the API fails closed by default and diagnostic runs require explicit unqualified opt-in.
- Diagnostic output contains GlobalId/STEP id, entity type, vertex/triangle counts, and a world-space AABB only. It does not establish exact BRep, volume, room-boundary, clearance, collision-safety, accessibility, or building-code results.

Local software qualification: 141 Python tests pass, including 19 fake-API adapter test cases. The clean-extracted package replay also passed all 141 tests, compile checks, editable installation, five console-entrypoint checks, ten JSON Schema definitions, and geometry/evidence/corpus report validation. The synthetic geometry-to-evidence path retained 150 entity-rule pairs with zero dropped; the corpus smoke run retained 1/1 records with zero dropped.

**Important limitation:** IfcOpenShell was not installed in the execution environment. No native geometry run, differential comparison, external corpus accuracy, or production throughput is claimed. The fake-API tests validate Oikometry's adapter boundary, settings, unit handling and coverage accounting; they do not validate the native geometry kernel.

This work remains separate from Symtropy. No Symtropy source code, crate manifest, runtime dependency or public API is changed by this documentation-only PR. Full adapter contract: `docs/36-ifcopenshell-adapter-contract-v0.13.md` in the Oikometry workbench artifact.
