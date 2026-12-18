# Finite-area PF-coil geometry and current conventions v0.1

**Implementation:** research/fusion-assurance/src/rectangular_coil.rs  
**Status:** analytic/numerical research kernel; Rust tests authored, compiler execution pending.

## Why this is the more useful FEC geometry prior

The public Fusion Equilibrium Challenge provides coil geometry and the current-signal join key on every split. The representations differ by machine:

- DIII-D: 19 lumped rectangles (18 F coils plus ECOILA).
- MAST: 812 individual conductor elements from the FAIR level-2 PF-active data; one geometry row per conductor element. The solenoid has 656 elements. MAST P-coils have multiple elements per input signal.
- Every coil geometry row includes coil_name, coil_input_column, center R/Z, width/height, AF/AF2 skew angles.

The authoritative source is the pinned official starter README:
https://github.com/Sophelio/fusion-equilibrium-challenge-starter/blob/823f6eef1f527e1b5566a8fc1e952da6e2fadf43/README.md

## Current conventions: do not infer units from signal names

The FEC v1.1.0 dictionary states:

| Signals | Declared units | Treatment |
|---|---|---|
| DIII-D magnetics_F1A–F9B | kA·turn | Supported as total ampere-turn input, after ×1000 |
| MAST magnetics_p{2-6}{l,u}_current | kA·turn | Supported as total ampere-turn input, after ×1000 |
| magnetics_plasma_current | kA | Plasma current; not a PF-coil source in this adapter |
| DIII-D magnetics_ECOILA, magnetics_bcoil | kA | Excluded: ECOILA turn convention ambiguous; bcoil toroidal field |
| MAST magnetics_sol_current, _tf_current, _efps_current | kA | Excluded from the ampere-turn adapter pending independently qualified turns/current geometry |

The starter says MAST's P2 inner/outer elements are parallel-fed and share an input-column mapping. The public columns do not provide a per-branch current measurement. A geometry-row count is not proof of an equal branch-current split.

Therefore, the adapter requires distribution_weight_by_coil_name for every total-kA·turn input. Per-input weights must be finite, nonnegative and sum to one. No default equal split is inferred. A future per-conductor-turn kA convention is represented separately in the API, but it must not be selected for a public FEC column until the source documentation supports that interpretation.

## Rectangular finite-area integration

The thin-loop kernel is integrated over the conductor rectangle by tensor-product Gauss-Legendre quadrature of order 2, 4, 8 or 16. The normalized quadrature weights sum to one, preserving total NI over the pack. The observation point is mapped into the pack's unsheared coordinates; if it lies inside the pack, the integration domain is split at that point so no quadrature node lands on the integrable logarithmic filament singularity. No arbitrary softening radius is introduced.

The implemented AF convention is the documented EFIT case where left/right sides remain vertical and top/bottom sides shear. The implementation currently rejects nonzero AF2; AF2 must not be silently discarded or approximated.

## What remains to be validated

1. Parse the six exact upstream Parquet samples and check the arrays and coil counts (DIII-D 19, MAST 812).
2. Reconcile each geometry row and coil_input_column with the current field present in the same shot.
3. Verify signed current conventions and the supported PF coil ampere-turn mapping against the upstream EFIT/FAIR machine files.
4. Establish explicit branch weights for parallel-fed elements from authoritative machine data; do not use equal weights by default.
5. Validate the AF coordinate transform by comparing the resulting flux/B field against an independent EFIT or finite-element field calculation.
6. Compare quadrature orders 2/4/8/16 and a refined reference mesh for each representative coil size and observation-distance regime.
7. Only after vacuum-coil qualification, add plasma-induced current/pressure residual modelling and compare the combined field against the official FEC scorer.

## Non-claims

This code does not yet compute a machine-wide FEC vacuum field from actual Parquet rows. The sample Parquet payloads are registered by exact Git LFS OID and size but have not been downloaded or decoded in the authoring environment. The geometry mapping is a candidate engineering interface, not a validated field reconstruction. It does not infer plasma current, pressure, q95, betaN or full equilibrium on its own.
