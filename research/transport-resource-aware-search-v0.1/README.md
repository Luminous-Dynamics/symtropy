# Resource-aware batch search — reference v0.1

This research slice explores the gap between static batch route selection and post-selection physical-resource admission. It is intended to stack on Symtropy PR #8118.

It includes a deterministic Python reference search, an independent Cartesian-product oracle for tiny cases, adversarial tests, and a synthetic scaling harness. The model is exact only over caller-supplied route candidates. It is not a reservation or dispatch system, does not authenticate source evidence, and does not establish candidate-pool completeness.

Run with Python 3.10+:

```bash
./run-tests.sh
python3 research/benchmark_resource_aware_search.py
```

Local authoring result: 27/27 tests passed, including 80 seeded randomized oracle comparisons. Synthetic scaling results are captured in `benchmark-results.json`; they are not a production or SOTA comparison.
