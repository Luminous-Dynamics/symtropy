# SFPA Committee Selection: Initial Capture-Risk Analysis

**Status:** Analytical note; illustrative assumptions only. Not a validator-selection implementation.

## 1. Why random assignment is not enough

Random committee assignment can reduce predictability and make targeted collusion harder. It does not establish that the candidate population is Sybil-resistant, independent, or honestly distributed.

A pool with 1,000 public keys controlled by 100 operators is not a pool of 1,000 independent validators. The security calculation must use the effective adversarial control domains, not raw key count.

## 2. Simple hypergeometric model

Assume:
- a fixed pool of (N=1{,}000) independently controlled operators;
- (M=pN) operators are adversarial;
- a committee of size (n) is selected uniformly without replacement;
- the reference BFT threshold uses (f=\lfloor(n-1)/3\rfloor);
- the committee is outside its stated fault assumption when it contains more than (f) adversarial operators.

Then, for (X\sim\operatorname{Hypergeom}(N,M,n)):

\[
P(\text{fault bound exceeded}) =
\sum_{k=f+1}^{\min(n,M)}
\frac{\binom{M}{k}\binom{N-M}{n-k}}{\binom{N}{n}}
\]

This is the probability that the selected committee has more adversarial members than the assumed BFT model tolerates. It is **not** the probability that a specific exploit succeeds, nor does it imply every committee above the threshold will attack.

## 3. Illustrative results

| Committee size | Assumed f | Commit quorum 2f+1 | 10% adversarial operators | 20% | 30% | 40% |
|---:|---:|---:|---:|---:|---:|---:|
| 4 | 1 | 3 | 5.20% | 18.05% | 34.82% | 52.50% |
| 7 | 2 | 5 | 2.52% | 14.73% | 35.27% | 58.05% |
| 10 | 3 | 7 | 1.23% | 11.98% | 35.00% | 61.85% |
| 13 | 4 | 9 | 0.61% | 9.77% | 34.51% | 64.81% |

The pattern is the important result:
- With 10% adversarial control, larger committees reduce the probability of exceeding the assumed fault bound in this idealized model.
- Around 30%, the probability remains near 35% across these committee sizes.
- At 40%, the probability rises above 50% for all four configurations.

The model is intentionally optimistic: it assumes truly independent operators and unbiased sampling. Correlated ownership, multiple identities per operator, cloud/provider concentration, biased candidate admission, seed grinding, and adaptive corruption can all worsen the real risk.

## 4. Design implications

1. **Identity and operator independence precede committee sampling.** Count control domains, not keys.
2. **Do not confuse randomness with Sybil resistance.** The candidate pool's admission mechanism needs its own threat model and audit.
3. **Measure concentration.** Track beneficial-control concentration, hosting-provider concentration, geographic diversity, key custody and software-stack diversity where legally and privacy-appropriately observable.
4. **Use unpredictable, auditable assignment.** Evaluate VRF, VDF and distributed randomness-beacon candidates, including bias and withholding attacks.
5. **Rotate without unsafe overlap.** Reconfiguration must use epoch fencing and a joint/overlap rule that prevents conflicting certificates.
6. **Keep player and validator roles distinct.** A player endpoint should not acquire validator authority merely by joining a match.
7. **Fail closed when the effective candidate pool is too concentrated.** Increase committee diversity, reduce security claims, or decline ranked finality rather than pretending a large key count is decentralization.

## 5. Required extensions

The benchmark suite must extend this baseline to:
- non-uniform/stake-weighted selection;
- multiple keys controlled by one operator;
- regional and cloud-provider concentration;
- candidate churn and adaptive corruption;
- biased or withheld randomness contributions;
- committee rotation with overlapping authority epochs;
- admission and revocation races;
- adversarial committee assignment under partial network partitions.

## 6. Reproducibility

The values above use exact sampling without replacement from a finite population of 1,000, with adversarial counts 100/200/300/400 and the threshold (X>f). The calculations are analytical, not Monte Carlo estimates. They should be reproduced in the future Rust harness and cross-checked against an independent implementation before being used to tune production policy.
