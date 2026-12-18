# Input-channel aggregated vacuum response operator v0.1

**Implementation:** research/fusion-assurance/src/vacuum_basis.rs, type InputChannelPsiBasis  
**Status:** authored Rust equivalence and cache tests; CI execution pending.

## Paradigm shift: compile geometry into the sensor/actuator interface

FEC's MAST machine description contains 812 geometry rows, but those rows do not correspond to 812 independent time-varying currents. Many conductor elements share one coil_input_column. A per-conductor response basis retains 812 response maps and asks the runtime to provide 812 current values, even though the physical system supplies a much smaller set of current channels.

The input-channel operator compiles the static conductor geometry and row-allocation map into one aggregate response map per current input:

\[
\psi_{\mathrm{vac}}(R,Z,t)
=\sum_{c=1}^{N_{\mathrm{input}}} I_c(t)\,
\underbrace{\sum_{e\in c} w_e\,G_e(R,Z)}_{H_c(R,Z)}.
\]

Here \(G_e\) is the finite-area Green response for geometry row \(e\), and \(w_e\) is its explicit ampere-turn allocation. For total kA-turn signals the row weights for each current column must sum to one. For a documented per-turn-kA convention, each row receives the per-turn current and no total-current allocation weight is accepted.

The aggregated channel response \(H_c\) is precomputed for one kA or one kA-turn of that channel. Runtime applies one scalar current per input column. The channel order is the first-occurrence order in the pinned geometry rows and is exposed by the API; callers must preserve that order in every frame current vector.

## FEC scale

A 65×65 grid contains 4,225 points. Float64 response payload:

| Representation | Maps | Payload |
|---|---:|---:|
| Raw MAST geometry-row basis | 812 | 27,445,600 bytes (about 26.18 MiB) |
| MAST P-coil input-channel basis | 10 | 338,000 bytes (about 0.32 MiB) |
| Raw DIII-D lumped geometry basis | 19 | 642,200 bytes (about 0.61 MiB) |
| DIII-D F-coil input-channel basis, excluding ambiguous ECOILA | 18 | 608,400 bytes (about 0.58 MiB) |

The 10-channel MAST and 18-channel DIII-D counts correspond to the listed P-coil and F-coil current inputs, respectively. The public-kA solenoid and toroidal-field channels are excluded until their source-current conventions are qualified.

For MAST, aggregation reduces the response payload by about 81× relative to an unaggregated 812-row basis. This is a storage/operation-count calculation, not a measured latency result. Actual build time, cache memory and per-frame latency must be measured on pinned hardware.

## Current-allocation contract

The constructor requires:
- ordered geometry rows, including input column names;
- an explicit current-unit convention for every input column;
- exactly one Option<f64> allocation weight per geometry row;
- total-kA-turn weights which are finite, nonnegative and sum to one per input column;
- None for explicitly documented per-turn-kA inputs;
- geometry and grid coordinates in metres;
- quadrature order and AF/AF2 geometry already validated.

No equal share is inferred from row count. A missing current convention, missing weight, weight sum mismatch, wrong order or conflicting convention fails closed. coil_name may repeat and is not treated as a unique row key.

Only active PF-coil geometry rows with qualified input columns should be passed. Passive/blank geometry rows, toroidal coils, plasma current, ECOILA and the MAST solenoid must not be silently mapped into this operator without a separate validated source model.

## Runtime contract

- Input vector shape: [channel], values in kA or kA-turn in the order returned by input_columns().
- History shape: [frame][channel].
- Output: [z][r] or [frame][z][r], FEC psi in Wb/rad.
- No elliptic-integral evaluation occurs during apply_one or apply_history.
- The cache key includes exact geometry bits, source input-column order, convention codes, row allocation weights, grid bits, quadrature order and a kernel-version identifier. It excludes dynamic current samples.

## Qualification gates

1. Compare channel-aggregated output against direct per-conductor finite-area superposition.
2. Verify channel and geometry row order is stable under the pinned schema.
3. Verify current conventions and branch weights against authoritative machine current topology.
4. Test cache invalidation for every geometry, allocation, convention, grid and quadrature change.
5. Measure build time, payload bytes and p50/p95/p99 history-application latency on pinned hardware.
6. Compare the synthesized vacuum field with an independent FreeGS / EFIT / Biot–Savart reference.
7. Do not describe vacuum-only flux as a full plasma equilibrium; plasma current, pressure, vessel currents and boundary conditions remain separate terms.

## Non-claims

This operator does not estimate missing current splits, infer plasma current density, model passive vessel currents or solve Grad–Shafranov. It is a compact, deterministic external-coil response layer for a separately qualified equilibrium model.
