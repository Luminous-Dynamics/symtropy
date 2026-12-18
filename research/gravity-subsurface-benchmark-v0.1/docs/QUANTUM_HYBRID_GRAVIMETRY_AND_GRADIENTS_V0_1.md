# Quantum-assisted hybrid gravimetry and gradient sensing — v0.1

Date: 17 December 2026

## Research motivation

Two 2026 field-facing programmes should influence GRAV-SENSE instrument and survey design.

1. Shettell et al., *Scientific Reports*, published 2 November 2026, report a transportable atomic gravimeter providing routine microGal-level calibration to two mobile spring gravimeters during a seven-day, 24 km² survey. The authors describe suppression of instrumental drift using asynchronous absolute-reference comparisons where positioning was reliable. This motivates an absolute-reference + mobile-relative architecture; it is not a guaranteed noise specification for another instrument/site.
2. Capponi et al., EGU26-7526, describe a differential quantum gravimeter acquiring acceleration and vertical gradient together, mounted on a robotic carrier and paired with spectral GPR across three outdoor sites. This is a conference contribution/project update, not a completed peer-reviewed benchmark or proof of general detection limits.

## Paradigm shift

Treat the instrument and inverse problem as one experimental-design system:

- An absolute quantum reference can calibrate mobile relative gravimeters and constrain their drift.
- A differential vertical baseline can add gradient measurements that emphasize near-field sources differently from absolute gravity.
- GPR, magnetic, EM or seismic modalities can add independent constraints, provided their measurement operators and petrophysical relationships are explicit.
- Co-located channels are not automatically independent: position, attitude, tilt, timing, calibration and common-reference uncertainties create cross-covariance.

## Executed synthetic ambiguity demonstration

Two axis-aligned rectangular prisms are constructed to have exactly the same down-positive gravity at one reference station by density rescaling.

| Hypothesis | Horizontal footprint | Depth interval | Density contrast |
|---|---:|---:|---:|
| Shallow compact | 200 × 200 m | 80–350 m | 600 kg/m³ |
| Deep broad | 400 × 400 m | 400–800 m | 865.10 kg/m³ |

At the reference point, both give 1.01293991 mGal (difference zero by construction). A 1 m vertical differential baseline measures:

| Observable | Shallow | Deep |
|---|---:|---:|
| d(g_down)/d(elevation_up) | −92.94 E | −32.91 E |

The difference is 60.03 E in this synthetic construction. The derivative and signs are explicitly defined as `d(g_down)/d(elevation_up)`; they must not be silently mapped to another manufacturer's `Gzz` convention.

The code also sweeps differential baselines from 0.25 to 5 m and computes gravity profiles away from the matched reference station. That wider profile can itself distinguish the models; the example does not show that gradient is always necessary or universally superior.

## Limits

- Two synthetic homogeneous prisms only; one reference station matched by construction.
- No atomic sensor, spring gravimeter, robot, GPR, measured calibration history, realistic sensor covariance or field data.
- Hypothetical gradient noise calculations are scenario arithmetic, not a device specification.
- The exact prism reference is separately compared with 24-point tensor Gauss–Legendre volume integration. This does not qualify any physical differential gravimeter.
- This is an identifiability demonstration, not instrument or field-performance validation.

## Next experiments

### Hybrid calibration schedule
Simulate two relative gravimeters with separate bias/random-walk drift and one absolute reference. Compare no calibration, initial-only tie, daily reference, adaptive cadence and occupation/base-tie strategies. Sweep calibration uncertainty, relative noise, temperature/transport effects, GPS availability and common-mode drift. Report held-out drift RMSE, bias, interval coverage, time/cost and calibration visits.

### Dual-observable acquisition
Compare acceleration-only, gradient-only and joint acceleration+gradient survey designs under matched field cost. Evaluate depth-to-top, target mass/volume, family discrimination and decision loss; include cross-channel covariance and baseline/attitude uncertainty.

### Robotic multi-physics
Co-register gravity/gradient and GPR, retaining instrument position, attitude, timestamp, calibration and footprint. Run leave-one-modality-out tests and incorrect petrophysical-coupling controls.

## Proposed qualification targets (not achieved)

- At matched survey time, the hybrid calibration schedule must reduce held-out drift error with paired uncertainty intervals over at least 30 independent campaign seeds.
- Joint acceleration+gradient should reduce a predeclared depth/target decision loss or interval width at calibrated coverage versus acceleration-only, at matched full cost.
- Gradient sign, tensor convention, baseline direction, length and units must pass independent prism/Harmonica or instrument-reference tests.
- Propagate shared position, tilt, clock and calibration errors across channels.
- Field claims require traceable calibration records and independent surveyed/borehole-constrained truth.

## References

- Shettell et al. (2026), *Field-deployable hybrid gravimetry: projecting absolute accuracy across a remote 24 km² survey via daily quantum calibration*, Scientific Reports, 2 November 2026. https://doi.org/10.1038/s41598-026-78297-5
- Capponi et al. (2026), *Field Deployment of a Differential Quantum Gravimeter on a Robotic Multi-Physics Platform*, EGU General Assembly 2026, EGU26-7526. https://doi.org/10.5194/egusphere-egu26-7526
- Harmonica prism gravity coordinate and component convention: https://www.fatiando.org/harmonica/latest/api/generated/harmonica.prism_gravity.html


## Multi-station gravity control

The seven-station eastward profile at −500, −300, −150, 0, 150, 300 and 500 m has a gravity-difference vector with Euclidean norm 1.128971 mGal. With the intentionally simplified independent equal-variance assumption, the noise-whitened separation norm is `||delta_g|| / sigma`. This demonstrates that the selected models are distinguishable by off-axis gravity stations too. The differential-gradient result is complementary local sensitivity at a gravity-matched reference point, not evidence that gradient always replaces or outperforms a spatial gravity survey.
