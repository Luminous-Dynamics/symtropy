# Grad–Shafranov residual diagnostics v0.1

**Implementation:** research/fusion-assurance/src/grad_shafranov.rs  
**Status:** independent finite-difference diagnostic with manufactured-solution Rust tests; CI execution pending.

## Purpose

The official Fusion Equilibrium Challenge scorer evaluates flux-map regression, q95/betaN, LCFS Hausdorff distance and psi-derived shape consistency. It does not directly score whether a submitted psi map satisfies the Grad–Shafranov force-balance equation for independently supplied pressure/current profiles.

Anulum's public report describes a score-finishing step that improves FEC metrics but can increase some GS-form residuals; it explicitly cautions that a high benchmark score does not itself certify force balance. This motivates reporting an independent physics residual alongside the official score rather than optimizing only the leaderboard objective.

## Equation and convention

The FEC convention is \(\psi=R A_\phi\) in Wb/rad. In SI units:

\[
\Delta^*\psi =
\frac{\partial^2\psi}{\partial R^2}
-\frac{1}{R}\frac{\partial\psi}{\partial R}
+\frac{\partial^2\psi}{\partial Z^2}
= -\mu_0 R^2 p'(\psi)-F(\psi)F'(\psi).
\]

The implementation evaluates the signed residual:

\[
r_{GS}(R,Z)=\Delta^*\psi+\mu_0 R^2 p' + FF'.
\]

Inputs:
- psi: Wb/rad on a uniform \((Z,R)\) grid;
- pprime: \(dp/d\psi\), Pa/Wb;
- ffprime: \(F\,dF/d\psi\), T²·m²/Wb;
- R, Z: metres;
- \(\mu_0=4\pi\times10^{-7}\) H/m.

The source maps must already be evaluated at the corresponding psi. This utility does not interpolate pressure/current profiles or infer them from Thomson measurements.

## Numerical method

The v0.1 diagnostic uses second-order centered finite differences on uniform grids and excludes the outer boundary ring, where a centered stencil is unavailable. Grid spacing is checked to a relative tolerance of \(10^{-4}\), sufficient to accept coordinate rounding but reject genuinely graded grids.

Reported statistics:
- RMS residual;
- mean absolute residual;
- maximum absolute residual;
- normalized RMS residual, defined as RMS residual divided by the sum of RMS operator and RMS source magnitudes;
- number of interior grid points.

The normalized residual is a diagnostic ratio, not a universal pass/fail threshold. Its distribution must be calibrated against an independent equilibrium solver and experimental diagnostics.

## Manufactured-solution tests

Two exact solutions provide independent sign and differential-operator checks:

1. \(\psi=R^2 Z\), with \(p'=0\), \(FF'=0\), has \(\Delta^*\psi=0\).
2. \(\psi=R^2 Z^2\), with \(p'=0\), \(FF'=-2R^2\), has \(\Delta^*\psi=2R^2\) and zero residual.

A reversed FF' sign is an adversarial control and must produce a large nonzero residual. These tests establish finite-difference arithmetic and the sign convention; they do not establish an actual machine's equilibrium validity.

## How to use it in the FEC research track

For every held-out prediction, report the official FEC score and a separate GS residual only when physically justified source profiles are available. Suitable source profiles might come from an independent equilibrium reconstruction or a calibrated profile inference model. Never derive pprime/FFprime from the same target EFIT labels and present the resulting residual as independent validation.

For zero-shot MAST, keep all MAST EFIT targets blind. Calibrate model hyperparameters and thresholds on DIII-D and/or independent synthetic equilibria, then report the MAST residual only if the profile source is independently available and its assumptions are disclosed.

## Non-claims

This is not a Grad–Shafranov solver, not an estimator of p' or FF', not a stability or disruption predictor, and not a licensing/safety assessment. It does not model vessel currents, three-dimensional effects, non-axisymmetry, resistive dynamics or transient force balance. The residual is meaningful only relative to the correctness and provenance of the supplied psi and source maps.
