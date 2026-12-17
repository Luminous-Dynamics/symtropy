# Embodied Reality Benchmark (ERB) v0.1

ERB is a family of independent qualification lanes. Do not collapse the lanes into one compensatory score.

## Lanes

1. **Contract and interoperability:** schema validity, explicit frame/clock/unit conventions, deterministic receipts, duplicate/reordered event handling, frame-epoch mismatch, provenance non-promotion and negative controls.
2. **Localization:** ATE, RPE, coverage, tracking loss/recovery and per-sequence outcomes on a pinned dataset revision and official protocol.
3. **Uncertainty:** NEES/NIS only when model assumptions are met; nominal 50/90/95% coverage, NLL where distribution assumptions justify it, sharpness, risk–coverage and subgroup calibration.
4. **Runtime/rendering:** CPU/GPU frame-work p50/p95/p99/max, missed deadlines, compositor/reprojection events, thermal throttling and power. Motion-to-photon requires external measurement and movement-phase reporting.
5. **Human experience:** validated cybersickness/comfort instruments, presence, embodiment, workload, task performance and withdrawals reported separately.
6. **Collaboration/trust:** cross-client identity/frame preservation, conflict and revocation handling, reconnect/replay, cross-clock mismatch and zero unauthorized mutation negatives.
7. **Efficiency:** energy per successful task at matched quality and comfort, not raw FPS alone.

## Baselines

Use dataset-specific baselines (e.g. OpenVINS/Basalt/Kimera for appropriate VIO lanes), official Hilti challenge scoring for Hilti, and OpenXR CTS for runtime conformance. These scores are not interchangeable. Pin source commit, compiler/toolchain, dependency lock, device, settings, dataset revision/license/split, calibration and run seed.

## Initial targets (research goals, not current results)

- At least 10% median ATE/RPE improvement over pinned baseline on at least three held-out sequences.
- No more than 5% regression on any critical sequence.
- Empirical 90%/95% pose-region coverage statistically consistent with nominal levels on held-out data.
- No silent fallback from unknown frame/scale/clock to assumed values.
- Zero unauthorized world mutations in adversarial controls.
- At least 20% energy-per-successful-task improvement only at matched task success, visual quality and comfort.
- For a challenge requiring 99% coverage, preserve the exact challenge protocol; never fabricate poses to satisfy coverage.

## Reporting

Report every sequence, not just pooled means. Include median, p95, worst case, bootstrap intervals, failures, no-pose count and excluded samples with reasons. Separate synthetic controls, public dataset results, hardware measurements and human studies. A queued/skipped CI check is not a pass.
