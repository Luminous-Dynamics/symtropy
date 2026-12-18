# Exact LCP atlas → proof-carrying contact assurance bridge (v1)

**Status:** research/implementation contract; not a production solver or a completeness claim.  
**Date:** 2026-12-18  
**Parent programmes:** [#3233 proof-carrying Coulomb branch atlas](https://github.com/Luminous-Dynamics/symtropy/issues/3233), [#3261 model-aware FCLIB adapter](https://github.com/Luminous-Dynamics/symtropy/issues/3261), [#3262 low-treewidth branch-preserving elimination](https://github.com/Luminous-Dynamics/symtropy/issues/3262), [#3358 set-valued directional response](https://github.com/Luminous-Dynamics/symtropy/issues/3358). The canonical benchmark authority remains [#3183](https://github.com/Luminous-Dynamics/symtropy/issues/3183).

## 1. Why this bridge exists

The v0.9 exact-rational LCP atlas is a useful bounded reference implementation for the polyhedral complementarity layer:

\[
w = Mz + q, \qquad z \ge 0,\quad w \ge 0,\quad z_iw_i=0.
\]

Its three-state partition is disjoint:

- **P:** \(z_i>0, w_i=0\)
- **D:** \(z_i=0, w_i>0\)
- **B:** \(z_i=0, w_i=0\)

For each regime, the equalities define an affine space and the strict inequalities define a relatively open rational polyhedron. This can characterize isolated rational points and continuous affine families. An exact linear observation map \(y=Cz\) separates internal family dimension from response-visible dimension.

This is a reference oracle for LCPs, not a Coulomb-cone solver. A 3D circular Coulomb contact law is not equivalent to coordinate-wise LCP complementarity without an explicit, declared polyhedral approximation/reformulation. Never transfer an LCP completeness result to the original circular-cone contact model.

## 2. Paradigm shift: proof-carrying regime atlas

The next implementation should make the atlas independently checkable without trusting its Fourier–Motzkin implementation.

For every one of the \(3^n\) regimes, emit exactly one of:

1. **Equality-inconsistent:** a rational linear-combination witness proving the regime equalities inconsistent.
2. **Strictly-infeasible:** a rational Farkas/Gordan witness for the strict inequalities after affine parameterization.
3. **Feasible:** an exact rational parameter witness, exact affine particular solution, nullspace basis, and the regime's strict-inequality declaration.

For strict inequalities \(a_i^Tt+c_i>0\), an infeasibility witness is a vector \(\lambda\ge0\), \(\lambda\ne0\), satisfying:

\[
\sum_i \lambda_i a_i=0,\qquad \sum_i\lambda_i c_i\le0.
\]

The verifier checks these identities with exact rational arithmetic. Since every positively weighted strict inequality would sum to a strictly positive value, the displayed non-positive constant is a contradiction.

For an equality system \(Ax=b\), an inconsistency witness is \(\eta\) with:

\[
\eta^T A=0,\qquad \eta^T b\ne0.
\]

For a feasible regime, the verifier reconstructs \(z=z_0+Nt\), recomputes \(w=Mz+q\), and checks every P/D/B equality and strict sign directly against the original input.

**Important:** the certificate format must not accept a solver's complete=true flag as evidence. Completeness follows only when the verifier sees exactly one valid disposition for every canonical regime ID, with no duplicates or omissions, and validates every disposition independently.

## 3. Observable quotient

For a feasible affine regime \(z=z_0+Nt\) and declared observation \(y=Cz\), report:

\[
d_{\rm internal}=\operatorname{rank}(N),\qquad
d_{\rm visible}=\operatorname{rank}(CN),\qquad
d_{\rm hidden}=d_{\rm internal}-d_{\rm visible}.
\]

The observation map is part of the problem declaration and digest. It is not inferred from a solver. The contract must distinguish:
- coordinate-level LCP variable;
- generalized impulse/velocity response;
- application-specific measurement.

A zero visible dimension means invariance only under the declared linear map, not universal physical equivalence.

## 4. Required verifier architecture

Keep discovery and verification separate:

- **Discoverer:** may use Fourier–Motzkin, pivoting, LP feasibility, or other algorithms to propose regime outcomes and certificates.
- **Verifier:** small exact-arithmetic implementation that checks only input normalization/digest, rational identities, inequality witnesses, affine reconstruction, regime partition and coverage accounting.
- **Independent oracle:** exhaustive small-dimensional enumeration and hand-derived fixtures; never use the discoverer's own summary as the oracle.

A Rust implementation should live in a benchmark/research crate, not in the production rigid-body stepping path. Use arbitrary-precision rationals or a dependency whose exactness and overflow behavior are explicit. Do not use unchecked fixed-width rational arithmetic for proof claims. Keep Python as a fixture-generation/reference tool only, not a production runtime dependency.

## 5. Required adversarial fixtures

Freeze exact rational fixtures for:
- no solution;
- one isolated solution;
- multiple isolated solutions;
- one and multiple positive-dimensional affine families;
- boundary-only solutions;
- mixed isolated and continuous regimes;
- same internal family with invariant observation;
- same internal family with response-visible variation;
- inconsistent equalities;
- strict-feasibility boundary where non-strict feasibility exists but strict feasibility does not;
- duplicate/dependent rows and rank-deficient matrices;
- rational scaling/permutation invariance;
- dimension and constraint-growth resource exhaustion.

Negative controls must mutate one certificate component at a time: regime ID, multiplier sign, equality identity, strict inequality, affine basis, observation matrix, input digest, duplicate/missing regime, and claimed status.

## 6. Benchmark plan and promotion gates

Keep this lane separate from the FCLIB SOCCP and native-engine lanes.

| Metric | Promotion target |
|---|---:|
| Exact regime dispositions on admitted cases | 100% |
| Independent certificate replay | 100% |
| False feasible/infeasible certificates | 0 |
| False complete atlases | 0 |
| Internal/visible/hidden dimensions | 100% exact agreement on fixtures |
| Deterministic canonical receipts | byte-identical for fixed inputs/configuration |
| Resource exhaustion | always explicit; never silently complete |

Report runtime, peak memory, rational numerator/denominator bit growth, generated inequalities, certificate bytes, verification time, and unresolved/resource-limited cases. Do not compress correctness and performance into one score.

External numerical comparators should include Siconos LCP methods where the mathematical problem matches. Report solver discovery separately from exact atlas verification. The existing SOTA contact lane must additionally include the 2026 SOCCP IPM/IPM–ANM method and exact reduced-Coulomb FBF work; those are not interchangeable with a generic LCP solver.

## 7. Contact-mechanics integration boundary

The LCP atlas contributes three reusable primitives to #3233:
1. exact polyhedral regime enumeration for explicitly admitted LCP reductions;
2. affine-family and nullspace representation;
3. exact observable-map rank.

It does not certify:
- circular Coulomb disk membership;
- De Saxcé/Feng corrected-velocity relations;
- 3D stick/slip KKT conditions;
- full-island energy admissibility;
- projective or nonlinear branch completeness;
- FCLIB source-to-model semantic equivalence.

Those remain owned by the contact-specific verifier and FCLIB adapter. A polyhedral friction pyramid may be benchmarked as its own declared constitutive model, never silently substituted for circular Coulomb friction.

## 8. Execution order

1. Freeze v0.9 exact LCP fixtures and source digest.
2. Specify the certificate JSON schema and canonical regime ID ordering.
3. Implement a separate exact verifier; first support witness replay and per-regime dispositions.
4. Add equality-inconsistency and strict-infeasibility certificates.
5. Prove atlas coverage by checking all \(3^n\) regime dispositions.
6. Differentially compare against Siconos on matched LCP instances.
7. Port only the stable certificate contract into Rust with arbitrary-precision arithmetic.
8. Link the LCP lane to #3233/#3261/#3262/#3358 without duplicating their domain-specific owners.

## 9. Claim ceiling

A successful result establishes exact completeness only for the declared rational LCP input and supported dimension/resource envelope. It does not establish general LCP scalability, complete Coulomb-contact solution sets, engine superiority, or physical validation. Those require separate benchmarks and evidence.
