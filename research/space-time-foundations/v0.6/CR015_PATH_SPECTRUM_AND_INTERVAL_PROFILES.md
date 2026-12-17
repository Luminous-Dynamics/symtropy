# CR-015 — Path spectra, path sharing and interval-conditioned order profiles

## Question

Does the full maximal-chain length distribution add evidence beyond the ordering fraction and interval abundance, and can it be spoofed by non-manifoldlike causal orders?

## Method

The implementation accepts only a strict transitive-closure relation matrix. It computes the Hasse reduction, adds virtual source/sink endpoints, and uses exact arbitrary-precision dynamic programming to count maximal paths by length. Ten boundary features summarize path lengths, entropy, path throughput and pairwise path sharing. Twenty more features summarize maximal paths conditioned on open-interval cardinality bins 0–1, 2–5, 6–15 and 16+.

The 2D reference calculation implements Aghili, Bombelli & Pilgrim (2018), EPJC 78:744, Eqs. (8)–(10), using exact rational arithmetic for the alternating finite sum. Exact arithmetic controls numerical cancellation; it does not remove the leading-order assumption in the published derivation.

## Published baseline reproduction

| N | Independent fixed-N 2D binomial sprinklings | Analytic peak | Simulated peak | Analytic FWHM | Simulated FWHM | Relative L1 curve error |
|---:|---:|---:|---:|---:|---:|---:|
| 50 | 300 | 9 | 9 | 5 | 4 | 14.09% |
| 100 | 100 | 12 | 12 | 6 | 6 | 4.38% |

The peak and width of the aggregate mean curve align well; individual realizations remain variable. The L1 metric is descriptive, not a calibrated goodness-of-fit p-value.

## Explicit exact-spectrum counterexample

A 20-event 2D sprinkling produced 50 maximal paths with histogram {3:4, 4:4, 5:13, 6:17, 7:10, 8:2}. A disjoint union of interior chains with virtual endpoints reproduces every bin exactly, but requires 231 interior events.

| Observable | Sprinkling | Disjoint-chain mimic |
|---|---:|---:|
| Events | 20 | 231 |
| Paths | 50 | 50 |
| Mean path length | 5.62 | 5.62 |
| Normalized path entropy | 0.8772 | 0.8772 |
| Expected shared interior events across two uniform paths | 1.3860 | 0.0924 |
| Throughput Gini | 0.3063 | 0 |
| Relation fraction | 0.5316 | 0.0172 |

Thus even an exact full-histogram match is not sufficient. Path overlap and independent order observables break this particular mimic.

## Same-split feature ablation

| Feature set | Positive true-dimension coverage | Negative compatibility |
|---|---:|---:|
| CR-014 21 features | 179/192 (93.23%) | 0/576 |
| CR-015 path-only 30 features | 178/192 (92.71%) | 0/576 |
| Combined 51 features | 182/192 (94.79%) | 0/576 |

Four negative families are tested, 144 cases per family. The feature set was not evaluated on a sealed unknown family; only challenge seeds are held out. With 32 calibrators per candidate stratum, p-value resolution is 1/33. Positive controls are fixed-cardinality binomial flat-Minkowski sprinklings, not Poisson or curved-spacetime controls.

## Software comparison and claim ceiling

PyCauset's public guide documents validation, Hasse links, longest chains, layers, intervals and Myrheim–Meyer dimension. This is a scope comparison only; no matched-input correctness, speed or peak-memory contest has been run. CR-015 establishes neither a universal manifold classifier nor curved-spacetime reconstruction, a validated d'Alembertian, GR dynamics or quantum gravity.

## Reproduction

Run tests and byte compilation first:
    python3 -m pytest -q tests
    python3 -m py_compile benchmarks/*.py tests/*.py

The full CR-015 source, frozen results, seed manifest and digest receipt are included. The expensive path-extraction campaign was executed and independently replayed in separate N=128 and N=256 batches; report tables are derived from the frozen instance-detail CSV by cr015_report_tables.py.
