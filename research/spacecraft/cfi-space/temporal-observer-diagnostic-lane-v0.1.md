# CFI-Space temporal observer diagnostic lane v0.1

Status: research adapter and synthetic contract fixtures; no physical or flight qualification.

Parent work: [#7943](https://github.com/Luminous-Dynamics/symtropy/issues/7943), [CFI-Space scorer](https://github.com/Luminous-Dynamics/symtropy/pull/7829), [Symthaea observer-only producer](https://github.com/Luminous-Dynamics/symthaea/pull/14072).

## Purpose

This adapter consumes optional `temporal_observer_witnesses` on candidate CFI-Space predictions and produces a separate diagnostic report. The normal CFI-Space disposition/fault-containment score is unchanged. The observer witness cannot alter, upgrade, downgrade or override a pose disposition.

The adapter scores delayed temporal prediction error against the observer's persistence baseline. It does not interpret representation surprise, manifold coherence, attention entropy or relative skill as pose confidence, anomaly probability, physical truth or sensor independence.

## Exact join and trust boundary

The candidate supplies each per-frame witness. The evaluator supplies the expected observer profile/model digests and a per-frame provenance binding. Each witness is joined against:
- the candidate manifest's episode, frame, sequence, timestamp and visible/RGB modality;
- the evaluator ledger's target, session, trajectory, sensor ID, source evidence ID, clock profile, calibration, ROI and preprocessing digests;
- the exact candidate source bundle SHA-256 and a digest recomputed from each frame payload byte slice.

The checked-in CFI fixtures are synthetic non-image payload records. Their per-frame digest therefore binds the exact UTF-8 payload token after `payload=`; it is not a raw camera image digest. A real image adapter must hash the actual raw frame bytes before decoding/cropping, preserve the digest through the observer call, and use an evaluator-owned acquisition binding. Even then, a digest is integrity evidence—not sensor/source authentication.

Any stale, duplicate, reordered, missing, extra, cross-episode or cross-trajectory identity; wrong clock/calibration/ROI/preprocessing/profile/model revision; malformed digest; unsupported schema; or violation of the observer-only flags fails closed. Where no temporal witness is supplied, the lane is explicitly empty rather than synthesizing zero-valued measurements.

## Forecast semantics

The standard horizons are fixed at 33 ms, 100 ms, 500 ms and 1 s. At a horizon with no matured sample, forecast error, persistence error, relative skill and lateness must remain null, while dropped/expired counts remain explicit. A nonzero sample count requires all corresponding statistics. The signed Q16.16 relative-skill field is accepted only when its sign agrees with the forecast-error versus persistence-error ordering (allowing quantization ties).

For each episode, the adapter uses the latest witness as the episode's cumulative horizon summary; it does not count every repeated per-frame cumulative metric as an independent sample. It first averages episode summaries within the evaluator-defined `(target, session, trajectory, sensor rig)` unit, then averages across independent units. This avoids inflating the effective sample size by treating frames as independent. Dropped/expired counts are reported from the latest episode witness, not added repeatedly across cumulative snapshots.

The scorer also reports mean motion surprise, coherence, attention entropy and encode/evolve overhead per independent unit. These are diagnostics only.

## Synthetic known-answer controls

The 2-frame fixture includes one warm-up witness with null forecast history and one observed witness with:
- one matured sample at 33 ms (model error below persistence error);
- explicit nulls for longer, not-yet-mature horizons;
- one dropped and one expired forecast count;
- fixed frame identity, profile/model and provenance joins;
- all observer-only/no-retention/no-actuation/no-pose-probability claims set to the required values.

Negative controls exercise missing/duplicate/reordered frames, cross-episode and stale identities, source-payload digest substitution, profile/model/provenance substitution, authority-flag changes, forecast null/count disagreement, and inconsistent persistence-skill sign. An observer report is invariant to candidate pose-disposition changes.

## Validation and reproduction

```sh
cargo fmt --manifest-path tools/cfi-space-bench/Cargo.toml -- --check
cargo test --manifest-path tools/cfi-space-bench/Cargo.toml
cargo clippy --manifest-path tools/cfi-space-bench/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/cfi-space-bench/Cargo.toml --bin cfi-space-temporal-observer-bench -- \
  --manifest research/spacecraft/cfi-space/fixtures/synthetic-candidate-manifest-v0.1.json \
  --ledger research/spacecraft/cfi-space/fixtures/temporal-observer-evaluator-ledger-v0.1.json \
  --predictions research/spacecraft/cfi-space/fixtures/temporal-observer-predictions-v0.1.json \
  --bundle-root .
python3 scripts/cfi-space-temporal-observer-challenger.py \
  --manifest research/spacecraft/cfi-space/fixtures/synthetic-candidate-manifest-v0.1.json \
  --ledger research/spacecraft/cfi-space/fixtures/temporal-observer-evaluator-ledger-v0.1.json \
  --predictions research/spacecraft/cfi-space/fixtures/temporal-observer-predictions-v0.1.json \
  --bundle-root .
```

The Python implementation is a test-only independent challenger, not a production dependency. The CI workflow compares its receipt byte-for-byte after canonical pretty JSON formatting.

## Claim ceiling

No pose uncertainty, calibrated anomaly probability, mission-safety score, physical sensor independence, source authentication, online learning, sensor command, actuator authority or maneuver authority is added. The output is a temporal diagnostics lane only.
