# Embodied Reality Spatial Contract Bench v0.1

Dependency-free Python semantic reference validator for schema version symtropy.spatial-observation/0.1.

## Run

    python3 -m unittest discover -s tools/embodied-reality-spatial-contract-bench/tests -v

    python3 tools/embodied-reality-spatial-contract-bench/validate.py \
      tools/embodied-reality-spatial-contract-bench/fixtures/spatial-observations-v0.1.json \
      --now-ns 10000000000

The semantic validator uses only the Python standard library. An additional JSON Schema conformance test runs when the optional jsonschema package is installed.

## Admission

- REJECTED: malformed or internally inconsistent.
- EVIDENCE_ONLY: valid record but not eligible as a metric measured-observation candidate.
- METRIC_OBSERVATION_CANDIDATE: passes preflight only; not authenticated, physically validated or authorized.

The record digest is a deterministic hash of sorted compact JSON under this Python implementation. It is not an RFC 8785/JCS cross-language digest or source authentication.

## Test coverage

Positive and negative controls cover provenance non-promotion, unknown scale, clock mapping/freshness, strict unknown-field rejection, malformed JSON-shaped values, frame conventions, transform direction, quaternion normalization, covariance symmetry/PSD, measured-source bindings, duplicate identity/sequence and reference hashing.

## License

Apache-2.0 OR MIT, consistent with Symtropy's permissive core lane.
