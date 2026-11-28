# space-geometry-witness

Independent Rust producer for a pinhole-camera spacecraft pose measurement Jacobian.

The producer emits scorer_rows.jacobian and scorer_rows.weights, which can be checked by the separate space-observability-bench. It also emits per-landmark projections and residuals plus a digest of the exact input bytes.

Run:

    cargo fmt --manifest-path tools/space-geometry-witness/Cargo.toml -- --check
    cargo test --manifest-path tools/space-geometry-witness/Cargo.toml
    cargo clippy --manifest-path tools/space-geometry-witness/Cargo.toml --all-targets -- -D warnings
    cargo run --quiet --manifest-path tools/space-geometry-witness/Cargo.toml -- research/spacecraft/space-geometry-known-answer-v0.1.json

This is a model-specific research instrument. It supports only an undistorted pinhole camera in v0.1 and does not authenticate supplied calibration, geometry, pose, or correspondences.
