# Symtropy World Experiment Comparator v0.1

A fail-closed, metric-specific run-comparability validator for WORLD-EXPERIMENT-CONTRACT-001.

## Scope and claim ceiling

The tool validates both run manifests against the repository's Draft 2020-12 schema, verifies locally referenced artifact bytes against declared SHA-256 digests, and checks metric-specific prerequisites. It also cross-binds the declared scenario, initial-state, build, physics-settings, toolchain-lock and observation-schedule digests to exactly one typed evidence artifact of the corresponding kind; a repeated matching field without its source artifact is not sufficient. It does not calculate task success, action regret, physical error, infer causal descendants, attest receipt issuers, prove actual process isolation, or decode and compare pixels.

- `COMPARABLE`: declared v0.1 prerequisites matched and all referenced local artifact byte streams were verified. It does **not** mean the metric score was computed.
- `NON_COMPARABLE`: at least one required declared field differs.
- `INVALID`: malformed schema, failed execution, unsafe path, missing artifact, conflicting reference, or byte-integrity failure.
- `UNSUPPORTED`: a required qualification is absent, requested scope exceeds v0.1, or an artifact URI is not locally resolvable.

No network access is performed. Artifact URIs must be root-relative local files. Absolute paths, URI schemes, traversal, Windows path separators/drives, and symlinked evidence paths are rejected. The verifier enforces per-file and total-artifact size limits. The evidence root is treated as immutable: the comparison report output path must resolve outside it, so the CLI cannot overwrite a manifest or referenced evidence file. A run is considered complete only with an explicit zero exit code. Non-null references must also use their contract-defined evidence kind (for example, a budget profile cannot be relabelled as generic metadata).

`render-context` only qualifies a matched render context with candidate-visible image references; it does not prove pixel equality. Use the independent capture/pixel auditor (#1999/#2008). `physical-fidelity` checks the existence and scope of matched evaluator-held measurement references and simulator outputs; it does not score physical error.

## Run

From the repository root, prepare a directory containing both manifests and every local artifact they reference:

```bash
python3 -m pip install 'jsonschema>=4.18,<5'
python3 tools/world-experiment-comparator/compare.py \
  --evidence-root /path/to/evidence-root \
  --left runs/control.json \
  --right runs/intervention.json \
  --metric task-success \
  --metric action-utility \
  --out comparison.json
```

Optional scope override: `--scope task-success=same_build_cross_process`. The v0.1 tool deliberately rejects unsupported cross-platform and real-world deployment claims.

The report binds exact left and right manifest byte streams via SHA-256 references and includes field-level metric results. SHA-256 establishes byte identity; it does not authenticate who issued a receipt or verify issuer signatures. Source-owner qualification remains a separate trust boundary. For multi-run effect estimates, repeated looks, confidence sequences, stopping decisions and Pareto-frontier certification, feed eligible pair evidence into the existing #6806 anytime-valid tournament. This comparator does not compute an effective sample size or statistical claim.

Exit code: 0 only when every requested metric is `COMPARABLE`; 1 for `NON_COMPARABLE` or `UNSUPPORTED`; 2 for invalid input/evidence. Output ordering is deterministic for identical manifest bytes, requested metrics, scope overrides, and comparator source.

## End-to-end conformance fixture

The directory `fixtures/paired-corridor/` contains two synthetic manifests and every local evidence file they reference. It is a comparator wiring/conformance example only: the embedded evaluation reports are fixture placeholders, not model scores or benchmark measurements.

From the repository root:

```bash
python3 tools/world-experiment-comparator/compare.py \
  --evidence-root tools/world-experiment-comparator/fixtures/paired-corridor \
  --left control.json \
  --right intervention.json \
  --metric task-success \
  --out /tmp/paired-corridor-comparison.json
```

The expected disposition is `COMPARABLE` for the task-success *inputs and evidence prerequisites*, with a `declared_intervention` causal-delta entry. This does not mean the sample's task outcome was evaluated or that the intervention caused a result. The output is intentionally outside the immutable evidence root.

## Metric contracts

- `task-success`: validates prerequisites for comparing task-evaluation reports under matching scenario, qualified initial state, build, policy, observation, and budget. It does not read or score outcome reports.
- `render-context`: validates same-build renderer/observation context and candidate-visible image captures. It does not assert equality of decoded image data.
- `action-utility`: requires candidate-visible `action_prediction` artifacts conforming to `benchmarks/action-utility/schemas/candidate-action-prediction.v0.1.schema.json`, plus evaluator/owner-internal `evaluation_report` artifacts. The comparator validates the prediction document, binds its run ID and action-space digest to the manifest, and verifies exact artifact bytes. It does not score or evaluate the predictions. Oracle outcomes and scored regret remain evaluator-only/owner-internal. Policy/model identities may differ by design; evaluator, hidden-state, future and post-intervention privileges are unsupported. Sequential PRNG streams do not qualify branch-stable shared exogenous draws, even when a common seed or coupling label is supplied.
- `physical-fidelity`: validates simulator outputs against matched evaluator-held physical measurement artifacts in a qualified domain and declared budget profile. Engine identity may vary as the system under test. It does not calculate physical error.
- `replay-equivalence`: requires matching build, qualified initial state, policy, intervention, action-space schema when present, execution-trace bytes, and appropriate event-addressed/recorded draw-ledger evidence. A scalar seed or sequential PRNG namespace alone does not qualify replay.

## Tests

```bash
python3 -m unittest discover -s tools/world-experiment-comparator/tests -v
```

Tests use temporary evidence roots and deliberately exercise digest corruption, traversal, symlinks, non-local URIs, build mismatch, missing qualification, privilege leakage, missing captures, physics-measurement scope, action-space mismatch, and sequential-randomness limitations.
