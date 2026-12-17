# CR-017 — Local Minkowski dimension curves

**Status:** executed fixed-N binomial pilot related to Reid (2003), not a full replication.

## Method

For sampled open intervals, estimate local dimension with two order-only methods:

1. Myrheim–Meyer dimension, obtained by inverting the expected relation fraction for the induced interval.
2. Midpoint scaling, using the size of the largest midpoint subinterval.

Intervals with too few comparable pairs are marked uninformative instead of being assigned arbitrary dimensions. Overlapping intervals within a causet are aggregated within causet; they are not treated as independent observations.

The pilot used 512-event causets, 24 flat references per total dimension and 24 Gaussian-copula positive controls per target relation-fraction level. Five closed-interval cardinality bands were sampled: 3–9, 10–19, 20–39, 40–63 and 64–100.

## Larger-interval band (64–100 elements)

| Reference family | Local MM median | Midpoint median |
|---|---:|---:|
| Flat d=2 | 1.9474 | 1.9556 |
| Flat d=3 | 2.8021 | 2.9039 |
| Flat d=4 | 3.5642 | 3.8159 |
| Copula with global MM matched to d=3 | 2.0275 | 2.0539 |
| Copula with global MM matched to d=4 | 2.1815 | 2.2368 |

The conformal controls were selected to match the expected *global* MM fraction. Their local dimension curves remain near the lower-dimensional pattern rather than reproducing the flat 3D/4D local curves. This demonstrates that global ordering fraction alone does not identify local geometry within these tested families.

## Relation to prior art

Reid (2003), "Manifold dimension of a causal set: Tests in conformally flat spacetimes," introduced local Minkowski dimension using MM and midpoint-scaling curves on subintervals and showed that misleading global dimension estimates can coexist with lower-dimensional local behavior. CR-017 is a related fixed-N pilot. It does not reproduce Reid's full Poisson campaigns, complete 3–100 interval curve or goodness-of-fit statistic.

## Limits

These are flat and conformal-volume positive controls, not a sealed negative-family challenge. The copula cases are not labelled non-manifoldlike. No conformal factor or metric is reconstructed. The open-square boundary and geodesic completeness are not assessed. Full interval details, manifests and replay receipts are preserved in the local v0.10 release.
