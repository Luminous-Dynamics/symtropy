# Orbital Fragment Ancestry Benchmark v0.1

**Owner:** Symtropy issue [#8151](https://github.com/Luminous-Dynamics/symtropy/issues/8151)

**Status:** synthetic, open-world contract and evaluator. No live catalogue association, breakup attribution, orbit determination, collision probability, legal identity, or removal authority is claimed.

## Why this benchmark exists

ESA's 2026 Space Environment Report identifies a growing population of detected objects that cannot yet be linked to a known launch or fragmentation event. Existing research already addresses fragmentation detection, backward reconstruction, and event-epoch estimation. This benchmark does not claim to invent those methods. It defines a leakage-resistant, open-world evaluation contract around their outputs.

The key distinction is:

`tracklet != object hypothesis != catalogue association != event membership != parent hypothesis != legal identity`

Unknown source, unresolved, and out-of-domain outcomes are first-class. The evaluator rejects a bundle that omits the explicit `UNKNOWN-SOURCE` alternative or upgrades a probabilistic hypothesis into ownership or operational authority.

## Contents

- `schema/v0.1/corpus.schema.json`: machine-readable corpus contract.
- `fixtures/v0.1/cases.json`: six synthetic event cases, split across train/calibration/test for contract testing only.
- `schema/v0.1/receipt.schema.json`: generated receipt contract, including source commit and code/schema/corpus digests.
- `scripts/validate_corpus.py`: standard-library-only independent structural/semantic validator and descriptive metrics.
- `scripts/validate_schemas.py`: Draft 2020-12 schema and generated-receipt conformance checks (dev dependency pinned in `requirements-dev.txt`).
- `tests/test_validator.py`: adversarial controls, including event-split leakage, optional parent-family holdout, unknown-class omission, evidence-reference integrity, time-cutoff leakage, OMM GP semantic promotion, and authority promotion.

## Run

```bash
python3 -m pip install -r requirements-dev.txt
python3 -m unittest discover -s tests -v
python3 scripts/validate_schemas.py
python3 scripts/validate_corpus.py fixtures/v0.1/cases.json --source-commit <40-hex-commit>
```

No network access or provider query is performed. The JSON Schema may be checked separately with a Draft 2020-12 validator where available; the Python reference validator intentionally has no third-party dependency.

## Benchmark design rules

1. Split by the complete fragmentation event, never by fragment row.
2. Split by event family in every benchmark; enable parent-family holdout only as a separately declared OOD split where sample size permits. The base six-event fixture does not claim parent-family generalization.
3. Keep event membership, parent attribution, event time, and event mechanism as separate outputs.
4. Keep an explicit unknown-source class in every parent posterior.
5. Do not treat launch-family summaries as per-fragment event-membership truth.
6. Treat OMM GP mean elements as SGP4 mean-element products, not precision OD or covariance.
7. Reject observations after the historical evidence cutoff and evidence references that do not resolve within the case.
8. Report coverage-risk curves, abstentions, calibration, and unknown-source recall; do not report accuracy alone.
9. Do not combine the metrics into one scalar.

The six-case seed validates schema/evaluator behaviour only. Its train/calibration/test labels are fixture design, not a statistically meaningful or chronological split; the base corpus does not enable parent-family OOD holdout. A production evaluation needs many independently adjudicated events, event-level and chronological holdouts, and cluster-aware confidence intervals. Each event's observations must be aggregated into one case so the event is the statistical unit.

## Current claim ceiling

A passing run establishes only that the validator correctly handles this frozen synthetic corpus and its declared semantic rules. It does not establish source attribution accuracy, completeness of the debris population, orbital-state truth, collision probability calibration, legal identity, ownership, consent, mission authorization, physical capture, or successful disposal.

## External challenger baselines

- Grattagliano, Montaruli & Di Lizia (2026), single-fragment stochastic event characterization: https://doi.org/10.1016/j.asr.2026.02.060
- Short-term breakup reconstruction with backward propagation, pruning, clustering and GMM uncertainty (2026): https://www.sciencedirect.com/science/article/pii/S0094576526000767
- DBSCAN-based breakup detection evaluated on Cosmos 2251–Iridium 33 and Intelsat 33E (2026): https://www.mdpi.com/2226-4310/13/5/396
- FATE/FRED early-stage fragmentation characterization (2025): https://www.sciencedirect.com/science/article/pii/S0094576525003418

These papers are not directly rank-comparable without matched inputs, labels, event-level splits, time horizon, and compute budgets.
