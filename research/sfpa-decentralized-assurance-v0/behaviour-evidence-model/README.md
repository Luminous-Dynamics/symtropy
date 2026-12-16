# FAS-BEHAV-01 behavioural evidence model

## Status

**Deterministic metrics/decision-policy oracle only — 12 tests authored; exact-head CI pending.**

A dependency-free Rust reference model for calibration reporting and a
non-authoritative escalation policy.

## Status and limits

This crate is **not a cheat detector** and contains no learned model, training
pipeline, real-player telemetry, classifier, proof, signature or sanctions
engine. It operates on supplied probability/label records and frozen policy
fixtures only.

Its decision type intentionally has no ban, kick, state-mutation or FAS
certificate action. The only outputs are:
- `NoEscalation`;
- `SoftReview`;
- `HumanReview`;
- `NotAssessable`.

A model score cannot certify a transition, authorize a competitive-state
change, or independently sanction a player.

## Calibration metrics

For a supplied cohort, the evaluator reports:
- Brier score;
- equal-width expected calibration error (ECE);
- precision and recall at an explicitly declared threshold;
- false-positive rate;
- raw confusion counts and denominators;
- separate per-group metrics using opaque fixture group IDs, without inferring sensitive traits.

The sample cohort's prevalence is reported. Metrics must not be transferred
between a balanced synthetic cohort and a production game's base rate.

## Fail-closed assessment context

An output is not assessable when its telemetry is incomplete, the observation
window is malformed or stale, the game ruleset/feature schema/model/calibration
digests do not match the active profile, the cohort is out of distribution, or
the model's declared confidence is below policy.

A moderate score produces only a reversible review signal. A high score
escalates to human review. The policy never creates a ban decision.

The 15 authored tests cover known-answer calibration arithmetic, confusion
metrics, subgroup false-positive disparity, rare-base-rate precision, stale and
out-of-distribution abstention, digest mismatch, malformed windows and the
absence of any sanction/finality decision variant.

## Run

```sh
cargo fmt -- --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
