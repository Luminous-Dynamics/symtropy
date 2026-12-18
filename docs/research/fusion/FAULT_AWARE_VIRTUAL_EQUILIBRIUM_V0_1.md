# Fault-aware virtual equilibrium reconstruction: research programme v0.1

**Status:** benchmark specification and research proposal. No model robustness result is claimed.
**Scope:** offline research on tokamak equilibrium reconstruction from non-magnetic inputs and, separately, virtual magnetic diagnostics where magnetic measurements are available for evaluation.
**Safety boundary:** not qualified for plasma control, disruption avoidance, or operator decisions.

## Why this is now a priority

Clean reconstruction accuracy is not a sufficient measure of virtual-sensor safety. Roy et al. (arXiv:2612.19575, submitted 12 Dec 2026) report that two MAST virtual-sensor networks with almost identical clean field errors (6.08% and 6.09%) had materially different single-probe-fault failure rates (40.7% and 71.2%). Their fault is a half-gain probe, their sustained magnetic-axis error threshold is 3 cm, and they examine whether a subspace-residual check flags the error. The paper reports replication on later discharges and across network seeds. These are preprint results, not yet peer-reviewed.

This is a direct warning for any learned equilibrium estimator: the model's apparent accuracy can conceal fragile dependence on one input channel.

Primary reference:
- Samrendra Roy et al., *Clean accuracy does not predict how a virtual sensor responds to one faulty sensor*, arXiv:2612.19575, https://arxiv.org/abs/2612.19575

## Paradigm shift

Move from "best point estimate of psi" to a qualified state-estimation contract:

1. **Estimate the state and its observability.** Separate directly constrained quantities, indirectly inferred quantities, and unidentifiable quantities. A low residual does not prove that the state is identifiable.
2. **Treat every input channel as a possible fault source.** A sensor/current/profile input has provenance, validity, expected range, fault model and independent checks.
3. **Predict, detect, isolate, recover.** The pipeline must produce a reconstruction, a fault alarm, an isolation hypothesis, and a safe fallback or abstention.
4. **Score the detector together with the estimator.** A fault that produces a wrong answer but is detected is different from a plausible, unflagged wrong answer.
5. **Use temporal physics as a fault discriminator.** A single frame can be plausible while the time trajectory violates current diffusion, circuit dynamics, or conservation constraints.
6. **Preserve a fixed fallback.** The fallback must be specified before the test cohort is opened; do not tune it on evaluation labels.

## Benchmark protocol

### Data partitions

- Group all splitting and resampling by discharge/shot. Never split frames from the same shot across train and test.
- Fit normalization, PCA, feature selection, calibration and thresholds on training/calibration shots only.
- Keep a clean held-out cohort and a separate fault-injection evaluation cohort.
- Freeze architecture selection and detector thresholds before the final audit.
- For FEC zero-shot MAST, do not use MAST equilibrium labels for training, calibration, validation, threshold selection, or model selection. The challenge rules allow input-only operations; follow the official rules and disclose any leaderboard-based selection.
- Report DIII-D and MAST independently. Averages can hide transfer collapse.

### Fault families

Apply faults independently and in combinations, with exact seeds and injection manifests:
- Gain: 0.5x, 0x, 1.5x and polarity inversion where physically meaningful.
- Offset: fixed and slowly drifting offsets.
- Stuck-at: constant, quantized and stale/replayed values.
- Dropout: contiguous missing windows and random missing samples.
- Timing: bounded timestamp shift, clock drift and incorrect resampling.
- Noise: variance inflation, impulsive spikes and heavy-tailed contamination.
- Cross-channel: swapped channels, duplicated channels and correlated common-mode errors.
- Geometry/configuration: incorrect coil sign, wrong conductor association, stale geometry revision and missing conductor rows.
- Kinetic diagnostics: missing Thomson channels, chord-position error, calibration scale error and profile timing mismatch.
- Compound faults: two simultaneous faults and one fault plus an out-of-distribution plasma regime.

Fault amplitudes must be bounded by physically meaningful instrument ranges where known. Synthetic injections are not substitutes for measured fault distributions.

### Required metrics

Report per-shot distributions and confidence intervals, not only pooled frame averages.

