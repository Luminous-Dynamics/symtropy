# CR-011 — Finite-window link-profile bias reproduction

**Status:** executed Python reference benchmark; controlled flat 2+1D Minkowski Poisson/Palm scope.  
**Baseline:** Boguñá and Krioukov, “Sampling biases in sprinkled causal sets,” arXiv:2610.03247 (2026-10-02).

## Question

Does an ordinary constant-time future-cone regulator recover the Lorentz-invariant link proper-time intensity profile as its outer boundary grows, or does it select a different normalized limiting law? Does the event-centred product window follow its own analytic profile?

This is a specific sampling/regulator reproduction, not a universal test of causal-set observables, curved spacetime, quantum dynamics or intrinsic manifold reconstruction.

## 2+1D definitions

A root event is fixed at the origin and the unit-density Poisson process is sprinkled into
\[
R_{\hat T}=J^+(0)\cap\{t<T\}, \qquad
s=\tau(\rho V_2)^{1/3}, \qquad V_2(\tau)=\frac{\pi}{12}\tau^3 .
\]
A point is a root link iff its open Alexandrov interval contains no other sprinkled point. Embedding coordinates are used for generation and exact scoring.

The exact normalized finite-cone law is, up to normalization,
\[
p_{\hat T}(s)\propto(\hat T s-s^2)e^{-s^3}.
\]
The distinct normalized constant-time-cone limit is
\[
p_{\mathrm{cone},\infty}(s)=\frac{3}{\Gamma(2/3)}s e^{-s^3}.
\]
The Lorentz-invariant link-intensity profile per unit hyperbolic volume is
\[
q(s)=3s^2e^{-s^3}.
\]
The latter is not a probability obtained by choosing uniformly from all links in the infinite causal set. The event-centred product-window profile is
\[
p_{\mathrm{PW}}(s)=\frac{3s^2e^{-s^3}}{1-e^{-s_c^3}},\quad 0<s<s_c,
\]
with explicit proper-time and rapidity cutoffs; the outer cone must contain that window.

## Executed 2+1D design

- 50 independent realizations at each \(\hat T\in\{3,5,8,10\}\): 200 finite-cone runs.
- Product window \(s_c=3,\chi_c=1.5\), with 50 realizations at \(\hat T=8\) and 50 at \(\hat T=10\).
- 333,149 generated points; 12,628 valid root links evaluated.
- Candidate cutoff \(s\le5.5\); maximum expected omitted-link upper bound \(2.22\times10^{-69}\).
- Bootstrap resampling is by independent realization, not by treating links within one sprinkling as independent.

| Outer \(\hat T\) | Finite-cone links | Observed vs exact finite-cone TV | Exact finite-cone vs invariant-intensity TV |
|---:|---:|---:|---:|
| 3 | 1,176 | 0.02940 | 0.24716 |
| 5 | 2,327 | 0.02616 | 0.21861 |
| 8 | 4,000 | 0.01473 | 0.20527 |
| 10 | 5,125 | 0.01326 | 0.20118 |

The exact finite-cone law approaches its distinct cone limit: analytic TV distance falls from 0.06084 at \(\hat T=3\) to 0.01486 at \(\hat T=10\). Its distance to the invariant intensity profile remains 0.20118 at \(\hat T=10\).

The product-window samples contain 532 and 606 links, with observed-to-analytic TV 0.04741 and 0.02766 at outer sizes 8 and 10. Distances are descriptive histogram comparisons, not p-values or equivalence tests.

## Exploratory 3+1D extension

A separate 3+1D campaign used 50 independent realizations at each outer size \(\hat T=3,4,5\), generating 385,497 points. It is not pooled with the 2+1D campaign.

| Regulator | Links | Observed vs exact profile TV | Analytic finite-cone vs invariant-intensity TV |
|---|---:|---:|---:|
| Finite cone, \(\hat T=3\) | 8,115 | 0.01142 | 0.34397 |
| Finite cone, \(\hat T=4\) | 15,229 | 0.01206 | 0.32580 |
| Finite cone, \(\hat T=5\) | 25,036 | 0.00444 | 0.31695 |
| Product window, \(\hat T=4\) | 440 | 0.03131 | — |
| Product window, \(\hat T=5\) | 481 | 0.05256 | — |

The product-window two-sample outer-regulator TV is 0.05455; its realization-bootstrap 95% percentile interval is 0.04067–0.14372. These finite-sample profile distances are descriptive, not an equivalence test. The 3+1D campaign covers one Poisson model family and one regulator family only.

## Interpretation and limits

The experiments reproduce regulator-specific analytic profiles in controlled flat Minkowski Poisson/Palm settings. They support the narrow point that a finite regulator is part of the estimand: two normalized profiles with the same informal label need not represent the same measure or order of limits.

They do not show that all causal-set observables are biased, that all other regulators fail, or that product windows universally remove finite-volume effects. Coordinates are used by the generator and exact interval scorer; this is not intrinsic reconstruction. No local field operator, curved spacetime, physical measurement or quantum gravity claim is established.

## Reproduction

Install numpy, scipy, numba and pytest, then run the 2+1D and 3+1D scripts with the documented defaults. Each script emits replicate tables, analytic-bin probabilities, a profile summary, and a JSON receipt containing seed/version metadata, omitted-link bounds and SHA-256 output hashes. The Numba kernel disables disk caching so direct-script execution is independent of import name.
