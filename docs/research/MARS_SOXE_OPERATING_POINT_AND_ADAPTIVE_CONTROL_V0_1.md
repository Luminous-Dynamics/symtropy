# MARS-SOXE-OPS-001 — MOXIE operating-point fidelity and adaptive compressor control v0.1

## Purpose

Add a source-grounded operating-point and dynamic-control regression to STRATA. STRATA-12 validated ideal reaction stoichiometry and source separation. STRATA-13 adds MOXIE's published nominal operating point and Rapp & Hinterman's published full-scale adaptive-control study.

This is not a new reactor simulator or a full Mars digital twin. The public reference values are regression anchors. The source's 20,164-bin MEDA spreadsheet is not bundled, so this version does not claim to reproduce the full 420-sol time series.

## MOXIE published operating point

Hecht et al. (2021), *Mars Oxygen ISRU Experiment (MOXIE)*, Space Science Reviews 217:9, DOI 10.1007/s11214-020-00782-0.

| Item | Published reference |
|---|---:|
| External pressure | 5.4 Torr |
| Inlet pressure | 5.0 Torr |
| External temperature | 240 K |
| Compressor | 3,000 RPM |
| Inlet mass flow | 66.7 g/h |
| Oxygen output | 6.0 g/h |
| CO2 cathode exhaust | 47.2 g/h |
| CO cathode exhaust | 10.5 g/h |
| Inert exhaust | 3.0 g/h |
| CO2 fractional utilization | 26% |

The listed input and output flows close exactly at the precision published: 66.7 g/h in and 66.7 g/h out. The 26% utilization is a reported operating reference, not a universal full-scale reactor yield.

Power and thermal figures from different passages of the publication are retained as distinct references: 106 W compressor and 250.4 W total in the nominal production table; up to 120 W compressor in the scale-up discussion; about 21% of compressor power as thermodynamic compression; 30–60 W electrochemical power; about 300 W order-of-magnitude system power. The typical sequence includes 90 minutes of heat-up and 30 minutes of stabilization; the review estimates preheat consumes about half the MOXIE-sol energy budget. These are not averaged into one synthetic “actual power” figure.

## Consequence for the four-crew intake screen

At the MOXIE reference ratio of 66.7 g/h feed per 6.0 g/h O2, a 3.28 kg/day four-crew oxygen metabolic reference maps linearly to approximately 36.46 kg/day or 2,279 m3/day of raw Martian atmosphere at NSSDC mean density. The ideal STRATA-12 stoichiometric screen is 9.375 kg/day or 586 m3/day. The ratio is approximately 3.89x.

This is an operating-point equivalence only. It is not a scale-up factor to apply to a new industrial design. The sources explicitly identify the MOXIE compressor as inefficient at scale and call for improved compression efficiency and increased CO2 utilization / exhaust recycling.

The package separately displays distinct linear screens from 250.4 W table power, ~300 W order-of-magnitude system power and 120 W compressor scale-up context. None is a design estimate.

## Rapp & Hinterman 2023 adaptive-control baseline

Rapp & Hinterman, *Adapting a Mars ISRU System to the Changing Mars Environment*, Space: Science & Technology 3, article 0041, DOI 10.34133/space.0041.

The modeled 30,240 kg LOX campaign spans 420 sols / 20,164 half-hour intervals of MEDA atmospheric data. Its operating point is 3 kg O2/h, 14.25 kg/h Mars feed, 60% CO2 utilization, 0.2 bar anode/cathode pressure, current density 0.12 A/cm2 and 84 cells of 100 cm2. The iASR assumption rises from 1.00 to a reported ~1.20 ohm-cm2.

| MEDA density | Adaptive compressor RPM |
|---:|---:|
| 0.0153 kg/m3 | 3,325 |
| 0.0188 kg/m3 | 2,706 |
| 0.0226 kg/m3 | 2,251 |

This variable-RPM strategy holds Mars feed at 14.25 kg/h and oxygen output at 3 kg/h. Its average cell voltage is 1.048 V, with a 1.036–1.060 V range, against a carbon-formation Nernst reference of about 1.13 V.

Published total-system power comparison (includes SOXE, compressor and LOX liquefaction):

| Control | Mean power | Peak power | O2 rate | Cell voltage range |
|---|---:|---:|---|---|
| Adaptive RPM option 1 | 24.15 kW | 24.40 kW | Constant 3.0 kg/h | 1.036–1.060 V |
| Fixed RPM option 2a | 20.03 kW | 27.81 kW | 2.393–3.542 kg/h | 1.037–1.114 V |
| Fixed RPM option 2b | 20.38 kW | 28.32 kW | 2.441–3.614 kg/h | 1.014–1.077 V |
| Fixed RPM option 2c | 20.37 kW | 28.31 kW | 2.441–3.614 kg/h | 1.014–1.077 V |

Adaptive RPM lowers peak total power by about 13.8% against fixed-RPM option 2b and keeps oxygen production steady. However, its mean power is ~18.5% higher. It is therefore a service-stability / peak-power / voltage-envelope trade, not universally lowest average energy.

The source says its spreadsheet containing the 20,164 MEDA time series is available on request. The fixture includes published regression values and declares the full series unavailable. No full time-series replay is claimed.

## Benchmark and improvement path

First reproduce the published references. Then obtain the original source trace and establish a matched replay. Only after reproduction should candidate control methods be compared.

Research directions:
- calibrated compressor maps with actual shaft, motor and isentropic efficiencies at Mars pressure/flow;
- variable-speed compressor feedforward from density and feedback from mass flow;
- health-aware MPC adjusting RPM, flow, current, pressure and thermal state;
- iASR state estimation and degradation-aware current-density scheduling;
- inventory-aware production windows and storage-buffer control;
- heat-exchanger recuperation / startup energy optimisation;
- explicit CO2 exhaust separation/recycle burden;
- fault and common-cause handling for compressor, stack, power bus and sensors.

Proposed targets (not achieved):
- ≥5% reduction from the 24.40 kW peak under matched baseline assumptions while mean total power remains within +3% of 24.15 kW, or a clear Pareto improvement elsewhere;
- ≥99% oxygen service delivered over a declared horizon using explicit reserves;
- ≥50 mV robust carbon-formation voltage margin under a declared uncertainty set;
- zero accepted trajectories crossing the oxygen-generation / carbon-formation voltage envelope;
- ≥20% time-ordered seasonal intervals held out from controller calibration;
- report maximum, mean, p95 power; specific energy per accepted O2; oxygen shortfall and inventory; curtailment; voltage margin; iASR; RPM slew; compressor map; start/stop energy and maintenance.

## Sources / boundaries

- Hecht et al. (2021): https://doi.org/10.1007/s11214-020-00782-0
- Rapp & Hinterman (2023): https://doi.org/10.34133/space.0041
- NASA Mars Habitat Air Revitalization Technology Survey (ICES-2026-161): https://ntrs.nasa.gov/citations/20260002849. The SOCE/CFR cabin-recycling route in this survey remains a distinct ECLSS technology option, not part of ambient Mars SOXE.

Composes with #8145, #1972, #1803, #1840/#3421, #4298 and #3952. No new generic optimizer, ECLSS simulator or resource ledger is introduced.
