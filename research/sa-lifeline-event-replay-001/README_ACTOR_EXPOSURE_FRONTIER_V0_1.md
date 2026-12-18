# Actor Exposure Frontier v0.1

A standard-library-only reference prototype for source-version-bound delivery, ingestion, access, acknowledgement and attestation evidence with separate event and audit-recording cutoffs.

## Run tests

```bash
python3 -m unittest discover -s tests -p 'test_actor_exposure_frontier.py' -v
python3 -m py_compile tools/build_actor_exposure_frontier.py
```

## Run synthetic example

```bash
python3 tools/build_actor_exposure_frontier.py \
  --public-frontier research/sa-lifeline-event-replay-001/public-frontier.synthetic.json \
  --ledger research/sa-lifeline-event-replay-001/actor-exposure-ledger.synthetic.json \
  --actor-id actor-pseudonym-a \
  --decision-at '2026-09-29T12:00:00+02:00' \
  --audit-as-of '2026-09-29T12:00:00+02:00'
```

For the retrospective view, use `--audit-as-of '2026-09-29T15:00:00+02:00'`. The late-recorded acknowledgement is then visible only as retrospective corroboration (`recorded_after_decision=true`), not as online information available at noon.

The fixture is synthetic. It is not evidence about any actual operator, employee, household or decision-maker.

## Files

- `tools/build_actor_exposure_frontier.py` — deterministic actor-exposure builder.
- `tests/test_actor_exposure_frontier.py` — 48 adversarial tests and a 27-case independent cutoff oracle sweep.
- `research/sa-lifeline-event-replay-001/ACTOR_EXPOSURE_FRONTIER_V0_1.md` — specification and claim ceiling.
- `research/sa-lifeline-event-replay-001/public-frontier.synthetic.json` — synthetic upstream public frontier.
- `research/sa-lifeline-event-replay-001/actor-exposure-ledger.synthetic.json` — synthetic delivery/access examples.
- `benchmarks/ACTOR_EXPOSURE_BENCHMARK_PANEL_V0_1.json` — 30 frozen challenge cases.
- `benchmarks/LOCAL_MICROBENCH_2026-12-18.json` — initial local synthetic scale measurements (not an SOTA comparison).
- `schemas/actor-exposure-ledger.schema.json` — Draft 2020-12 structural schema.

## Claim ceiling

This proves only the reference semantics exercised by local synthetic tests. It does not prove human cognition, comprehension, attention, intent or actual reading. A verified digest is not by itself authentication. The real Gauteng fixture still has no actor receipt records, so real actor exposure remains NOT_ESTABLISHED.

