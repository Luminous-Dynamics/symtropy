# Symtropy Space-Time Foundations — v0.10.0

This release extends the causal-order research line through CR-018. The programme now tests order-only observables, multi-scale stability, local dimension fields, and distinct conformal volume distributions that can share a global ordering fraction.

## Results added in v0.9

- CR-016: nested N=256→128→64 restrictions across flat dimensions 2, 3 and 4. Joint-51 all-scale coverage was 20/24, 21/24 and 22/24 parent causets respectively (pilot; wide uncertainty).
- CR-016: Gaussian-copula conformal-volume positive controls in 1+1D, analytically selected to match expected global MM relation fractions for flat dimensions 2, 3 and 4.
- CR-016B: 500 calibration cases per (dimension, cardinality) stratum. The 21-feature flat-reference screen covered 1,154/1,200 held-out flat positives (96.17%). Calibration resolution improved to 1/501, but coverage was not monotonic across calibration sizes and the reference mismatch remained.
- CR-017: local Myrheim–Meyer and midpoint-scaling curves across five interval-size bands, with explicit uninformative intervals. It is a fixed-N binomial pilot related to Reid (2003), not a full Poisson reproduction.

## Results added in v0.10

- CR-018: 32 paired Gaussian/Student-t copula seeds per target dimension (2, 3, 4), 512 events per causet, and Student-t degrees of freedom 3, 5 and 10. 384 causets, 1,920 causet-band summaries and 90 paired contrasts.
- Gaussian and Student-t copulas share theoretical Kendall tau and expected global relation fraction, yet their local MM/midpoint profiles differ, most strongly for the target-4 control.
- All CR-016A/B, CR-017 and CR-018 result CSVs and manifests independently replayed byte-identically.
- Local validation: 57/57 Python tests and byte-compilation passed.

## Scientific interpretation

Causal order and volume measure carry different information. A flat homogeneous model screen can correctly abstain on a valid conformal-volume spacetime that lies outside its positive reference family. Empty candidate set means "none of the tested references are supported," not "non-manifold." A compatible candidate is not proof of manifold-likeness.

All conformal-copula controls are positive 1+1D geometry controls, not negative examples. They use fixed-cardinality binomial sampling on the open unit square; boundary behavior and geodesic completeness are not assessed. CR-017 is not a full Reid reproduction. The CR-018 paired comparisons are exploratory and not multiplicity adjusted. No conformal factor is reconstructed; no physical spacetime, curvature tensor, GR or quantum-gravity claim is made.

## Research programme

RFC 0010 proposes CR-019 copula-family battery, CR-020 full Reid Poisson reproduction, CR-021 independent matrix-level PyCauset parity and performance tests, and CR-022 order-plus-volume inference with explicit identifiability analysis.

Earlier CR-010 through CR-015 evidence is retained. CR-010 remains an equation/source audit and protocol, not an implementation.
