# CR-018 — Equal-Kendall Gaussian and Student-t copula controls

**Status:** executed paired positive-control experiment.

## Question and design

For elliptical copulas, Gaussian and Student-t families share Kendall's tau

    tau = 2/pi * asin(rho)

and therefore the same expected global causal relation fraction

    E[R] = (1 + tau)/2 = 1/2 + asin(rho)/pi.

The Student-t family has non-zero tail dependence at finite degrees of freedom, unlike the Gaussian copula. We test whether local order-derived dimension profiles distinguish the dependence families even when their theoretical global relation fraction is matched.

The experiment used 32 paired parent seeds per target dimension (2, 3, 4), N=512 events per causet, and Student-t degrees of freedom 3, 5 and 10. Each Gaussian/t pair shares latent normals, giving 384 causets total. Five interval-cardinality bands were sampled; 1,920 causet-by-band summaries and 90 paired metric/band contrasts were produced. Bootstrap resampling used causets, not intervals, as the independent unit (1,500 draws).

## Findings

The observed global relation-fraction means remain close to the common theoretical target. However, local MM and midpoint profiles depend on copula family and target rho.

| Global target | Family | Local MM median, band 64–100 | Midpoint median |
|---|---|---:|---:|
| d=2 target | Gaussian | 1.9350 | 1.9550 |
| d=2 target | t(3) | 1.9222 | 1.9430 |
| d=3 target | Gaussian | 2.0284 | 2.0635 |
| d=3 target | t(3) | 2.0630 | 2.1003 |
| d=4 target | Gaussian | 2.1732 | 2.2282 |
| d=4 target | t(3) | 2.2553 | 2.3152 |
| d=4 target | t(5) | 2.2366 | 2.2954 |
| d=4 target | t(10) | 2.2116 | 2.2674 |

For the d=4-target controls, paired Student-t-minus-Gaussian shifts in the 64–100 band were:
- t(3): MM +0.0821 (95% interval 0.0693–0.0951); midpoint +0.0870 (0.0616–0.1113).
- t(5): MM +0.0634 (0.0487–0.0783); midpoint +0.0672 (0.0461–0.0872).
- t(10): MM +0.0384 (0.0220–0.0535); midpoint +0.0392 (0.0240–0.0528).

For d=2 the curves were much closer. The effect therefore depends on the target parameter and copula family; it is not a uniform shift.

## Interpretation

Equal expected global ordering fraction does not imply equal local dimension profile. A one-number MM screen is insufficient to characterize these volume distributions. The strongest differences occur for the strongly negative target-4 correlation.

Do not attribute the entire difference to asymptotic tail dependence: the Student-t radial mixture changes the interior copula density too. At t(10) the target-4 asymptotic tail-dependence coefficient is tiny, yet the local-profile contrast remains measurable in this pilot.

## Claim limits

All cases are 1+1D conformal-volume positive controls on the open unit square, not non-manifoldlike negative examples. This is fixed-N binomial sampling, not a Poisson process. Boundary regularity and geodesic completeness are not assessed. Local dimension curves do not reconstruct the copula density or conformal metric. The 90 exploratory contrasts are not familywise-error controlled. No physical spacetime, curvature tensor, GR or quantum-gravity claim is made.

All five CSV outputs and the seed manifest independently replayed byte-identically. Full details and SHA-256 receipts are in the local v0.10 release.
