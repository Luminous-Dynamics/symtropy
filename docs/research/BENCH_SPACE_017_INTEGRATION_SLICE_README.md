# Space-economy integration slice v0.7.0

This docs/schema tranche is a child of Symtropy #8116 and parent #1759. It is reviewed in [draft PR #8117](https://github.com/Luminous-Dynamics/symtropy/pull/8117); it does not modify the frozen benchmark corpus or claim Rust/physical validation.

Files:
- PHYSICAL_MODEL_STATE_ENVELOPE_V0_1.schema.json — strict JSON Schema for completed, provenance-bound model-run receipts, with synthetic inputs constrained to TEST_ONLY admission.
- PHYSICAL_MODEL_STATE_ADAPTER_V0_1.md — boundary, model family comparison, admission rules and implementation plan.
- PHYSICAL_MODEL_STATE_ENVELOPE_NEGATIVE_CONTROLS_V0_1.md — frozen structural/semantic challenge matrix.
- scripts/validate_physical_model_state_schema.py — schema-only positive and negative conformance tests.
- .github/workflows/physical-model-state-schema.yml — focused schema-validation workflow.
- requirements-schema-validation.txt — pinned jsonschema validator dependency.

Claim ceiling: schema validation establishes record shape/admission-class constraints only. It does not establish model fidelity, calibration, population completeness, policy quality or operational safety. The Rust semantic admission validator is not implemented in this slice.
