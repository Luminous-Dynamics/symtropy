# Axisymmetric circular-coil vacuum-flux kernel v0.1

**Implementation:** research/fusion-assurance/src/circular_coil.rs  
**Status:** analytic reference kernel with authored Rust tests; compiler execution pending.

## Purpose

The Fusion Equilibrium Challenge starter's main DIII-D baseline maps per-time-slice coil-current and optional Thomson features to a flux map. A physically structured alternative is to first calculate the vacuum poloidal flux produced by known axisymmetric circular PF-coil filaments, then model the plasma-induced residual.

This is an interpretable prior and an exact analytic subsystem. It is not the full plasma equilibrium.

## Green-function formula

For a circular filament of radius \(a\), vertical position \(Z_c\), current \(I\), and turns \(N\), evaluate the EFIT poloidal flux at cylindrical coordinates \((R,Z)\). The FEC target is \(\psi=R A_\phi\), in Wb/rad; the total linked flux through a disk is \(2\pi\psi\):

\[
k^2 = \frac{4aR}{(a+R)^2+(Z-Z_c)^2}.
\]

\[
\psi_{\rm loop}(R,Z)
=
\frac{\mu_0 N I\sqrt{aR}}{2\pi k}
\left[(2-k^2)K(k^2)-2E(k^2)\right].
\]

Here \(K(m)\) and \(E(m)\) are complete elliptic integrals of the first and second kinds with parameter \(m=k^2\). The \(1/(2\pi)\) prefactor matches the FEC/Grad–Shafranov convention \(\psi=R A_\phi\) in Wb/rad. The total linked flux is \(2\pi\psi\).

For a collection of idealized filaments, vacuum flux is the linear superposition:

\[
\psi_{\rm vac}(R,Z)=\sum_j \psi_{{\rm loop},j}(R,Z).
\]

The formula is standard in tokamak equilibrium Green-function treatments; the same Green function can represent both external coil and plasma current filaments. See:
- Cambridge Journal of Plasma Physics, “Tokamak elongation – how much is too much? Part 2” (circular-loop vacuum flux and elliptic integrals): https://www.cambridge.org/core/journals/journal-of-plasma-physics/article/tokamak-elongation-how-much-is-too-much-part-2-numerical-results/01DE6D09261B88ECC095337ED44948DF
- University of Wisconsin, *Classic Problems in MHD*, equilibrium reconstruction / Green-function free-boundary methods: https://magnetohydrodynamics.physics.wisc.edu/lecture12.html
- Bellan, appendix on the generic poloidal flux function (circular current loop): https://iopscience.iop.org/article/10.1086/591244/pdf#page=22

## Numerics

The kernel evaluates \(K\) and \(E\) using the arithmetic-geometric mean (AGM). Near the magnetic axis, the direct combination \((2-m)K(m)-2E(m)\) suffers catastrophic cancellation. For \(m<10^{-5}\), the implementation uses:

\[
(2-m)K(m)-2E(m)
=
\pi\left[
\frac{m^2}{16}
+\frac{3m^3}{64}
+\frac{75m^4}{2048}
+O(m^5)
\right].
\]

The near-axis limit is \(\psi \sim B_Z(0,Z)R^2/2\), so \(B_Z=2\psi/R^2\) as \(R\to0\). The exact axis limit is \(\psi(0,Z)=0\). The zero-thickness filament has a logarithmic singularity at its wire. Evaluation exactly on the idealized wire is rejected rather than returning an arbitrary finite value.

## Scope and assumptions

This v0.1 kernel assumes:
- axisymmetry;
- circular filaments in planes normal to the symmetry axis;
- known coil radius, vertical location, current and integer turns;
- vacuum field contribution only;
- no finite cross-section, winding-pack geometry, ferromagnetic structure, passive vessel currents, eddy currents or coil coupling model.

A rectangular PF winding pack should be discretized into validated filaments or represented by a cross-section-integrated current source. A complete machine adapter must use facility-provided geometry, turns, current sign conventions, units and calibration. Do not approximate noncircular TF/PF coils with a single circular loop without validation.

## How it can improve the equilibrium benchmark

Build a physics-conditioned residual architecture:

1. Convert each available PF-coil current and geometry into a vacuum flux map using the Green kernel.
2. Add plasma diagnostic inputs (e.g. Thomson profiles) and a geometry/machine embedding.
3. Predict the plasma-induced residual, not the entire flux map from a flat current vector.
4. Where source/profile information is available and defensible, constrain the residual with the Grad-Shafranov operator.
5. Score the sum (vacuum prior + learned plasma residual) using the official FEC 3.2.0 scorer, including LCFS distance and psi-derived shape consistency.

The FEC starter does not supply all MAST geometry as a normalized identical coil table; MAST needs a separate, audited machine adapter. Keep MAST target labels blind during model selection.

## Acceptance gates

- Elliptic K/E at \(m=0.5\) agrees with independent reference constants.
- Near-axis inferred \(B_Z=2\psi/R^2\) converges to \(\mu_0NIa^2/[2(a^2+(Z-Z_c)^2)^{3/2}]\), using the FEC Wb/rad convention.
- Flux is linear in signed current and turns.
- Multi-coil superposition matches the sum of individual loop contributions.
- Axis flux is exactly zero.
- Evaluation on the ideal thin filament is rejected.
- Invalid radius, current, turns, coordinates and overflow fail closed.
- Before any FEC claim: validate the actual coil adapter and vacuum flux against an independent analytic/numerical field reference using the machine geometry and calibration.

## Non-claims

This kernel is not a Grad-Shafranov plasma equilibrium solver, plasma-current estimator, pressure-profile estimator, q95 predictor, MAST transfer model, disruption predictor, or plant model. Its value is an exact and testable vacuum-coil prior that can be combined with separately validated plasma physics and data models.
