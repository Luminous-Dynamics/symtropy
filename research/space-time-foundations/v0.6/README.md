# Symtropy Space-Time Foundations — SSRB v0.6

This tranche extends the static causal-poset work with executed finite-window link-profile reproductions in 1+1D (CR-012), 2+1D and 3+1D (CR-011), plus a regulator-aware roadmap.

## Executed benchmark scope

- 2+1D Minkowski Poisson/Palm campaign: 50 independent realizations at each dimensionless outer-cone size 3, 5, 8 and 10 (200 finite-cone runs), plus 100 event-centred product-window runs.
- 333,149 generated Poisson points and 12,628 evaluated root links in 2+1D.
- 1+1D positive control: 500 realizations per outer regulator, 197,970 generated points; the normalized finite-cone profile converges slowly toward the invariant intensity law as predicted for d=1.
- Exploratory 3+1D extension: 50 realizations at outer sizes 3, 4 and 5; 385,497 generated points.
- 1+1D positive control: 500 realizations per outer regulator, 197,970 generated points; the finite-cone profile converges slowly toward the invariant law.
- CR-013: 96 finite sprinklings across dimensions 1, 2 and 3, with zero disagreement between direct coordinate, relation-matrix and predecessor-bitset root-link identification; 96 Lorentz boost/translation checks also preserve causal relations.
- The included scripts implement analytic profiles, exact interval oracles, order-only link consumers and realization-level summaries.

## Interpretation

For the studied 2+1D Poisson/Palm link statistic, the normalized proper-time law induced by an ordinary constant-time future-cone regulator approaches a regulator-specific asymptotic profile, not the Lorentz-invariant link-intensity profile per unit hyperbolic volume. Empirical profiles track their corresponding analytic finite-regulator laws. The 1+1D positive control contrasts with the persistent regulator-specific limit in the tested d≥2 cases. The 3+1D extension remains a separate exploratory evidence tier.

This is not an intrinsic reconstruction demonstration: embedding coordinates are used for generation and exact interval scoring. Total-variation distances are descriptive profile comparisons, not p-values.

## Claim ceiling

No universal manifold detector, local d'Alembertian implementation, curved-spacetime result, Einstein-equation derivation, quantum-gravity result or physical measurement is claimed. The invariant intensity profile is not a normalized probability over all links in an infinite causal set.

## Repository contents

- CR011_FINITE_WINDOW_LINK_PROFILE_REPRODUCTION.md — definitions, analytic laws, 2+1D/3+1D results and limits.
- CR012_1PLUS1D_EXCEPTIONAL_CONTROL.md — 1+1D positive-control reproduction.
- RFC_0006.md — paradigm shifts, benchmark targets and research strategy.
- CR010_* — published-baseline audit and local-operator reproduction protocol.
- benchmarks/ — 1+1D, 2+1D and 3+1D Python reference implementations.
- tests/ — analytic normalization, exact-kernel/oracle and product-window checks for all three dimensions.
- results/profile_summary*.csv — aggregate summary tables.

The complete local release bundle additionally retains all raw replicate/link CSVs, analytic-bin outputs, full receipts, 96-case CR-013 raw outputs, and the inherited v0.5 benchmark data. This review snapshot commits the summary tables rather than multi-megabyte per-link exports.

## Validation status

The complete local release workspace ran 17 Python tests successfully, passed Python byte-compilation, replayed both campaigns byte-identically, and verified all output hashes. Those local receipts bind the local release source snapshot. The GitHub review snapshot has focused tests, but exact-head Actions have not yet been observed and must be run before merge.

Rust validation was not run because rustc and cargo are absent from the authoring environment. No Cargo check/test, rustfmt or Clippy pass is claimed.
