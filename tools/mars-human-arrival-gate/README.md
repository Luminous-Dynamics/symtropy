# Mars human-arrival evidence gate

Dependency-free Python reference evaluator for the mission-level gate defined in Symtropy issue #8164.

Run:
```bash
python -m unittest discover -s tools/mars-human-arrival-gate -p 'test_*.py' -v
python tools/mars-human-arrival-gate/reference.py --contract docs/tech/fixtures/mars_human_arrival_gate_v0_1.json --evidence docs/tech/fixtures/mars_human_arrival_evidence_template_v0_1.json --scope-id UNASSIGNED_CANDIDATE_DISTRICT --as-of-mars-sol 0
```

The empty evidence template must return DEFER. The CLI returns exit code 0 only for PASS; FAIL and DEFER return non-zero.

This evaluator checks record consistency only. It does not authenticate signatures or source bytes, accredit reviewers, verify scientific truth, authorize robot actuation, certify hardware, or approve crew arrival. The claim ceiling is evidence aggregation only.
