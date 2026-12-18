# Reusable vacuum response basis v0.1

**Implementation:** research/fusion-assurance/src/vacuum_basis.rs  
**Status:** API and analytic unit tests authored; Rust CI execution pending.

## Paradigm

The coil geometry is static across an EFIT time series. A naive implementation recomputes every coil's elliptic-integral Green function at every time slice. That repeats the most expensive part of the vacuum-field calculation.

Exploit linearity instead:

\[
\psi_{\mathrm{vac}}(R,Z,t)
= \sum_{j=1}^{N_c} I_j(t)\,G_j(R,Z),
\]

where \(G_j\) is the EFIT psi response in Wb/rad per ampere-turn of coil/conductor \(j\), precomputed once from its geometry.

The basis stores \(G_j\) in a fixed [coil][z][r] layout. Each EFIT frame then requires only a weighted sum. The source code records no hidden current convention: current histories must already be converted to SI ampere-turn per geometry element using the explicit machine adapter.

## Expected memory

A dense 65×65 grid has 4,225 points. At Float64:
- DIII-D, 19 geometry rows: 19×4,225×8 = 642,200 bytes, about 0.61 MiB.
- MAST, 812 conductor rows: 812×4,225×8 = 27,445,600 bytes, about 26.18 MiB.

These are response payload values only; they exclude Vec headers, current histories, input geometry and temporary fields. The P1 acceptance target is <=30 MiB payload for the 812-row MAST basis.

## Execution model

1. Read geometry and preserve its source version/provenance.
2. Build either circular filament responses or finite-area rectangular winding-pack responses. DIII-D's 18 F-coil packs can use the finite-area kernel once AF mapping is validated. MAST's individual conductor turns can start with a documented filament representation and be compared with finite-area integration on selected cases.
3. Convert one current snapshot per coil input column into explicit per-element ampere-turn values. Never infer parallel-branch weights or unresolved effective turns.
4. Interpolate each signal onto its own target timebase. Apply known DIII-D plasma-current timestamp corrections. For MAST early shots, mask null samples separately per signal.
5. Apply the precomputed basis to the entire current history. The response cache is independent of current values and can be reused when geometry is identical.
6. Subtract the vacuum prior from measured/reconstructed flux only when a training label is available, then train a plasma-residual model. For zero-shot machine transfer, train on validated synthetic equilibria with the target machine geometry and preserve experimental MAST labels as blind checks.

## Non-claims

This basis computes only the vacuum poloidal flux of the declared external coil/conductor sources. It does not include plasma current, plasma pressure, induced vessel currents, passive structures, toroidal-field contributions, or a Grad–Shafranov solution. It is not an equilibrium prediction on its own.


## Exact cache identity

Each response basis now carries a VacuumBasisKey. The key stores the kernel-version identifier, exact IEEE-754 bit patterns for the geometry, exact R/Z grid coordinates, and (for rectangular winding packs) the quadrature order. Dynamic current values are deliberately excluded because they are applied after basis construction.

This key is an exact in-memory identity, not a cryptographic content hash. A future on-disk cache must serialize the key, hash the serialized artifact, and invalidate on any kernel/schema version change.
