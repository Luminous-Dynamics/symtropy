# Space-economy integration slice v0.7.2

This docs/schema tranche is a child of Symtropy #8116 and parent #1759. It is reviewed in [draft PR #8117](https://github.com/Luminous-Dynamics/symtropy/pull/8117); it does not modify the frozen benchmark corpus or claim Rust/physical validation.

Files:
- PHYSICAL_MODEL_STATE_ENVELOPE_V0_1.schema.json — strict JSON Schema for completed, provenance-bound model-run receipts; open Git sources and closed vendor releases are both supported while artifact digests remain mandatory.
- PHYSICAL_MODEL_STATE_ADAPTER_V0_1.md — evidence admission boundary, next implementation slice and dated baseline ordering.
- SPACE_PHYSICAL_MODEL_BASELINE_AUDIT_V0_1.md — detailed model capability, license, availability and data-identifiability audit for Kessler@home v2, MOCAT-SSEM, OPUS, ORDEM, LEGEND and the launch-cost dataset.
- PHYSICAL_MODEL_STATE_ENVELOPE_NEGATIVE_CONTROLS_V0_1.md — structural/semantic challenge matrix, including closed-source provenance controls.
- scripts/validate_physical_model_state_schema.py — reproducible schema-only positive and negative conformance tests.
- .github/workflows/physical-model-state-schema.yml — focused schema-validation workflow.
- requirements-schema-validation.txt — pinned jsonschema validator dependency.

Claim ceiling: schema validation establishes record shape/admission-class constraints only. It does not establish model fidelity, calibration, population completeness, policy quality or operational safety. The Rust semantic admission validator is not implemented in this slice. No external physical model has been executed.
