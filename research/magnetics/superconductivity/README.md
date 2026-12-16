# Superconducting conductor evidence and benchmark track

Status: research/evidence proposal v0.1.0.

This track sits beside the existing research/magnetics work. It covers MgB2 PIT/IMD wire, fine-filament cables, joints and complete cryogenic service. It does not add superconductivity physics to Symtropy's rigid-body runtime, and makes no claim of improved material performance.

Published results vary in temperature, field, orientation, strain, electric-field criterion, voltage-tap length, geometry and current-density denominator. Jc, Je and paper-defined Jet are not interchangeable. Strand-loss estimates, simulations and total-cable calorimetry are separate evidence classes.

Contents:
- PROTOCOL_V0_1.md: research questions, comparator rules, system boundaries and proposed gates.
- schemas/conductor_evidence.schema.json: strict Draft 2020-12 evidence envelope.
- fixtures/: synthetic known-answer and deliberately invalid records.
- tools/validate.py and tests/: evidence, arithmetic and claim-ceiling checks.
- evaluator/: dependency-free Rust matched-transport primitives.
- data/benchmark_registry.csv: contextual source records with comparability limits.

Run:
    python3 -m pip install -r research/magnetics/superconductivity/requirements.lock
    python3 research/magnetics/superconductivity/tools/validate.py
    python3 -m unittest discover -s research/magnetics/superconductivity/tests -v
    cargo test --manifest-path research/magnetics/superconductivity/evaluator/Cargo.toml

Passing these checks establishes record validity, not physical correctness. Rust tests are delegated to the path-scoped GitHub workflow when no local Rust toolchain is available.