| Metric | Definition |
|---|---|
| Clean reconstruction | Official FEC composite and each component metric |
| Fault failure rate | Fraction of shots with a sustained error above the predefined physical threshold |
| Undetected failure rate | Failure rate after excluding detected faults; primary safety metric |
| Detection recall | Fraction of injected faults flagged |
| False alarm rate | Fraction of clean shots incorrectly flagged |
| Isolation accuracy | Correct input channel/fault family among detected faults |
| Recovery gain | Reduction in state error after fixed fallback/recovery |
| Abstention quality | Risk vs coverage curve, including selective risk |
| Calibration | Coverage of nominal 90/95/99% prediction sets |
| Temporal consistency | Residuals of current diffusion and circuit/GS constraints over time |
| Worst-channel dependence | Maximum performance degradation from any single-channel fault |
| Compute | p50/p95 latency, memory, CPU/GPU and throughput |

### Provisional acceptance targets

These are proposed engineering gates, not published industry standards:
- Clean FEC score: no more than 0.005 absolute degradation against the same architecture without fault hardening.
- Undetected sustained 3 cm axis-error rate: <= 1% across the registered single-fault test suite.
- Fault detection recall: >= 99% for the registered high-severity faults.
- Clean false-alarm rate: <= 1%.
- Isolation accuracy: >= 95% among detected single faults.
- 95% uncertainty interval empirical coverage: 93–97% on clean held-out shots and separately reported under each shift.
- Recovery: at least 50% reduction in median state error versus faulted, unrecovered output; no claim of safety if recovery increases tail risk.
- Report 100% of injected fault cases, including failures and unsupported cases. No silent dropping.

Do not collapse these metrics into one scalar until the safety-critical failure rate is separately gated.

## Architecture hypothesis: independent evidence paths

Use three partially independent routes:
- **Physics route:** explicit coil Green response, free-boundary Grad-Shafranov solve, plasma current/profile and temporal diffusion.
- **Learned route:** machine-normalized local constitutive/profile inference, with geometry and machine boundary conditions kept outside learned components.
- **Consistency route:** independent residuals from GS, current conservation, time evolution, input-channel parity and geometric topology.

The estimator should not be allowed to certify itself. A separate monitor consumes the outputs and the raw input provenance. When routes disagree beyond calibrated tolerances, emit a degraded-state or abstention result.

A stronger long-term direction is a joint space-time variational formulation: learn transferable constitutive/current-diffusion terms, while a deterministic geometry-specific solver enforces machine boundary conditions and the equilibrium equation. The recent Euler–Lagrange cross-tokamak entry reports G=0.9223 and identifies coupling equilibrium and current diffusion as a next step. Our hypothesis is to unify these while adding observability and fault contracts, not to claim the underlying Euler–Lagrange or Grad–Shafranov ideas as new.

## Ablations required

1. Clean-trained model.
2. Fault-aware training only.
3. Residual detector only.
4. Fault-aware training + detector.
5. Temporal consistency only.
6. Independent physics fallback only.
7. Full ensemble with abstention and fixed recovery.
8. Same clean score, deliberately different architecture/seed models to test whether robustness ranking is independent of clean ranking.

## Anti-gaming controls

- Fix all thresholds on calibration shots, never test shots.
- Publish injection seeds and full per-case outcomes.
- Do not report only average faults or only the easiest channels.
- Include polarity inversion, channel swaps, timing errors and geometry mapping errors.
- Keep clean and corrupted cohort identifiers linked but separate.
- Run the official scorer unchanged for clean metrics.
- A detected fault is not a successful reconstruction; report both.
- A model that abstains on everything does not pass: report coverage and selective risk.

## Execution plan

P0:
- Freeze the exact FEC starter/scorer/data revision and the current PR head.
- Add deterministic fault-injection functions to the independent Python oracle first.
- Add a small synthetic suite with known injected faults and expected detector behavior.
- Add shot-grouped audit manifest and metrics schema.
- Compare the physics route and learned route on exactly the same shots.

P1:
- Integrate input-channel provenance and the existing channel-aggregated Green basis.
- Add temporal residuals and independent fallback.
- Evaluate DIII-D clean and faulted cohorts; preserve MAST zero-shot restrictions.
- Publish complete per-channel breakdowns.

P2:
- Validate against real instrument fault records and independent diagnostics.
- Run cross-machine and cross-regime tests beyond the two-machine benchmark.
- Only then consider control-system integration studies, separately reviewed by plasma-control and safety specialists.

## Non-claims

This programme does not establish that synthetic faults represent actual hardware failures, that EFIT is ground truth, that an uncertainty interval guarantees physical correctness, or that a virtual sensor is suitable for real-time control. A public benchmark score is not a safety case.
