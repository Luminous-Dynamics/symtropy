# eclipse-paired-bench

Rust evaluator for paired spacecraft illumination interventions.

It requires exactly 14 independent trajectories and four declared lighting-condition IDs per trajectory. Frame IDs, ordering, and reference poses must match across each lighting sibling. It computes per-condition coverage and trajectory-level error summaries, then all six pairwise lighting contrasts with deterministic cluster-bootstrap intervals over trajectories (not frames).

The evaluator accepts pose estimates or explicit abstentions. Paired accuracy effects are computed only where both lighting siblings produced estimates; coverage is reported separately so selective abstention cannot be hidden as improved accuracy. It also reports latency and energy only when supplied, together with explicit measurement-method labels.

Run:

    cargo fmt --manifest-path tools/eclipse-paired-bench/Cargo.toml -- --check
    cargo test --manifest-path tools/eclipse-paired-bench/Cargo.toml
    cargo clippy --manifest-path tools/eclipse-paired-bench/Cargo.toml --all-targets -- -D warnings
    cargo run --quiet --manifest-path tools/eclipse-paired-bench/Cargo.toml -- research/spacecraft/eclipse-paired-known-answer-v0.1.json

The checked-in fixture is synthetic and is not derived from ECLIPSE HIL imagery or labels. Dataset access/licensing, annotations, and commercial-use rights remain a separate gate.
