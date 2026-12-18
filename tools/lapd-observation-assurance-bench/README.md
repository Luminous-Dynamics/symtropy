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
  --corpus docs/research/space/LAPD_001_OBSERVATION_EVIDENCE_CORPUS_V0_1.json \
  --artifact-root .
```

The runner emits a deterministic JSON receipt containing the exact corpus-byte SHA-256, the caller-supplied source commit, case-level expected/actual dispositions and the synthetic-only claim ceiling. Exit codes: 0 all expected results matched; 1 one or more case dispositions mismatched; 2 malformed arguments, corpus, fixture, mutation path or input.

The runner hashes the raw and processed fixture files directly, compares SHA-256 and byte count, parses their strict JSON structures, and binds each raw sample's value, unit, quality, censoring, frame and authenticated sequence to the evidence record. It invokes AERO-WEFT's actual `evaluate_cycle` API from explicit policy and sensor-capture inputs, and evaluates each evidence record's dependency graph through the existing orbital-assurance invalidation owner. The standalone raw and processed payload schemas are versioned separately from the observation-evidence envelope. A processed artifact is tied to its pipeline digest and exact parent-raw bytes; its synthetic pass-through values are also checked against the source observation. Artifact paths must be normalized relative paths whose canonical files remain under `--artifact-root`; absolute paths, traversal components, missing files and symlinks that escape the root are rejected. The corpus-byte digest in the receipt is also computed from the exact input bytes.

The DCC reference profile currently defines metadata only; DCC XSD, XMLDSig and accreditation-scope validation are tracked in #8256 and have not been implemented. The raw/processed fixture hashes are actual file hashes. Other digest-shaped values in v0.1 (calibration certificate, configuration, firmware/model references, timing policy and pipeline identity) are synthetic sentinels; they are not authenticated artifacts, signatures or certificates. The source commit argument is shape-checked and recorded, not fetched or authenticated. Direct dependencies are pinned to versions in the repository's root lockfile; this isolated crate does not yet have its own committed `Cargo.lock`, so transitive dependency resolution is not fully frozen.

## Composition boundary

- Consumes the existing AERO-WEFT temporal-assessment result. It checks the assessment's policy digest, input evidence references, disposition, gaps and claim compatibility; it does not recreate clock synchronization or infer time from sequence/cycle IDs.
- Enforces LAPD-specific article serial/revision, configuration, calibration, measurand, raw-data, sample-disposition, uncertainty/covariance ordering, model, test and replay bindings. Saturation must be represented as a censored observation with a retained bound; it cannot be encoded as an exact observed value or silently discarded. Required identifiers, anomaly fields, sample quality/statistical semantics and packet/sample sequence uniqueness are checked fail-closed.
- Does not replace the existing orbital-assurance dependency-invalidation engine. The next integration increment will pass its invalidation results through a versioned dependency-reference contract rather than copying its graph algorithm.
- Uses strict Serde structures with unknown-field rejection. The companion `validate_schema.py` step validates the Draft 2020-12 interchange schemas and all frozen fixtures; the Rust runner separately enforces typed decoding and domain admission rules.

## Current limitations

- The synthetic corpus is intentionally small (7 positive and 31 negative controls); it is a regression oracle, not a statistically representative operational risk estimate.
- Covariance is a declared 2×2 profile in v0.1 and is explicitly ordered by `covariance_sample_ids`; the evaluator rejects an ordering mismatch. Extend the schema and evaluator together before accepting larger matrices.
- The runner binds synthetic raw/processed JSON fixture bytes to structured sample projections, checks byte counts and parent lineage, and confines paths. It does not yet implement a general sensor-format decoder, verify hardware signatures, authenticate issuers/laboratories, validate firmware/model binaries or prove a real calibration chain. The processed fixture is a deliberately simple identity transformation demonstration, not a scientific algorithm benchmark. The 38-case package is synthetic and its other digest-shaped identifiers are sentinels.
- A PASS means only that this evaluator matched the frozen synthetic oracle. It does not prove instrument accuracy or regulatory/ECSS/flight compliance.
- No local Rust compiler is available in the authoring environment. Source has not been compiled, formatted, linted or executed here; the scoped workflow is intended to provide those independent checks.
