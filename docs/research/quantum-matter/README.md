# Quantum Matter Assurance (QMA)

QMA is a research programme for autonomous discovery, mechanism identification, and evidence-qualified study of exotic quantum phases: supersolids, superfluids, exciton condensates, topological phases, quantum crystals, and driven-dissipative states.

This directory defines the **research/evidence interface** for QMA inside Symtropy. It does not add a quantum many-body solver to the rigid-body physics engine.

## System boundary

- **External physics solvers** remain responsible for their native numerical methods: exact diagonalization, DMRG/tensor networks, quantum Monte Carlo, path-integral Monte Carlo, mean-field approximations, neural quantum states, or experiment-specific reconstruction.
- **QMA discovery methods** may propose parameter points, observables, interventions, phase descriptors, and candidate mechanisms. Their search traces must be auditable.
- **Symtropy's research/evidence layer** validates run metadata, provenance, numerical checks, cost accounting, control coverage, and claim-to-evidence references. It must not silently reinterpret a solver result as physical truth.
- **Independent evaluation** holds reference labels and oracle phase maps outside the discovery process. Labels are used only after the search trace is frozen.
- **Experimental claims** require actual measurement provenance. Synthetic fixtures and literature-transcribed values remain explicitly identified as such.

## Current contents

- `QMA_DISCOVERY_ASSURANCE_PROTOCOL_V0_1.md`: benchmark design, baseline families, scoring, and qualification gates.
- `schemas/qma_run_evidence.schema.json`: versioned JSON Schema for a solver/experiment result envelope.
- `fixtures/`: valid and deliberately invalid known-answer fixtures.
- `tools/validate_fixtures.py`: schema and semantic checks for the fixtures.
- `.github/workflows/qma-evidence-contract.yml`: path-scoped validation workflow.



## Superconductivity phase profile

- `SUPERCONDUCTIVITY_PHASE_PROFILE_V0_1.md`: distinct superconductivity witnesses, anomalous-metal separation, device-level holdouts, and rhombohedral-graphene data requirements.
- The profile reuses this QMA evidence envelope. It adds no automatic discovery state and does not convert resistance-only observations into a superconductivity claim.

## Evidence language

The schema deliberately does not provide a `CONFIRMED_DISCOVERY` state. The strongest automated disposition is `QUALIFIED_FOR_REVIEW`. Independent reproduction and experimental validation remain distinct subsequent activities.

A passing JSON/schema validator establishes only that an evidence envelope is structurally and semantically well-formed. It does not establish that the underlying physics is correct.

## Run locally

```bash
python3 -m pip install -r docs/research/quantum-matter/requirements.lock
python3 docs/research/quantum-matter/tools/validate_fixtures.py
```


## Rhombohedral graphene benchmark

- RHOMBOHEDRAL_GRAPHENE_BENCHMARK_V0_1.md: device-held-out phase-discovery benchmark and data-ingestion gate.
- schemas/rhombohedral_device_manifest.schema.json: device/stacking/measurement provenance manifest with no discovery-facing phase labels.
- data/rhombohedral_dataset_manifest.csv and data/rhombohedral_dataset_files.csv: DOI/record conflict register and known file inventory.
- tools/validate_graphene_manifest.py and tests/: schema and leakage negative controls.

The first release remains a provenance audit until all source archives are downloaded, hashed, inventoried and mapped to independent device identities.


- schemas/rhombohedral_split_manifest.schema.json and tools/validate_device_splits.py: executable checks that device, batch, paper and raw-file groups do not cross partitions.
- tests/test_graphene_splits.py and split fixtures include device-alias, raw-file-alias, batch, paper, literature-only and hidden-label leakage negatives.
