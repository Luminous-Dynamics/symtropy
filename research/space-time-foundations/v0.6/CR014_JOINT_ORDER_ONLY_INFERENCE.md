# CR-014 — Joint order-only observables, split-conformal candidate sets, and held-out adversaries

**Status:** executed Python reference benchmark; corrected feature-ablation version replayed byte-identically.  
**Evidence tier:** fixed-cardinality Minkowski binomial sprinklings and known synthetic finite-poset challenge families.

## Research question

Can an order-only observable vector distinguish fixed-cardinality Minkowski sprinklings from adversarial posets tuned to resemble their Myrheim–Meyer ordering fraction? Can the evaluator return a calibrated set of compatible candidate dimensions instead of forcing a single answer?

CR-014 returns one of three states: one candidate survives (supported under reference assumptions), multiple candidates survive (ambiguous), or no candidate survives (none of the tested reference models is supported). A non-empty set is not proof of manifold-likeness.

## Design

The feature extractor receives only a strict transitive-closure relation matrix. Its 21 features are:

- Myrheim–Meyer ordering fraction;
- longest-chain growth exponent log(height)/log(N), independent of MM;
- minimal/maximal element fractions;
- predecessor/successor degree coefficients of variation;
- normalized open-interval abundances N_m/R for m=0…12;
- normalized tail mass for m>12;
- normalized interval-profile entropy.

Positive references are fixed-cardinality iid uniform (binomial) sprinklings in flat Minkowski Alexandrov diamonds, total spacetime dimensions 2, 3 and 4, cardinalities N=128 and 256. Per (d,N) stratum there are 32 training, 32 calibration and 32 positive-test instances: 192 per split.

Four synthetic negative families contribute 24 examples per family, target dimension and cardinality: 576 held-out challenge instances total:
1. KR-like random three-layer orders;
2. random four-layer orders;
3. random unit-interval orders (equal-length intervals);
4. five-layer orders tuned against MM and the first two normalized interval bins.

Only challenge seeds are held out. The four generator definitions are known and tuned on separate development seeds; this is not leave-one-generator-family-out generalization.

## Calibration and abstention

Candidate-specific shrinkage Mahalanobis scores are converted to split-conformal p-values:
\[
p_d(x)=\frac{1+\#\{s_i^{cal}\geq s_d(x)\}}{n_{cal}+1}, \qquad n_{cal}=32.
\]
Candidate d is retained iff p_d(x)>0.05. The p-value resolution is 1/33. The resulting coverage statement is marginal under exchangeability within each declared fixed-cardinality positive (dimension, N) stratum. It does not calibrate arbitrary negatives or distribution shift, and p-values are not posterior probabilities.

## Corrected results

| Feature set | Positive true-dimension coverage | Negative compatibility | Negative compatibility by family (3-layer, 4-layer, unit-interval, 5-layer) |
|---|---:|---:|---:|
| MM only | 192/192 (100.00%) | 576/576 (100.00%) | 144, 144, 144, 144 |
| Interval profile | 191/192 (99.48%) | 11/576 (1.91%) | 0, 0, 0, 11 |
| Shape-only | 182/192 (94.79%) | 16/576 (2.78%) | 0, 0, 0, 16 |
| Joint without MM | 186/192 (96.88%) | 2/576 (0.35%) | 0, 0, 0, 2 |
| **Joint all 21** | **187/192 (97.40%)** | **0/576 (0.00%)** | **0, 0, 0, 0** |

MM-only is fully fooled by the matched challenge set. The joint feature vector rejects all 576 tested negatives while retaining 187/192 positive true-dimension candidates. The interval profile alone retains 11 negatives from the five-layer family. Removing MM from the corrected joint vector raises false compatibility from zero to two.

For 0/576 observed false compatibilities, the one-sided 95% exact binomial upper bound is 0.519% under an iid Bernoulli model for this fixed synthetic challenge mixture. Each family separately has 0/144, with a corresponding upper bound of 2.06%. These are not universal bounds on arbitrary future families.

## Important ablation correction

The first prototype normalized longest-chain height using an exponent estimated from MM. That contaminated the nominal MM-free ablation. It was corrected before freezing the release: the chain feature is now the raw order-only exponent log(height)/log(N). A regression test checks this directly. The former generic label random_interval_order was narrowed to random_unit_interval_order because the generator uses equal-length intervals. All figures above come from the corrected source and regenerated campaign.

## Interpretation and limits

This is a model-adequacy screen for a declared synthetic challenge, not a manifold-likeness theorem. Positive examples are fixed-cardinality binomial sprinklings, not Poisson-process replicas. Negative generator definitions are known; only challenge seeds are held out. The five-layer adversary matches MM on tuning samples but retains measurable N0/R and N1/R residuals; it is not claimed to be a perfect multi-bin match.

The benchmark does not establish curved-spacetime calibration, universal non-manifold rejection, physical spacetime reconstruction, GR or quantum gravity.

## Reproduction and outputs

Run from the complete local release root:
python3 benchmarks/cr014_joint_order_inference.py --train-reps 32 --cal-reps 32 --test-reps 32 --negative-reps 24 --out-dir results/cr014

The full local package includes per-case evaluations, conformal p-values, feature metrics, tuning parameters, split manifest, summary, and a source/output SHA-256 receipt. A second full run produced byte-identical output CSVs.
