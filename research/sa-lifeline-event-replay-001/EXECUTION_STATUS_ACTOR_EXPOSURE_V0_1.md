# Execution status — Actor Exposure Frontier v0.1

- Python 3.13.5 reference implementation: executed.
- Unit tests: 50/50 passed.
- Independent cutoff oracle: 27/27 combinations matched. Frozen challenge panel: 30 cases enumerated and unique.
- Local synthetic performance: median 2.608 ms / 100 events, 27.661 ms / 1,000, 293.311 ms / 10,000 (five runs each). Maximum-of-five observed; not p95, not production/SOTA.
- Python byte-compilation: passed.
- Draft 2020-12 ledger schema: validated against synthetic ledger with `jsonschema` (PASS). Output schema JSON parsed successfully.
- Synthetic CLI online/retrospective smoke: PASS. Online view qualified 1 event and excluded the late-recorded acknowledgement; retrospective view qualified 2 events and explicitly marked the late acknowledgement as recorded after decision time.
- Rust implementation: not started.
- GitHub Actions for the new PR head: not yet checked / pending.
- Production integration: not performed.
- Real actor delivery/access data: none; no actor exposure claim is made.
- Physical, operational or cognitive validation: not performed.

No SOTA win or large-scale performance claim is made.

