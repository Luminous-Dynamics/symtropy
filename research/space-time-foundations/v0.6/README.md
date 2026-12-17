# Symtropy Space-Time Foundations — Research package v0.7

This tranche adds CR-014: a calibrated, order-only candidate-model compatibility screen with explicit ambiguity and abstention.

## Executed work

- 21 order-only features computed from strict transitive closure.
- Fixed-cardinality Minkowski binomial positive references in total dimensions 2, 3 and 4 at N=128 and N=256.
- 32 training, 32 calibration and 32 positive-test cases per (d,N) stratum.
- Four known synthetic negative families, with disjoint challenge seeds: 576 negative cases.
- Split-conformal candidate sets over dimensions 2, 3 and 4.
- Five matched feature-set ablations: MM only, interval profile, shape-only, joint without MM and joint all 21 features.
- Corrected ablation integrity: chain height uses log(height)/log(N), independent of MM.

## Main result

MM-only accepts all 576/576 negative challenge cases. The joint 21-feature candidate screen accepts 0/576 and covers 187/192 positive true dimensions (97.40%). The interval-profile-only screen accepts 11/576 negatives; the corrected joint-without-MM screen accepts 2/576.

These are results for four known synthetic generators with held-out instance seeds, not a true leave-one-family-out test. Positive conformal coverage applies marginally only under exchangeability within the declared fixed-cardinality positive strata. A surviving candidate is not proof of manifold-likeness.

## Prior evidence

CR-011/012 study finite-window link profiles in 1+1D, 2+1D and 3+1D; CR-013 isolates order-only root-link identity after coordinate-built relation construction; v0.5 supplies interval abundance and thinning controls. CR-010 remains a published local-d'Alembertian reproduction protocol, not an implementation.

See CR014_JOINT_ORDER_ONLY_INFERENCE.md and RFC_0007.md. The complete local release contains all replicate-level CSVs and source/output hashes.
