# Geometry Backend Research Addendum — 2026-12-20

**Purpose:** Refresh the backend shortlist against the live public evidence available on December 20, 2026. This is an adoption screen, not a kernel qualification or a LITHOS geometry benchmark result.

## 1. Current independent B-rep suite

The live B-rep Conformance 3.1.0 board reports 5,217 cases and a strictest geometric tolerance of 1e-7 mm. Its December 18, 2026 report lists:

| Kernel | Version | Strict precision passes | Refusals counted as correct | Headline |
|---|---:|---:|---:|---:|
| springrep | 2.5.0 | 4,959 | 258 (249 required, 9 allowed) | 100.0% |
| next.BREP | 0.40.0 | Per-case report | Report separately | 99.6% |
| kentron | 0.24.1 | Per-case report | Report separately | 94.1% |
| cadrs | 0.2.12 | Per-case report | Report separately | 90.6% |
| Open CASCADE | 8.0.2 | Per-case report | Report separately | 71.5% |
| SolidCraft | 0.67.1 | Per-case report | Report separately | 70.8% |

**Critical scoring interpretation:** the headline share includes a case that is correctly refused when refusal is required or allowed. Thus springrep's 100.0% headline does not mean it successfully constructed valid geometry in 100.0% of cases. It has 4,959 cases passing at the strict numerical tier and 258 correct refusals. LITHOS must keep geometric success, unsupported, valid refusal, timeout, invalid result and crash as separate counts.

The suite describes analytic/closed-form checks and comparison to the exact solid, along with validity, volume, topology and metamorphic clauses. Its scoring page explicitly explains how refusal cases contribute to the headline. Reproduce the complete per-case breakdown, feature coverage and suite version rather than citing only the headline score.

## 2. Backend shortlist

### Primary adapter pilot: springrep 2.5.0

The project repository currently documents a pure-Rust B-rep kernel, no dependencies, MIT OR Apache-2.0 licensing, analytic and swept surfaces, booleans, fillets/chamfers, measurements, STEP AP214 and watertight mesh export. The live conformance board places it at the top of the listed strict-pass headline.

This makes springrep the strongest **first integration candidate to test**, not a pre-qualified LITHOS dependency. Before adoption, pin its exact crate and source revision, build it in the pinned Symtropy toolchain, inspect transitive/build dependencies and unsafe-code policy, run the official adapter, and test Great Archive-specific profiles and booleans. The independent report's 258 correct refusals must remain visible in the adapter capability manifest.

### Independent comparison candidate: next.BREP 0.40.0

The suite reports 99.6% on the same headline. Its crates.io package and API surface are large and modular; licensing is not summarized as a conventional permissive SPDX expression in the conformance board (LicenseRef-Autodrop3d). Resolve the exact source license and distribution obligations before making it a default backend. A separate adapter remains useful as a differential check if the licensing review permits.

### Rust alternatives to track

- cadr 0.6.5: a distinct pure-Rust kernel publishing exact predicates, Radial-Edge B-rep, NURBS, constraint solving and analytic hidden-line removal; Apache-2.0. It is new and should be independently measured rather than conflated with cadrs.
- ogeom 0.26.0: a modular Rust B-rep kernel with booleans, fillets, STEP I/O and a notable mesh-to-solid reconstruction path. Its project documentation declares LGPL-2.1 and a derivative relationship to Open CASCADE; review obligations and maintenance before use.
- formus 0.1.0: an early-stage pure-Rust B-rep foundation. It is explicitly very early and has no demonstrated comparative conformance result in the cited material.
- cadrs 0.2.12 is a separate codebase from cadr 0.6.5. Never transfer one project's features or scores to the other.

## 3. Revised adoption decision

1. Keep the symtropy-architecture crate dependency-light. It owns typed application semantics, provenance and qualification, not a general-purpose CAD kernel.
2. Prototype springrep behind a separate adapter crate or feature boundary; do not make kernel types leak into the architectural domain model.
3. Run the official 5,217-case suite against the exact pinned build and preserve the full JSON/HTML receipts.
4. Build a LITHOS application corpus for a Great Archive portal, vaulted room, stone screen/cassette, joint pair, radial canopy node and scan-derived stone component.
5. Compare at least two independently implemented kernels on high-risk operations. Resolve discrepancies with analytic cases, invariants and minimized fixtures, not by assuming one kernel is truth.
6. Maintain separate result counts for: strict geometry pass, correct unsupported/refusal, timeout, failure, crash, and cases not run.
7. Keep kernel numerical tolerance separate from scan/registration uncertainty and construction/fabrication tolerance.

## 4. LITHOS-specific advantage to pursue

The kernel leaderboard is about geometric correctness and support. LITHOS should differentiate at the system boundary:

- exact source and output artifact digests for every operation;
- topology and persistent-face history linked to component identity;
- explicit capability coverage and non-success statuses;
- scan uncertainty and process tolerances kept separate from mathematical tolerance;
- differential kernel execution for high-risk transformations;
- material passport, test evidence, fabrication history and post-occupancy data joined to the same component;
- reproducible application-level suites rather than a headline copied from a general-purpose kernel benchmark.

## 5. Sources

- B-rep Conformance 3.1.0 live board and 12-18-2026 report: https://springcraft-ai.github.io/brep-conformance/
- Suite scoring and pass-by-refusal rules: https://springcraft-ai.github.io/brep-conformance/docs/
- springrep repository, features and licenses: https://github.com/springcraft-ai/springrep
- cadr crate: https://crates.io/crates/cadr
- ogeom docs.rs package: https://docs.rs/crate/ogeom-recon/latest
- formus docs.rs package: https://docs.rs/crate/formus/latest
- next.BREP kernel package: https://docs.rs/crate/BREP_kernel/latest
