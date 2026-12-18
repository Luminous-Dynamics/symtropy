# GRO-Bench evaluators

This package contains three deterministic, synthetic-only evaluation modes:

1. gro-decision-evaluator validates the static model/action oracle, recomputes service-floor feasibility, and emits model-wise loss, regret, minimax and explicitly unqualified illustrative expected-loss receipts.
2. gro-viability-evaluator computes a finite-horizon robust viability kernel from a fully declared finite transition table, choosing one state-feedback action that must work across every registered model and disturbance.
3. gro-manifest-semantic-validator checks cross-field claim, provenance, reference, checksum, evidence-class and probability-basis rules. It does not run JSON Schema validation or authenticate sources.

Neither evaluator authorizes real-world actions or establishes climate, physical, field or institutional validity.

## Run the decision oracle

From the repository root:

    cargo test -p gro-decision-evaluator --all-targets
    cargo run -p gro-decision-evaluator -- --output /tmp/gro-decision-receipt.json

## Run the viability oracle

From the repository root:

    cargo test -p gro-decision-evaluator --all-targets
    cargo run -p gro-decision-evaluator --bin gro-viability-evaluator -- --output /tmp/gro-viability-receipt.json

Both receipts bind the exact input bytes with SHA-256 and omit wall-clock timestamps so repeated runs over identical bytes and evaluator versions are reproducible.

## Validate a synthetic site manifest

From the repository root:

    cargo run -p gro-decision-evaluator --bin gro-manifest-semantic-validator -- --input docs/research/global-resilience-observatory/GRO_MANIFEST_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json --output /tmp/gro-manifest-semantic-receipt.json

The command exits successfully only when its cross-field semantic rules pass. It explicitly records that structural JSON Schema validation and source authentication were not performed. Run a separate Draft 2020-12 validator before source qualification.

## Semantic manifest validation

From the repository root:

    cargo run -p gro-decision-evaluator --bin gro-manifest-semantic-validator -- --input docs/research/global-resilience-observatory/GRO_MANIFEST_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json --output /tmp/gro-manifest-semantic-receipt.json

This checks cross-field claim/status, geometry, checksum, evidence-reference, evidence-class, model-weighting, feasibility and field/outcome claim rules. v0.1 rejects decision expected-loss, all-model/conditional admissibility, CVaR, field-validation and outcome-demonstration claims until the required typed evidence contracts exist. It is not JSON Schema validation; run a separate Draft 2020-12 validator first. A semantic receipt explicitly records structural schema validation and source authentication as not performed.

## Claim limits

- The decision oracle's model weights are explicitly unqualified. Weighted expected loss is emitted only as a sensitivity demonstration.
- Minimax loss and minimax regret apply to the finite declared synthetic model set.
- Robust viability applies only to the fixture's declared states, finite disturbances, horizon and transition rules.
- Manifest semantic validation checks cross-field conditions only; it does not run JSON Schema or source-authenticity validation.
- The viability oracle assumes the current state identifier is fully observed. Partial observability requires an information-state or belief-state extension.
- A deterministic receipt proves replay of this evaluator over these bytes; it does not prove that the models, evidence or safe set describe reality.

## Implementation notes

The crate is registered in the root Cargo workspace and has a targeted test step in .github/workflows/ci.yml. Do not interpret a queued workflow as a passing test.
