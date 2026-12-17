# Symtropy Space-Time Foundations — SSRB v0.6

This tranche extends the static causal-poset work with an executed finite-window link-profile reproduction (CR-011), a regulator-aware roadmap, and a separate exploratory 3+1D extension.

## Executed benchmark scope

- 2+1D Minkowski Poisson/Palm campaign: 50 independent realizations at each dimensionless outer-cone size 3, 5, 8 and 10 (200 finite-cone runs), plus 100 event-centred product-window runs.
- 333,149 generated Poisson points and 12,628 evaluated root links in 2+1D.
- Exploratory 3+1D extension: 50 realizations at outer sizes 3, 4 and 5; 385,497 generated points.
- The included scripts implement the exact finite-cone and product-window analytic profiles, an exact interval-emptiness oracle, and realization-level bootstrap summaries.

## Interpretation

For the studied 2+1D Poisson/Palm link statistic, the normalized proper-time law induced by an ordinary constant-time future-cone regulator approaches a regulator-specific asymptotic profile, not the Lorentz-invariant link-intensity profile per unit hyperbolic volume. Empirical profiles track their corresponding analytic finite-regulator laws. The 3+1D extension is kept as a separate evidence tier.

This is not an intrinsic reconstruction demonstration: embedding coordinates are used for generation and exact interval scoring. Total-variation distances are descriptive profile comparisons, not p-values.

## Claim ceiling

No universal manifold detector, local d'Alembertian implementation, curved-spacetime result, Einstein-equation derivation, quantum-gravity result or physical measurement is claimed. The invariant intensity profile is not a normalized probability over all links in an infinite causal set.

## Repository contents

- CR011_FINITE_WINDOW_LINK_PROFILE_REPRODUCTION.md — definitions, analytic laws, results and limits.
- RFC_0006.md — paradigm shifts, benchmark targets and research strategy.
- CR010_* — published-baseline audit and local-operator reproduction protocol.
- benchmarks/ — 2+1D and 3+1D Python reference implementations.
- tests/ — analytic normalization, exact-kernel/oracle and product-window checks.
- results/profile_summary*.csv — aggregate summary tables.

The complete local release bundle additionally retains all raw replicate/link CSVs, analytic-bin outputs, full receipts, and the inherited v0.5 benchmark data. This review snapshot commits the summary tables rather than multi-megabyte per-link exports.

## Validation status

The complete local release workspace ran 17 Python tests successfully, passed Python byte-compilation, replayed both campaigns byte-identically, and verified all output hashes. Those local receipts bind the local release source snapshot. The GitHub review snapshot has focused tests, but exact-head Actions have not yet been observed and must be run before merge.

Rust validation was not run because rustc and cargo are absent from the authoring environment. No Cargo check/test, rustfmt or Clippy pass is claimed.
