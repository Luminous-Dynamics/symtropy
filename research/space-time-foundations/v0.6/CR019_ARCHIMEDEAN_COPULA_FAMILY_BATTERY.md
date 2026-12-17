# CR-019 — Matched-Kendall Archimedean copula-family battery

**Status:** executed paired positive-control pilot.  
**Evidence tier:** 1+1D conformal-volume geometries on the open unit square; fixed-cardinality binomial sprinklings.

## Question

Can different dependence / volume distributions have the same theoretical global causal-ordering fraction but different local order-derived dimension profiles? CR-018 compared Gaussian and Student-t copulas. CR-019 extends the comparison to Clayton, Gumbel and Frank families, including 90-degree rotations for negative Kendall tau.

## Geometry and matched global statistic

For a bivariate copula density (c(u,v)>0) on ((0,1)^2), define
[
 ds^2=-2c(u,v),du,dv.
]
The causal order is coordinatewise dominance. This is a 1+1D Lorentzian conformal-volume construction on the open square. It is not a higher-dimensional Minkowski geometry. For two independent points drawn from a continuous copula, the expected fraction of comparable pairs is
[
 E[R]=rac{1+	au}{2},
]
where (	au) is Kendall's tau.

The three non-zero target magnitudes correspond to flat reference global-order fractions, not dimensions of the copula geometries themselves:

| Flat reference label | Target (E[R]) | Target (	au) | Gaussian correlation (ho=sin(pi	au/2)) |
|---|---:|---:|---:|
| d=2 | 0.500000 | 0.000000 | 0.000000 |
| d=3 | 0.228571 | -0.542857 | -0.753071 |
| d=4 | 0.100000 | -0.800000 | -0.951057 |

For negative tau, Clayton, Gumbel and Frank samples are 90-degree rotated by reflecting one uniform margin. Conditional inverse-transform samplers generate the Archimedean samples. Common latent uniforms are reused within each target/replicate to create paired family comparisons. The Student-t control shares zero/nonzero Kendall targets as specified; at tau zero it can still have tail dependence, so it is not the independence copula.

## Design

- 3 global-order target levels, 6 family labels: independence, Gaussian, Student-t(3), rotated Clayton, rotated Gumbel and rotated Frank.
- 16 paired causets per family/target; N=512 events each; 288 causets total.
- Five closed-interval cardinality bands: 3–9, 10–19, 20–39, 40–63 and 64–100; up to 12 sampled intervals per band and causet.
- 1,440 causet-by-band detail records; 288 seed-manifest rows; 1,500 paired-causet bootstrap draws for family-versus-Gaussian contrasts.
- Intervals within one causet are dependent; causets are the independent sampling and bootstrap units.

## Copula parameterisation and tail diagnostics

For positive (	au), the Archimedean parameters are
[
	heta_C=rac{2	au}{1-	au},qquad
	heta_G=rac{1}{1-	au},
]
for Clayton and Gumbel. Frank's parameter is inverted numerically from its Debye-function Kendall-tau formula. The 90-degree rotation changes the sign of tau.

Unrotated Clayton has lower-tail coefficient (2^{-1/	heta}); its 90-degree rotation moves the association to the opposite (upper-left) tail. Unrotated Gumbel has upper-tail coefficient (2-2^{1/	heta}); the 90-degree rotation similarly moves it to the opposite tail. Frank has zero asymptotic same-tail dependence. These are asymptotic copula coefficients, not direct finite-sample estimates of a spacetime invariant.

## Results: observed global relation fractions

| Target label | Family | Mean observed relation fraction |
|---|---|---:|
| d=3 | Gaussian | 0.2284 |
| d=3 | Clayton-90 | 0.2251 |
| d=3 | Gumbel-90 | 0.2272 |
| d=3 | Frank-90 | 0.2269 |
| d=3 | Student-t(3) | 0.2298 |
| d=4 | Gaussian | 0.0999 |
| d=4 | Clayton-90 | 0.0998 |
| d=4 | Gumbel-90 | 0.1013 |
| d=4 | Frank-90 | 0.1011 |
| d=4 | Student-t(3) | 0.1009 |

The sample means are close to the common theoretical target; finite-N differences are sampling noise. Independence is included as a zero-tau control and is intentionally not matched to the negative-tau d=3/4 targets.

## Local-dimension profiles in the 64–100 interval band

| Target label | Family | Median local MM | Median midpoint scaling |
|---|---|---:|---:|
| d=3 | Gaussian | 2.0409 | 2.0924 |
| d=3 | Clayton-90 | 2.0235 | 2.0494 |
| d=3 | Gumbel-90 | 2.0515 | 2.0851 |
| d=3 | Frank-90 | 2.0555 | 2.0923 |
| d=3 | Student-t(3) | 2.0676 | 2.0765 |
| d=4 | Gaussian | 2.1956 | 2.2241 |
| d=4 | Clayton-90 | 2.1355 | 2.1769 |
| d=4 | Gumbel-90 | 2.2180 | 2.2776 |
| d=4 | Frank-90 | 2.2844 | 2.3219 |
| d=4 | Student-t(3) | 2.2598 | 2.3506 |

Paired contrasts versus Gaussian for target d=4, band 64–100:

| Family | Local MM shift (95% paired bootstrap interval) | Midpoint shift (95% paired bootstrap interval) |
|---|---:|---:|
| Clayton-90 | -0.0355 [-0.0788, 0.0073] | -0.0215 [-0.0974, 0.0459] |
| Gumbel-90 | +0.0436 [0.0048, 0.0803] | +0.0753 [0.0222, 0.1253] |
| Frank-90 | +0.1028 [0.0647, 0.1419] | +0.1365 [0.0701, 0.2005] |
| Student-t(3) | +0.0802 [0.0491, 0.1114] | +0.1275 [0.0840, 0.1718] |

For target d=3, family differences are smaller and the paired intervals generally include zero. At target d=4, Frank and Student-t show the largest shifts; Gumbel is moderate; Clayton is not clearly separated from Gaussian in this sample. This is not a universal family ranking: the result depends on target tau, finite interval sizes and the estimator.

## Interpretation

Matching the theoretical global relation fraction does not uniquely determine local MM or midpoint-scaling curves. This supports treating the causal order's global ordering fraction as one observable, not a sufficient summary of volume distribution or local geometry. The Frank/Gumbel/Student-t contrasts are promising targets for a larger preregistered study; the Clayton result is an important counterexample to any claim that all copula-family changes are detected.

## Limits

- All copula samples are positive conformal-volume controls, not non-manifoldlike negative posets.
- The d=2 target has tau zero; Clayton/Gumbel/Frank reduce to the independence limit there, while Student-t(3) at zero correlation can still have tail dependence.
- The open-square boundary and geodesic completeness are not assessed.
- Local dimension curves do not reconstruct the copula density or conformal factor.
- Only 16 paired causets are available per target/family. The bootstrap intervals are exploratory; 20 family-vs-Gaussian contrasts across targets/bands are not familywise-error controlled.
- No physical spacetime, curvature tensor, GR or quantum-gravity claim is made.

## Reproduction and receipts

From the package root:

    python -m pytest -q tests/test_cr019_archimedean_copula_battery.py
    python -m benchmarks.cr019_archimedean_copula_battery --replicates 16 --events 512 --max-intervals 12 --out-dir results/cr019

The five output CSVs and 288-row split manifest independently replayed byte-identically. The receipt records the source SHA-256 and all output hashes.
