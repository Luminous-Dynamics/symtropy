# LAPD-001 Observation Assurance Benchmark

**Status:** source implementation and frozen synthetic test corpus. Local/CI execution must be reported separately from source creation.  
**Claim ceiling:** synthetic observation-evidence admission only. No physical metrology, environmental qualification, flight-readiness or mission-service claim is made.

## Run

From the repository root:

```bash
python -m pip install jsonschema==4.23.0
python tools/lapd-observation-assurance-bench/validate_schema.py
cargo fmt --manifest-path tools/aeroweift-sensor-time-evidence/Cargo.toml -- --check
cargo test --manifest-path tools/aeroweift-sensor-time-evidence/Cargo.toml --all-targets
cargo clippy --manifest-path tools/aeroweift-sensor-time-evidence/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path tools/orbital-assurance-bundle-bench/Cargo.toml -- --check
cargo test --manifest-path tools/orbital-assurance-bundle-bench/Cargo.toml --all-targets
cargo clippy --manifest-path tools/orbital-assurance-bundle-bench/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path tools/lapd-observation-assurance-bench/Cargo.toml -- --check
cargo test --manifest-path tools/lapd-observation-assurance-bench/Cargo.toml --all-targets
cargo clippy --manifest-path tools/lapd-observation-assurance-bench/Cargo.toml --all-targets -- -D warnings
cargo run --manifest-path tools/lapd-observation-assurance-bench/Cargo.toml -- \
  --source-commit <40-hex-commit> \
  --corpus docs/research/space/LAPD_001_OBSERVATION_EVIDENCE_CORPUS_V0_1.json \
  --artifact-root .
```

The runner emits a deterministic JSON receipt containing the exact corpus-byte SHA-256, the caller-supplied source commit, case-level expected/actual dispositions and the synthetic-only claim ceiling. Exit codes: 0 all expected results matched; 1 one or more case dispositions mismatched; 2 malformed arguments, corpus, fixture, mutation path or input.

The runner hashes the raw and processed fixture files directly, compares SHA-256 and byte count, parses their strict JSON structures, and binds each raw sample's value, unit, quality, censoring, frame and authenticated sequence to the evidence record. It invokes AERO-WEFT's actual `evaluate_cycle` API from explicit policy and sensor-capture inputs, and evaluates each evidence record's dependency graph through the existing orbital-assurance invalidation owner. The LAPD adapter recomputes the SHA-256 of the canonical temporal-policy fields before evaluating them; the independent Python validator checks this across the full frozen corpus and confirms the stale-policy negative. Shared-clock timing also requires each sensor's clock-profile digest to match the policy's exact profile digest. The standalone raw and processed payload schemas are versioned separately from the observation-evidence envelope. A processed artifact is tied to its pipeline digest and exact parent-raw bytes; its synthetic pass-through values are also checked against the source observation. Artifact paths must be normalized relative paths whose canonical files remain under `--artifact-root`; absolute paths, traversal components, missing files and symlinks that escape the root are rejected. The corpus-byte digest in the receipt is also computed from the exact input bytes.

The DCC reference profile currently defines metadata only. A synthetic DCC-reference fixture exercises the JSON Schema with artifact, XSD, signature and accreditation statuses explicitly NOT_CHECKED/NOT_VERIFIED; no actual DCC XML/XSD, byte, XMLDSig or accreditation-scope verifier has been implemented. The raw/processed fixture hashes are actual file hashes. Other digest-shaped values in v0.1 (calibration certificate, configuration, firmware/model references, timing policy and pipeline identity) are synthetic sentinels; they are not authenticated artifacts, signatures or certificates. The source commit argument is shape-checked and recorded, not fetched or authenticated. Direct dependencies use exact manifest versions, but this isolated crate does not yet have a committed `Cargo.lock`; transitive dependency resolution is not fully frozen.

## Composition boundary

- Constructs the existing AERO-WEFT owner types from explicit policy and sensor-capture inputs, calls `aeroweift_sensor_time_evidence::evaluate_cycle`, and binds the returned temporal disposition/gaps to the requested claim. A separate `temporal_inputs` graph node binds the exact serialized request; `NEG-040` changes the current source without refreshing the claim and must invalidate the dependent root. It does not recreate clock synchronization or infer time from sequence/cycle IDs.
- Enforces LAPD-specific article serial/revision, configuration, calibration, measurand, full raw/processed artifact manifest, sample-disposition, uncertainty/covariance ordering, model, test and replay bindings. The dependency graph binds the serialized `RawDataset` manifest (including the processed-to-raw parent path/digest) separately from direct byte hashing. Saturation must be represented as a censored observation with a retained bound; it cannot be encoded as an exact observed value or silently discarded. Required identifiers, anomaly fields, sample quality/statistical semantics and packet/sample sequence uniqueness are checked fail-closed.
- Calls the existing orbital-assurance `evaluate_graph` runtime API on the evidence record's dependency graph. The LAPD claim is rejected as STALE when a required dependency closure is invalidated; unrelated changes can remain CURRENT. The full dependency inventory (article identifiers, firmware, test procedure/environment and federated registry receipts) still needs expansion under #8244.
- Uses strict Serde structures with unknown-field rejection. The companion `validate_schema.py` step validates six Draft 2020-12 schemas (evidence, corpus, DCC reference, raw artifact and processed artifact), plus the raw/processed fixtures; the Rust runner separately enforces typed decoding and domain admission rules.

## Current limitations

- The synthetic corpus is intentionally small (7 positive and 39 negative controls); it is a regression oracle, not a statistically representative operational risk estimate.
- Covariance is a declared 2×2 profile in v0.1 and is explicitly ordered by `covariance_sample_ids`; the evaluator rejects an ordering mismatch. Extend the schema and evaluator together before accepting larger matrices.
- The runner binds synthetic raw/processed JSON fixture bytes to structured sample projections, checks byte counts and parent lineage, and confines paths. It now calls AERO-WEFT and orbital-assurance owner APIs, but those compositions have not yet been compiled or executed locally. It does not yet implement a general sensor-format decoder, DCC XML/XSD validation, XMLDSig verification, SANAS scope verification, authenticated firmware/model binaries or a real calibration chain. The processed fixture is a deliberately simple identity transformation demonstration, not a scientific algorithm benchmark. The 46-case package is synthetic and its non-artifact digest-shaped identifiers are sentinels.
- A PASS means only that this evaluator matched the frozen synthetic oracle. It does not prove instrument accuracy or regulatory/ECSS/flight compliance.
- No local Rust compiler is available in the authoring environment. Source has not been compiled, formatted, linted or executed here; the scoped workflow is intended to provide those independent checks. DCC work is currently a profile/schema research artifact tracked in #8256, not a parser implementation.
