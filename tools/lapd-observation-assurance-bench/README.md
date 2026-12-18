# LAPD-001 Observation Assurance Benchmark

**Status:** source implementation and frozen synthetic test corpus. Local/CI execution must be reported separately from source creation.  
**Claim ceiling:** synthetic observation-evidence admission only. No physical metrology, environmental qualification, flight-readiness or mission-service claim is made.

## Run

From the repository root:

```bash
python -m pip install jsonschema==4.23.0
python tools/lapd-observation-assurance-bench/validate_schema.py
cargo fmt --manifest-path tools/lapd-observation-assurance-bench/Cargo.toml -- --check
cargo test --manifest-path tools/lapd-observation-assurance-bench/Cargo.toml
cargo run --manifest-path tools/lapd-observation-assurance-bench/Cargo.toml -- \
  --source-commit <40-hex-commit> \
  --corpus docs/research/space/LAPD_001_OBSERVATION_EVIDENCE_CORPUS_V0_1.json
```

The runner emits a deterministic JSON receipt containing the exact corpus-byte SHA-256, the caller-supplied source commit, case-level expected/actual dispositions and the synthetic-only claim ceiling. Exit codes: 0 all expected results matched; 1 one or more case dispositions mismatched; 2 malformed arguments, corpus, fixture, mutation path or input.

The direct dependency versions are pinned to versions already present in the repository's root lockfile. This isolated crate does not yet have its own committed `Cargo.lock`, so transitive dependency resolution is not fully frozen. The source commit argument is shape-checked and recorded; v0.1 does not query GitHub or authenticate that commit. The corpus digest is computed over actual input bytes. The fixture's 64-character content-digest values are deliberately synthetic sentinels, not hashes of real files or certificates.

## Composition boundary

- Consumes the existing AERO-WEFT temporal-assessment result. It checks the assessment's policy digest, input evidence references, disposition, gaps and claim compatibility; it does not recreate clock synchronization or infer time from sequence/cycle IDs.
- Enforces LAPD-specific article serial/revision, configuration, calibration, measurand, raw-data, sample-disposition, uncertainty/covariance ordering, model, test and replay bindings. Saturation must be represented as a censored observation with a retained bound; it cannot be encoded as an exact observed value or silently discarded. Required identifiers, anomaly fields, sample quality/statistical semantics and packet/sample sequence uniqueness are checked fail-closed.
- Does not replace the existing orbital-assurance dependency-invalidation engine. The next integration increment will pass its invalidation results through a versioned dependency-reference contract rather than copying its graph algorithm.
- Uses strict Serde structures with unknown-field rejection. The companion `validate_schema.py` step validates the Draft 2020-12 interchange schemas and all frozen fixtures; the Rust runner separately enforces typed decoding and domain admission rules.

## Current limitations

- The synthetic corpus is intentionally small (6 positive and 24 negative controls); it is a regression oracle, not a statistically representative operational risk estimate.
- Covariance is a declared 2×2 profile in v0.1 and is explicitly ordered by `covariance_sample_ids`; the evaluator rejects an ordering mismatch. Extend the schema and evaluator together before accepting larger matrices.
- The runner compares declared and observed digest strings; source-byte hashing is separate. It does not authenticate signatures, issuers, calibration laboratories or hardware.
- A PASS means only that this evaluator matched the frozen synthetic oracle. It does not prove instrument accuracy or regulatory/ECSS/flight compliance.
- No local Rust compiler is available in the authoring environment. Source has not been compiled, formatted, linted or executed here; the scoped workflow is intended to provide those independent checks.
