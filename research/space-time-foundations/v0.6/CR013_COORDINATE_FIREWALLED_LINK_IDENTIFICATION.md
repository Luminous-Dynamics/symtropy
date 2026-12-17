# CR-013 — Coordinate-firewalled causal-link identification parity

**Status:** executed finite-instance Python reference benchmark.

## Why this matters

A causal link is order-theoretic: \(a\prec b\) is a link exactly when there is no event strictly between them. CR-011/012 use coordinates for both link scoring and metric labels. CR-013 isolates the link-identity consumer so that it sees only causal-order data.

## Pipeline

1. Generate finite Poisson sprinklings in 1+1D, 2+1D and 3+1D Minkowski future cones.
2. Construct the strict causal-relation matrix in a separate coordinate stage.
3. Convert each target's non-root predecessors into integer bitsets.
4. Identify root links using only those bitsets: no non-root predecessor means a root link.
5. Compare with a direct coordinate open-interval oracle.
6. Apply a Lorentz boost and spacetime translation; verify the entire relation is invariant.

## Executed matrix and result

The local campaign covers spatial dimensions 1, 2 and 3; expected event counts 64, 128, 256 and 512; eight independent Poisson realizations per dimension/size stratum (96 instances). It generated 23,107 points. All three link-identification paths agreed in every instance. All 96 boost-plus-translation checks preserved the full causal relation. Runtime was 24.34 seconds in the recorded environment.

The full local CSV and SHA-256 receipt are retained in the release archive. The GitHub review snapshot carries a compact per-stratum aggregate table and executable reference/tests.

## Claim boundary

The order-only bitset consumer receives no coordinates and agrees exactly with the direct coordinate oracle. However, the causal relation itself was constructed from the embedding coordinates. This is an architecture-boundary/parity result, not intrinsic spacetime reconstruction. Proper-time and rapidity labels remain metric-derived and are not inferred from order. Only flat Minkowski Poisson sprinklings are tested.
