# Symtropy Space-Time Foundations — SSRB v0.6

This tranche extends the v0.5 static causal-poset work with a finite-window link-profile reproduction (CR-011), a regulator-aware research roadmap, and a separately tiered exploratory 3+1D campaign.

## Executed work

- 2+1D Minkowski Poisson/Palm campaign: 50 independent realizations at each dimensionless outer-cone size 3, 5, 8 and 10; 200 finite-cone realizations total.
- Event-centred product-window campaign: 50 independent realizations at outer sizes 8 and 10; 100 total.
- 333,149 generated Poisson points and 12,628 root-link observations in the 2+1D campaign.
- Separate 3+1D extension: 50 realizations per outer size 3, 4 and 5; 385,497 generated points.
- Deterministic CSV outputs and SHA-256-bound JSON receipts for both dimensions.

## Main scientific result

For the studied 2+1D Poisson/Palm link statistic, the normalized proper-time law induced by an ordinary constant-time future-cone regulator approaches the regulator-specific asymptotic profile, not the Lorentz-invariant link-intensity profile per unit hyperbolic volume. The empirical finite-cone profiles track the exact finite-regulator predictions. The product-window samples track their own analytic profile in the tested windows.

The 3+1D extension independently reproduces the finite-cone analytic profile, while its product-window sample remains smaller and is treated as exploratory. Neither campaign is an intrinsic reconstruction demonstration: embedding coordinates are used for the generator and exact interval scorer.

## Claim ceiling

No universal manifold detector, local d'Alembertian implementation, curved-spacetime result, Einstein-equation derivation, quantum-gravity result, or physical measurement is claimed. Total-variation distances are descriptive comparisons, not p-values. The invariant intensity profile is not a normalized probability distribution over all links in an infinite causal set.

## Files

- CR011_FINITE_WINDOW_LINK_PROFILE_REPRODUCTION.md — definitions, analytic laws, result tables and limitations.
- RFC_0006.md — regulator-aware, multi-observable and order-to-dynamics research agenda.
- CR010_PUBLISHED_BASELINE_AUDIT.md and CR010_DALEMBERTIAN_REPRODUCTION_PROTOCOL.md — source audit and next implementation gate.
- benchmarks/ — deterministic 2+1D and 3+1D Python reference implementations.
- tests/ — exact-kernel, analytic-law and receipt tests.
- results/ — summary tables and machine-readable receipts.

## Local validation

The complete v0.6 package reports 17 Python tests passed, Python byte-compilation passed, and all 12 campaign CSV outputs replayed byte-identically across independent full runs. Receipt hashes were rechecked. Rust validation is not run: rustc and cargo are unavailable in the authoring environment. GitHub Actions must be observed on the exact pull-request head before any CI pass is claimed.
