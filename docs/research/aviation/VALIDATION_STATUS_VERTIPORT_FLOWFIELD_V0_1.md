# Validation status — Vertiport Flowfield v0.1

Date: 2026-12-18

## Executed locally

- Python standard-library compile check: passed.
- Python unittest discovery: 13/13 passed.
- JSON parsing: case schema, synthetic fixture and source register parsed successfully.
- JSON Schema Draft 2020-12 validation of the synthetic fixture: passed in the authoring environment.
- CLI negative-control execution: the case correctly reports hard_gate_pass=false with one false-safe threshold classification. The expected failing gate is the purpose of this negative-control fixture.
- No physical dataset was scored. No CFD solver was executed.

## Not executed / not claimed

- No Rust compilation, Clippy, cargo test, Nix evaluation or CI result is claimed for this Python reference package.
- No full-scale FAA/NASA raw measurement data have been admitted.
- No physical wind-tunnel or field campaign has been executed.
- No CFD solver has been validated or ranked.
- No site has been declared safe, approved or certified.

## Reproduction

From repository root:

    python3 -m unittest discover -s tools/aeroweift-flowfield-reference -p 'test_*.py' -v
    python3 tools/aeroweift-flowfield-reference/flowfield_reference.py benchmarks/aero/vertiport-flowfield/fixtures/synthetic-single-rotor-criterion.json

The fixture is expected to fail its hard gate; it is a synthetic false-safe counterexample, not a measured aircraft result.
