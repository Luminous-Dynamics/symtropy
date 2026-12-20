# Symtropy resource-aware batch search — research v0.1

This is an independent Python reference for the gap between static batch route selection and post-selection physical-resource admission. It is intended to stack on Symtropy PR #8118.

## Run

```bash
bash run-tests.sh
python3 benchmark_resource_aware_search.py
```

Requires Python 3.10+; standard library only.

## Local qualification

- 27/27 tests pass with `ResourceWarning` promoted to an error.
- Includes 80 seeded random small instances checked against a separate Cartesian-product oracle.
- `benchmark-results.json` records seven repetitions for each case with 3–8 demands and four route candidates per demand on Python 3.13.5 / Linux x86_64.
- At eight demands there are 65,536 possible combinations; branch-and-bound explored 10,838 search steps, with 1,525 capacity prunes and 4,934 objective-bound prunes. Median 80.647 ms; nearest-rank p95 83.713 ms in this synthetic local run.

These qualify only the Python reference and synthetic fixtures. They do not qualify the Symtropy Rust crate, live capacity evidence, route generation, reservations, dispatch or physical assets.

## Files

- `resource_aware_search.py` — bounded exact search and independent interval-capacity accounting.
- `test_resource_aware_search.py` — adversarial, deterministic and randomized oracle-differential tests.
- `benchmark_resource_aware_search.py` — repeatable synthetic scaling harness.
- `benchmark-results.json` — captured local benchmark output.
- `../../docs/tech/RESOURCE_AWARE_BATCH_SEARCH_V0_1.md` — architecture, industry baseline and benchmark protocol.

## Boundaries

Exact only over caller-supplied route candidates. One frozen evidence snapshot per physical resource per search. Concurrent use over half-open intervals, not period-total quotas. No source authentication, resource reservation, distributed coordination or dispatch authority. One scalar objective is solved per run; no unreviewed multiobjective weights.
