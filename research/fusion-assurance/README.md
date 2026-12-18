

## Channel-aggregated Green response operator

The new InputChannelPsiBasis in src/vacuum_basis.rs compiles conductor-row Green responses into one response map per current input column. It keeps FEC's source row ordering and explicit current convention/allocation weights in its exact cache identity. Each frame then supplies only one kA/kA-turn current value per channel.

For a 65x65 grid, the 10-channel MAST P-coil operator has 338,000 bytes (about 0.32 MiB) of response payload, compared with 27,445,600 bytes (about 26.18 MiB) for a raw 812-row basis. This is an 81.2x payload reduction calculated from array dimensions; it is not a measured speedup.

See:
- ../../docs/research/fusion/INPUT_CHANNEL_VACUUM_OPERATOR_V0_1.md
- ../../docs/research/fusion/input_channel_basis_benchmarks.csv
- ../../docs/research/fusion/input_channel_basis_negative_controls.csv

The active rows passed to the constructor must already have explicit, qualified current conventions. Exclude passive/blank geometry rows, ambiguous plain-kA solenoid/ECOILA signals, toroidal field coils and plasma current until they have separate source models. Never infer equal current sharing from repeated row count.
