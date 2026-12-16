# RBE uncertainty and compositional benchmark v0.1

## Motivation

Two 2026 research results shape this benchmark:

- Badr, Stadler & Ottelin, *Ecological Modelling* 519 (2026), 111649, DOI: 10.1016/j.ecolmodel.2026.111649, reviews uncertainty in environmentally extended MRIO analysis and distinguishes aggregation, balancing/structural assumptions, valuation, source data, stochastic uncertainty and inter-model variation. It identifies joint effects as a major open problem.
- Schulte, Jakobs & Lupton, *Journal of Industrial Ecology* 30 (2026), 665–681, DOI: 10.1007/s44498-026-00048-6, explains why disaggregation-share correlations matter and develops standard, generalized and hybrid Dirichlet methods.

The second paper reports that ignoring correlations in one German carbon-footprint application overestimated national-footprint uncertainty by 46%. This is a case-specific result, not a universal correction factor.

## Separate probability structures

### Unconstrained model parameters

RBE's small EEIO reference model uses Latin hypercube sampling and a declared Gaussian copula for technical coefficients, final demand and environmental extension factors.

The Gaussian correlation matrix represents latent-normal dependence. It must not be reported as the Pearson correlation of arbitrary transformed marginals. Dependence matrices are assumptions until estimated and validated from suitable data.

Each draw is screened for the productive Leontief condition. Invalid model-domain draws are counted, not silently discarded. Uncertainty in parameters is separate from uncertainty across model structures.

### Compositional allocation shares

Allocation shares satisfy (x_i \geq 0) and \(\sum_i x_i=1\). The simplex constraint induces dependence. A standard Dirichlet reference sampler is implemented for:
- S1: no share information, using the flat-simplex maximum-entropy case;
- S2: positive best-guess means with a numerically maximum-entropy standard-Dirichlet concentration.

RBE reproduces the paper's reference concentration of approximately 6.3645 for mean shares [0.1, 0.3, 0.6].

RBE does not implement:
- S3 generalized Dirichlet with component-specific uncertainty;
- S4 hybrid Dirichlet for partially missing share information;
- joint uncertainty between the aggregate total and its composition.

The external MIT package `maxent_disaggregation` is the comparator for these cases. It has not been installed/executed in the restricted runtime; no head-to-head superiority claim is made.

## Required output

Every uncertainty artifact should preserve:
- input IDs, units, evidence status and source registry references;
- method and distribution family;
- dependence or covariance structure;
- seed and draw count;
- invalid/model-domain draw counts;
- quantiles and covariance/correlation matrices;
- source and code hashes;
- interpretation limits and calibration status.

## Paired uncertain aggregate and composition

The RBE reference implementation also has a paired-sample allocation interface. It accepts parent-total draws and simplex-share draws aligned by row, preserves that pairing during allocation, and reports covariance between the aggregate and each share/child allocation. It does not estimate dependence. The upstream sampler or assumption must provide the joint draws and an explicit dependence ID; independently reordering either input destroys the joint relationship. A synthetic fixture tests the contract but is not an empirical relationship.

Source inspection of the current public `maxent_disagg` wrapper shows the aggregate and share samples are generated in separate calls and multiplied row-wise; the wrapper documentation describes them as sampled independently. This is appropriate when independence is intended. RBE's paired interface is an extension point for preserving an explicitly supplied joint relationship, not a replacement for the upstream package's more complete generalized/hybrid Dirichlet share methods.

## Benchmark gates

1. Reproduce published standard-Dirichlet reference values.
2. Match external package S1/S2 moments and covariance on common fixtures.
3. Test S3/S4 against the external generalized/hybrid implementation.
4. Verify simplex sum-to-one and parent-total conservation per draw.
5. Compare independent, correlated and stress dependence while holding marginal distributions fixed.
6. Test coverage and tail calibration on known data-generating processes.
7. Separate parameter, composition, aggregate, source, valuation and structural uncertainty.
8. Scale from small dense examples to larger systems only after numerical stability and performance profiling.

## Current implementation status

The RBE local reference implementation covers the Gaussian-copula EEIO example and standard Dirichlet S1/S2. The examples are synthetic. No empirical covariance or national calibration is present.
