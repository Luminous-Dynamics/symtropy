# GRO-Bench evaluators

This package contains **five deterministic, synthetic-only evaluation modes**:

1. **Decision oracle** (gro-decision-evaluator) validates the static model/action matrix, recomputes service-floor feasibility, and emits model-wise loss/regret, minimax, same-budget regret and explicitly unqualified illustrative expected-loss receipts.
2. **Fully observed viability** (gro-viability-evaluator) computes a finite-horizon robust viability kernel from a declared finite transition table. One state-feedback action must work across every registered model and disturbance.
3. **Manifest semantic validation** (gro-manifest-semantic-validator) checks cross-field site-evidence claims, provenance references, checksums, evidence classes and probability-basis restrictions. It does not run JSON Schema validation or authenticate source publishers.
4. **Partial-observation viability** (gro-information-state-viability-evaluator) computes a finite set-valued belief-state viability kernel over (model structure, latent state) pairs. A policy selects actions from the observation-consistent belief set, not hidden model/state identity. The receipt includes all reachable policy rules and distinguishes reachable belief counts from all viable masks.
5. **Governed objective regimes** (gro-objective-regime-validator) checks regime chronology, authority-record presence, previous protected-invariant snapshots, separate amendment records and historical scoring dates. It does not authenticate signatures or establish legal authority.

Neither an evaluator authorizes real-world actions or establishes climate, physical, field, legal or institutional validity. All receipts bind the exact input bytes with SHA-256; semantic receipts explicitly disclose which validation layers were not performed.

## Run the decision oracle

From the repository root:

    cargo test -p gro-decision-evaluator --all-targets
    cargo run -p gro-decision-evaluator -- --output /tmp/gro-decision-receipt.json

## Run the fully observed viability oracle

    cargo run -p gro-decision-evaluator --bin gro-viability-evaluator -- --output /tmp/gro-viability-receipt.json

## Run the partial-observation viability oracle

    cargo run -p gro-decision-evaluator --bin gro-information-state-viability-evaluator -- --input docs/research/global-resilience-observatory/GRO_PARTIAL_OBSERVABILITY_VIABILITY_ORACLE_SYNTHETIC_V0_1.json --output /tmp/gro-information-state-viability-receipt.json

The belief-state evaluator:
- partitions possible model/state pairs using the shared observation vocabulary;
- applies every declared transition and disturbance;
- requires every possible next-observation belief to remain viable;
- emits the complete reachable policy tree through the finite horizon;
- reports reachable belief counts separately from the number of viable masks in the finite universe;
- assigns no probabilities to model structures, observations or disturbances.

The current power-set implementation is deliberately bounded: at most 12 model/state pairs, 20 time steps, 32 actions, 8 observation modes, 256 observation tokens, 16 observation alternatives per state, 64 disturbances per model and 100,000 total transitions. The original diagnostic observation fixture is idealized. The [three-sensor fault-budget fixture](../../../docs/research/global-resilience-observatory/GRO_THREE_SENSOR_FAULT_BUDGET_SYNTHETIC_V0_1.json) adds three-sensor one-/two-bit, five-sensor two-bit and common-mode error sets; see the [benchmark note](../../../docs/research/global-resilience-observatory/GRO_THREE_SENSOR_FAULT_BUDGET_BENCHMARK_V0_1.md). It is still synthetic and does not establish real sensor performance.

## Validate a synthetic site manifest

    cargo run -p gro-decision-evaluator --bin gro-manifest-semantic-validator -- --input docs/research/global-resilience-observatory/GRO_MANIFEST_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json --output /tmp/gro-manifest-semantic-receipt.json

This checks cross-field claim/status, geometry, checksum, evidence-reference, evidence-class, model-weighting, feasibility and field/outcome claim rules. v0.1 rejects decision expected-loss, all-model/conditional admissibility, CVaR, field-validation and outcome-demonstration claims until the required typed evidence contracts exist. It does not run JSON Schema Draft 2020-12 validation; run a separate structural validator first.

## Validate a governed objective regime

    cargo run -p gro-decision-evaluator --bin gro-objective-regime-validator -- --input docs/research/global-resilience-observatory/GRO_OBJECTIVE_REGIME_MINIMAL_SYNTHETIC_EXAMPLE_V0_1.json --output /tmp/gro-objective-regime-receipt.json

This checks:
- canonical UTC approval, effective and review timestamps;
- authorized-governing-body actor class and presence of authority/decision/signature/quorum/public-record references;
- non-reused regime IDs and a previous protected-invariant snapshot for every revision;
- protected-invariant identity, metric, operator, threshold and units;
- a separate amendment record when protected invariants change;
- objective-regime effective time against the event time of each scored outcome;
- revisable-objective identifiers and typed direction/target/priority fields.

The structural schema is GRO_OBJECTIVE_REGIME_SCHEMA_V0_1.json. Run it with a separate JSON Schema Draft 2020-12 validator before running the semantic CLI; the CLI does not invoke that schema itself.

The semantic validator does not authenticate signature references, check the actual mandate or legal jurisdiction of a governing body, verify public participation, or establish democratic legitimacy. Mycelix or another identity/governance layer must supply verifiable receipts; independent legal and community review remains a separate gate. An AI planner may propose a regime change but cannot authorize it.

The sensor fault-budget fixtures are covered by `tests/sensor_fault_tolerance.rs`; they test bounded Hamming-error tolerance, common-mode failure and persistent sensor power-domain failures.

The [persistent sensor-domain fixture](../../../docs/research/global-resilience-observatory/GRO_PERSISTENT_SENSOR_DOMAIN_RECOVERY_SYNTHETIC_V0_1.json) models two sensors sharing domain A, one sensor on independent domain B, persistent outages, common power loss and conservative repair actions. Its benchmark note documents the negative control with repair actions removed.

The frozen 14-case objective-regime fixture is:

    docs/research/global-resilience-observatory/GRO_OBJECTIVE_REGIME_VALIDATION_CASES_V0_1.json

## Claim limits

- The decision oracle's model weights are explicitly unqualified. Weighted expected loss is emitted only as a sensitivity demonstration.
- Minimax loss and minimax regret apply to the finite declared synthetic model set.
- Robust viability applies only to declared finite states, disturbances, horizon and transition rules.
- Partial-observation viability is set-valued; it is not a probabilistic POMDP, learned sensor model, sensor-placement optimizer or active-sensing scheduler.
- Manifest semantic validation checks cross-field conditions only; it does not run JSON Schema or source-authenticity validation.
- Objective-regime semantic validation checks record consistency only; it does not authenticate signatures, legal authority, public participation or legitimacy.
- A deterministic receipt proves replay of this evaluator over these bytes; it does not prove that the models, evidence or safe set describe reality.

## Implementation notes

The crate is registered in the root Cargo workspace. .github/workflows/ci.yml includes cargo test -p gro-decision-evaluator --all-targets. Do not interpret queued or pending workflow status as a passing test.
