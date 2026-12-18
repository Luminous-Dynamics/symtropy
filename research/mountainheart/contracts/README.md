# Mountainheart Machine-Readable Contracts v0.1

This directory introduces proposed JSON Schema contracts for site candidates, benchmark definitions, and architectural design options. The fixtures are deliberately synthetic.

## Files

- site-candidate.schema.json — listing lead, parcel identity, claims, and hard-gate state.
- benchmark-definition.schema.json — metric formula, unit, functional boundary, method, acceptance rule, and maturity.
- design-option.schema.json — strategy, revision, site/programme references, hard constraints, performance profile, and decision state.
- fixtures/ — synthetic examples only.

The evidence-record contract is described in the parent EVIDENCE_MODEL_V0_1.md. A standalone schema file may be split out when its field semantics and validator behavior are stable.

## Semantics that JSON Schema alone cannot establish

Schema validation checks structure, not truth. A conforming site candidate may still be misidentified; a URL may be invalid or stale; a claimed water right may not exist; a benchmark may use an unfair boundary; and an option may violate an engineering constraint.

A future semantic validator must enforce:
- site claims remain UNVERIFIED until corroborated by appropriate evidence;
- missing hard-gate evidence never becomes a pass;
- failed legal / safety / ecological gates block selection;
- benchmark comparisons require functional equivalence and compatible boundaries;
- model outputs, field observations, statutory records, and professional judgements remain distinct;
- any change to source, method, configuration, or validity period invalidates dependent claims as required.

## Validation status

These schemas and fixtures are authored research artifacts. They have not yet been executed with a Draft 2020-12 validator in this PR. No CI result, real-property data validation, or design feasibility is claimed. The next implementation slice is a deterministic validator plus positive, malformed, boundary, and adversarial negative fixtures, followed by exact-head CI.