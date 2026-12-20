# LITHOS — Independent Geometry Kernel Conformance v0.2

**Programme:** GEOM-001  
**Status:** evaluation protocol; no LITHOS B-rep adapter or kernel result claimed  
**Snapshot:** 2026-12-20

## 1. Decision

LITHOS should not build its own general-purpose B-rep kernel inside `symtropy-architecture`. It should own architectural semantics, rule provenance, candidate identity, geometry intent and qualification policy, while a specialist kernel owns geometric construction and topology.

A geometry adapter must be thin enough that the independent benchmark is testing the kernel, not a second hidden geometry implementation inside the adapter.

The first candidate set is deliberately plural:

- `cadr` 0.6.5 — pure-Rust B-rep/NURBS/constraint kernel; promising Rust-native candidate, but not yet recorded as a passing adapter in the benchmark snapshot.
- `cadrs` 0.2.12 — a separate project from `cadr`; it appears in the independent B-rep suite snapshot.
- Open CASCADE 8.0.2 — mature external reference candidate, also listed in the suite.
- Other suite-listed backends such as `springrep` and `next.BREP` can inform comparison, license review and adapter design even if they are not selected as LITHOS runtime dependencies.

The naming distinction matters: **`cadr` and `cadrs` are different projects.** A benchmark score for `cadrs` must not be attributed to `cadr`.

## 2. External benchmark baseline

B-rep Conformance 3.1.0 publishes 5,217 common cases and a strict geometric tolerance of 1e-7 mm. The suite reports both a strict pass rate and looser-tolerance results, along with an adapter-declared feature surface. Snapshot retrieved on 2026-12-20:

| Backend listed by the suite | Version | Strict 1e-7 mm pass | Displayed speed |
|---|---:|---:|---:|
| next.BREP | 0.40.0 | 99.6% | 45.9 ms |
| springrep | 2.4.0 | 99.0% | 11.3 ms |
| kentron | 0.24.1 | 94.1% | 16.5 ms |
| cadrs | 0.2.12 | 90.6% | 9.38 ms |
| Open CASCADE | 8.0.2 | 71.5% | 67.7 ms |
| SolidCraft | 0.67.1 | 70.8% | 526 ms |

These figures are an external point-in-time benchmark report, not LITHOS measurements or endorsements. They are only as comparable as each backend's declared suite support and adapter implementation. The “displayed speed” column is reproduced from the leaderboard and must not be interpreted as whole-project modeling throughput or a user-facing SLA.

Public references:
- Suite: https://springcraft-ai.github.io/brep-conformance/
- Suite 3.1 contract/tolerance: https://springcraft-ai.github.io/brep-conformance/docs/
- `cadr` release: https://crates.io/crates/cadr
- `cadrs` source: https://github.com/netrondev/cadrs

## 3. Tolerance semantics

The suite's 1e-7 mm strict tolerance is a numerical-kernel conformance threshold. It is not:
- a stone survey accuracy target;
- a scanner-registration uncertainty;
- a fabrication machine tolerance;
- a joint installation tolerance;
- a structural design margin.

LITHOS must preserve at least three distinct values:

1. **Kernel tolerance:** internal numerical tolerance used by the CAD/B-rep backend.
2. **Capture uncertainty:** scanner accuracy, point-cloud registration residual, mesh approximation and coordinate-frame uncertainty.
3. **Use-specific tolerance:** cut, anchor, bedding, assembly, installation and inspection tolerance declared by the relevant process/discipline.

Never coerce one into another. A kernel can pass a 1e-7 mm mathematical conformance case while the underlying scan has millimetre-level uncertainty. Conversely, a fabrication tolerance cannot be used to excuse a topological kernel failure.

## 4. Geometry adapter contract

The first adapter exposes only operations required by the Great Archive integration spike:

### Construction and topology
- axis-aligned and oriented planes;
- line, arc, circle and supported NURBS curve/surface construction;
- extrude, revolve, sweep and loft where the chosen kernel supports them;
- solid/face/edge/vertex identity and adjacency queries;
- shell, offset, fillet and chamfer with explicit unsupported/failure outcomes;
- Boolean union, difference and intersection;
- section curves and planar intersection;
- volume, area, bounding box and centroid queries;
- mesh tessellation with a declared chordal/angular deflection and source B-rep reference;
- STEP import/export for the declared supported exchange subset.

### Required result envelope

Each call must record:
- operation ID and semantic request version;
- backend name/version/build digest;
- adapter name/version/build digest;
- ordered input artifact IDs and SHA-256 digests;
- input/output units and coordinate frame;
- kernel tolerance and requested approximation tolerance;
- parameters and deterministic seed if applicable;
- output artifact reference and digest;
- topology/validity report;
- unsupported feature identifiers;
- diagnostics, warnings and timing;
- status: PASS, FAIL, UNKNOWN, NOT_RUN, UNSUPPORTED or TIMEOUT.

An adapter must not replace an unsupported kernel operation with a different geometry algorithm while reporting it as the kernel's result. Any fallback must be explicit, separately versioned and separately measured.

## 4A. Machine-readable result envelope

