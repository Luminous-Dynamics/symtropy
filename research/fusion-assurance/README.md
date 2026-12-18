

## Channel-aggregated Green response operator

The new InputChannelPsiBasis in src/vacuum_basis.rs compiles conductor-row Green responses into one response map per current input column. It keeps FEC's source row ordering and explicit current convention/allocation weights in its exact cache identity. Each frame then supplies only one kA/kA-turn current value per channel.

For a 65x65 grid, the 10-channel MAST P-coil operator has 338,000 bytes (about 0.32 MiB) of response payload, compared with 27,445,600 bytes (about 26.18 MiB) for a raw 812-row basis. This is an 81.2x payload reduction calculated from array dimensions; it is not a measured speedup.

See:
- ../../docs/research/fusion/INPUT_CHANNEL_VACUUM_OPERATOR_V0_1.md
- ../../docs/research/fusion/input_channel_basis_benchmarks.csv
- ../../docs/research/fusion/input_channel_basis_negative_controls.csv

The active rows passed to the constructor must already have explicit, qualified current conventions. Exclude passive/blank geometry rows, ambiguous plain-kA solenoid/ECOILA signals, toroidal field coils and plasma current until they have separate source models. Never infer equal current sharing from repeated row count.


## December 2026 frontier and temporal equilibrium research

The competitive assessment now includes the December 11, 2026 Euler–Lagrange cross-tokamak method (G=0.9223, tied second in FEC Challenge 2), the TCV real-time PINO deployment (20±1 microseconds Turbo, 78±5 microseconds Small, 10 kHz control target), and FGE/GSPulse prior art.

See:
- ../../docs/research/fusion/DECEMBER_2026_FRONTIER_COMPARISON.md
- ../../docs/research/fusion/TEMPORAL_EQUILIBRIUM_AND_REALTIME_BENCHMARK_V0_1.md
- ../../docs/research/fusion/temporal_equilibrium_benchmarks.csv
- ../../docs/research/fusion/temporal_equilibrium_negative_controls.csv

The current research bet is to learn transferable, machine-normalized plasma state/current-diffusion behaviour while deterministic geometry and a validated solver own the external coils, boundaries and equilibrium solve. The channel-aggregated Green operator is one reusable machine-specific component, not a claim of a novel equilibrium solver.


## Fault-aware virtual equilibrium reconstruction

The new fault-aware programme treats an equilibrium estimate as a qualified state-estimation contract rather than a clean-score-only prediction. It defines shot-grouped fault injection, independent detection/isolation/recovery metrics, abstention and calibration metrics, temporal consistency checks, and explicit MAST zero-shot restrictions.

The motivation includes the December 2026 preprint reporting sharply different single-sensor fault vulnerability among virtual sensors with nearly identical clean accuracy. This is a research benchmark proposal, not a reproduced result.

See:
- ../../docs/research/fusion/FAULT_AWARE_VIRTUAL_EQUILIBRIUM_V0_1.md
- ../../docs/research/fusion/fault_aware_benchmarks.csv
- ../../docs/research/fusion/fault_aware_negative_controls.csv


The independent Python oracle now also contains deterministic gain, offset, drift, stuck-at, dropout and replay fault injection helpers plus a sustained-excursion monitor and negative-input tests. These are synthetic fixture utilities only; they do not establish real sensor fault distributions.
