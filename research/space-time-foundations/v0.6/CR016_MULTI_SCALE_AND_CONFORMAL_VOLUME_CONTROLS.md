# CR-016 — Multi-scale stability and conformal-volume controls

**Status:** executed Python reference experiments.  
**Evidence tier:** fixed-cardinality binomial flat-Minkowski references plus analytically specified 1+1D conformal-volume positive controls.

## A. Nested scale flow

Twenty-four independently seeded parent sprinklings per total spacetime dimension (2, 3, 4) were generated at N=256. Each parent was restricted to nested random subsets of N=128 and N=64. The marginal induced suborders are fixed-N binomial references at each scale; measurements from a single parent are correlated and were not treated as independent.

For the joint 51-feature candidate screen, the all-scale intersection retained the true dimension for 20/24, 21/24 and 22/24 parent causets in dimensions 2, 3 and 4 respectively. This is a small pilot with wide uncertainty; it is not a universal renormalization result.

## B. Conformal-volume distribution shift

For a bivariate Gaussian copula with correlation rho, transform U=Phi(X), V=Phi(Y). The positive density c_rho(u,v) defines the 1+1D Lorentzian metric

    ds^2 = -2 c_rho(u,v) du dv

on the open unit square. The induced causal order is coordinatewise dominance. Its expected relation fraction is

    E[R] = 1/2 + asin(rho)/pi.

We chose rho to match the expected global relation fraction of flat Minkowski references at total dimensions 2, 3 and 4: 0, -0.7530714660 and -0.9510565163. These are valid conformal-volume positive controls, not negative or non-manifoldlike posets. Only the expected global ordering fraction is matched; local and path observables are not tuned.

## C. Calibration saturation

CR-016B used independent train, calibration and test seeds, with calibration sizes 32, 128 and 500 per (dimension, cardinality) stratum. It generated 200 flat positive tests per each of six strata, 1,200 positive tests total. At calibration size 500 the 21-feature CR-014 model covered 1,154/1,200 true dimensions (96.17%); stratum coverage ranged from 93.5% to 98.0%. The observed coverage was not monotonic in calibration size. More calibration improves p-value resolution (1/501 rather than 1/33) but does not repair model misspecification or distribution shift.

On the matched conformal controls, MM-only retained the designed 3D/4D candidates in essentially every case, while the full flat-reference model returned an empty candidate set for the 400 3D/4D controls in this run. The correct interpretation is "outside the tested flat-homogeneous reference family", not "non-manifold".

## Limitations

The Gaussian-copula positive controls use the open unit square; boundary behavior and geodesic completeness are not assessed. Local interval MM is exploratory and not conformally calibrated. Overlapping intervals are dependent; independent resampling units are causets. No metric reconstruction, curved-spacetime dynamics, physical measurement, GR or quantum-gravity claim is made.

CR-016A/B full details, seed manifests, receipts, bootstrap intervals and SHA-256 outputs are retained in the local v0.10 release.