The repository includes a strict [Geometry Adapter Result Schema](geometry_adapter_result.schema.json), with [synthetic PASS](geometry_adapter_result_pass_fixture.json) and [UNSUPPORTED](geometry_adapter_result_unsupported_fixture.json) examples. Both are marked `schema_example_only` and are not measured backend results.

The schema enforces:
- PASS requires a non-null output artifact, valid topology and no unsupported-feature entries.
- UNSUPPORTED requires a null output artifact, an UNKNOWN/NOT_APPLICABLE topology state and at least one declared unsupported feature.
- TIMEOUT requires a null output artifact, unknown topology and a diagnostic.
- FAIL carries an invalid topology state.
- Numerical tolerance, units, coordinate frame, tool/build identity and input artifact lineage are explicit.

The static contract validator checks both examples and confirms they cannot be interpreted as measured geometry runs.
The same status invariants are enforced by the Rust `symtropy-architecture::geometry` module and exercised against both checked-in examples.

## 5. Conformance test architecture

### Level G0 — Serialization and identity
- schema-valid inputs and outputs;
- stable IDs and digests;
- units and coordinate frames;
- deterministic result-envelope serialization.

### Level G1 — Exact geometric primitives
- analytic lengths, areas and volumes;
- line/plane/circle/arc intersections;
- orientation and coordinate-transform invariants;
- exact or bounded curve/surface evaluation.

### Level G2 — B-rep topology
- closed shell and solid validity;
- Euler/topological consistency where applicable;
- edge/face/vertex incidence;
- manifold and non-manifold cases;
- orientation consistency.

### Level G3 — Boolean and degeneracy
- disjoint, touching, coplanar and overlapping solids;
- near-coincident faces and edges;
- sliver faces, short edges and thin-wall limits;
- self-intersection and invalid input rejection;
- operation failure, refusal and timeout behavior.

### Level G4 — Exchange and round trip
- STEP export/import;
- topology and semantic identity preservation within declared limits;
- unit/coordinate preservation;
- explicit loss reports;
- independent parser comparison.

### Level G5 — Application fixtures
- vaulted room;
- stone screen/cassette;
- portal and reveal;
- radial canopy frame node;
- joint pair and assembly clearances;
- scan-derived stone slab and no-cut zones.

The independent B-rep suite is the primary kernel comparison. G0–G5 are the LITHOS application corpus and must remain separately reported.

## 6. Benchmark targets

These are proposed qualification thresholds, not achieved results.

### Before experimental adoption
- 100% of required adapter-envelope fields populated.
- 100% of frozen positive/negative application fixtures produce an explicit outcome.
- Zero unsupported or timed-out operations silently marked PASS.
- Zero false-success geometry: invalid result cannot be accepted as a valid solid.
- Repeated frozen requests are deterministic within a declared numeric tolerance, or the numerical variation is reported.

### For the declared LITHOS mandatory geometry subset
- At least 99.5% strict pass rate over the frozen mandatory subset.
- 100% pass on the Great Archive's explicitly required operation/fixture set before that backend can generate geometry used in a qualified candidate.
- Every unsupported operation remains visible and prevents the corresponding feature from being used.
- 100% of presented model outputs link to the exact source design candidate and generator/kernel/adapter build digests.

The 99.5% threshold is a proposed LITHOS bar, not a claim that a specific current kernel meets it. The suite's full 5,217-case rate must also be reported; a narrow mandatory subset cannot be presented as full-kernel conformance.

## 7. Differential and metamorphic testing

For high-consequence geometry, compare at least two independently implemented kernels on the same frozen inputs. Do not designate one kernel as universal ground truth. Use:
- analytic expected values where closed-form solutions exist;
- invariant checks (volume conservation, symmetry, transform composition, section consistency);
- the independent suite's expected results;
- differential kernel outputs with tolerance-aware discrepancy classification;
- minimized failing cases and reproducible seeds.

Metamorphic relations:
- translation preserves volume/area and changes only coordinates;
- rigid rotation preserves metric properties;
- union with disjoint geometry adds volume;
- subtracting a contained solid cannot increase volume;
- export/import preserves supported topology and declared semantics;
- scaling by factor s changes length by s, area by s² and volume by s³.

A failure must preserve the input, kernel/adapter versions, settings, result, expected relation and minimization history.

## 8. Adoption gate

The selected backend is eligible for experimental use only after:
1. license and transitive dependency review;
2. pinned version and reproducible build;
3. reviewed adapter code with no hidden geometry substitution;
4. external-suite run for its declared support surface;
5. all mandatory LITHOS geometry fixtures passing;
6. failure/unsupported/crash results preserved;
7. comparison with a second backend for high-risk operations;
8. clear separation of kernel correctness from capture/fabrication uncertainty.

No B-rep backend is promoted merely because it compiles, imports a STEP file or produces a plausible render.

## 9. Current LITHOS status

- The Rust `nesting.rs` module is a bounded 2D rectangle-placement validator and deterministic bottom-left search baseline.
- It is not a B-rep kernel, mesh generator, NURBS engine or STEP adapter.
- The external conformance suite has not yet been run against a LITHOS adapter.
- `cadr`, `cadrs` and Open CASCADE remain candidates, not qualified LITHOS dependencies.

The next geometry milestone is a small adapter spike around the Great Archive portal/vault/stone screen fragment—not a new CAD kernel.
