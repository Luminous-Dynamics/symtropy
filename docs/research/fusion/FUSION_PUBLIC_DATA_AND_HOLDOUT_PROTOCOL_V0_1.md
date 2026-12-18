# Fusion Public Data and Holdout Protocol v0.1

**Status:** research protocol; no experimental data has been downloaded or ingested by this PR  
**Purpose:** establish an auditable path from public fusion measurements to qualified model claims.

## 1. Immediate benchmark choice

The Fusion Equilibrium Challenge (Sophelio / NeurIPS 2026) is the best immediate public benchmark found for cross-machine experimental generalization:

- 7,915 DIII-D shots: 7,041 training shots and 874 public-test inputs.
- 1,206 MAST public-test inputs, with no MAST training split (zero-shot transfer).
- 98 GB full corpus, one row per shot in nested Parquet records.
- CC BY 4.0 dataset license.
- Six small sample shots (three DIII-D, three MAST) in the starter repository.
- Target: EFIT-reconstructed poloidal flux maps plus withheld scalar labels.
- Inputs: coil currents, plasma current, Thomson scattering, and machine geometry; magnetic diagnostics are intentionally excluded.

Canonical data landing page:
https://fusion-equilibrium-challenge.sophelio.io/data/

Dataset:
https://huggingface.co/datasets/Sophelio/fusion-equilibrium-challenge

Starter kit and scoring code:
https://github.com/Sophelio/fusion-equilibrium-challenge-starter

## 2. Public SOTA reference

Final results were published November 14, 2026:
https://fusion-equilibrium-challenge.sophelio.io/results/

Reported leading results:
- DIII-D intra-machine: composite S = 0.997330; R-squared(psi) = 0.999949.
- Best MAST transfer score shown in the final results: S = 0.876103 with DIII-D S = 0.922797.
- The challenge authors explicitly note that their original transfer ratio G = S_MAST / S_DIII-D can increase when DIII-D performance falls. They therefore shared podium places with the best entry satisfying a stricter DIII-D S >= 0.90 gate.

Our benchmark protocol therefore reports absolute scores on both machines and never ranks transfer by ratio alone.

## 3. Data handling rules that must be frozen

1. Split by shot, never by timestep. Frames within one shot are temporally correlated.
2. Use DIII-D public training only for model fitting.
3. Keep the DIII-D public test and MAST transfer sets blind for model selection when making a held-out claim.
4. A final leaderboard score is an external reference, not our own reproduction.
5. Resample inputs onto EFIT times; never interpolate EFIT target labels.
6. Do not assume EFIT times are contiguous or uniformly spaced.
7. Preserve each source row, source machine, shot ordinal, source-data release, license, and checksum.
8. Keep calibration/training, local validation, public test, and transfer test roles separate in every run manifest.

## 4. Documented data errata

The challenge starter kit v1.1.0 documents two input-side fixes:

- DIII-D magnetics_plasma_current_times is wrong for 4,930 of 7,041 training shots and 586 of 874 public-test shots. The current values are valid; for affected shots they must be aligned to magnetics_time[0]. The starter helper fix_d3d_ip_times was validated by the organizers across all 9,113 DIII-D source shots.
- MAST thomson_core_R contains 130 entries while thomson_core_Te and ne contain 131 channels. Channel zero has no radius calibration and is NaN; use the starter helper align_mast_thomson_core to align the remaining 130 channels.

The official starter kit is authoritative for applying these fixes. Do not rewrite or approximate them from prose.

## 5. SOTA comparison and target ladder

The final benchmark's top DIII-D composite score is already extremely high. A realistic progression is:

- Gate 0: reproduce the starter-kit local score, perfect/zero scorer controls, and official baseline from a clean environment.
- Gate 1: reproduce the published top entry from its released reproduction package, if the package and dependencies are accessible.
- Gate 2: establish a new method that beats the published DIII-D composite without using held-out labels.
- Gate 3: improve MAST absolute composite score while retaining DIII-D S >= 0.90; report both absolute scores, the transfer ratio, and calibration error.
- Gate 4: show repeatability across random seeds, uncertainty calibration, physically derived scalar consistency, and robustness to diagnostic dropout/time misalignment.

A proposed stretch target is DIII-D S >= 0.9975 and MAST S >= 0.90 under the same official scorer and data splits. These are aspirational research goals, not results. A higher challenge score alone is not evidence of a better physical equilibrium model unless independent physical diagnostics and uncertainty are also assessed.

## 6. Important scope limit

This challenge evaluates equilibrium reconstruction from selected diagnostics. It does not validate plasma stability or disruption prediction, transport or confinement projections, fusion yield, target or driver performance, neutron damage, tritium breeding or fuel-cycle closure, commercial plant availability or net electricity.

It is an excellent dataset for testing cross-machine generalization, data quality, provenance, model uncertainty and physics-informed reconstruction. It cannot stand in for whole-plant validation.

## 7. NIF and LHD access boundaries

The NIF User Guide describes an extensive archive with raw and analyzed data, but external access is tied to NIF user status and data remain subject to classification, sensitivity and proprietary restrictions. Do not label NIF raw shot data publicly open or attempt to bypass access controls.

- NIF data handling: https://nifuserguide.llnl.gov/home/8-data-handling
- NIF access: https://nifuserguide.llnl.gov/home/8-data-handling/87-data-access
- NIF data protocol: https://nifuserguide.llnl.gov/home/8-data-handling/83-data-protocol-availability

The LHD analyzed-data repository is openly discoverable subject to its data-use rules:
https://www-lhd.nifs.ac.jp/pub/Repository_en.html

The DOE Fusion Data Platform currently describes access to public FAIR MAST/MAST-U data without a token and DIII-D access for registered DIII-D users:
https://ga-fdp.github.io/

## 8. Secondary data track: density-limit precursor and disruption analysis

The MIT PSFC Open Density Limit Database is a useful small, public, labelled prototype dataset:
- Alcator C-Mod measurements.
- CSV and HDF5 releases.
- 10-ms interpolated timebase; one row per time point within a discharge.
- Binary phase label distinguishing before versus during the density-limit precursor phase.
- Data license: CC BY; code license: MIT.
- The repository describes the initial release as a subset of the experimental catalogue and primarily pedagogical, not as a comprehensive research corpus.

Source:
https://github.com/MIT-PSFC/open_density_limit_database

Recommended use:
1. Treat discharge_ID as the statistical grouping unit.
2. Split by discharge, never random rows.
3. Add time-forward evaluation and operating-regime holdouts.
4. Report AUPRC, Brier score, calibration, event-level recall, false alarms per discharge-hour, and warning-lead-time distributions.
5. Do not claim disruption prediction from a precursor-phase label; the label is a density-limit precursor state, not a complete disruption outcome.
6. Preserve the dataset's restricted scope and cite the 2025 dataset release.

DisruptionPy is a useful ingestion/extraction layer for multi-device studies. Its documentation lists C-Mod, DIII-D, EAST, HBT-EP and MAST; it notes that MAST is the only listed open-access device, while other devices may require authorization. It supports MDSplus and Xarray-backed sources and builds ML-ready discharge datasets.

Source:
https://mit-psfc.github.io/disruption-py/

This creates a second research track after equilibrium reconstruction: calibrated precursor detection under strict discharge-level holdouts. It is a separate scientific claim from equilibrium reconstruction and must have its own dataset manifest, labels, metrics and validity domain.

## 9. Integration design

Use the DOE Fusion Data Platform / TokSearch / Common Metadata Framework where appropriate rather than recreating facility adapters. Symtropy Fusion Assurance should consume a versioned dataset/run manifest and emit an evidence record that captures dataset identity, release, license, machine and split, source checksums, input signals and units, resampling policy, errata and correction versions, code commit, model configuration, runtime and hardware, calibration, uncertainty, OOD policy, scorer identity, exclusions and failed rows.

FDP's Common Metadata Framework already captures data, code, signal specifications, transformations and compute provenance. Our proposed value is strict claim qualification: holdout boundaries, data-correction receipts, scorer identity, model validity domain and explicit non-claims must gate promotion of a physical inference.

## 10. References

- Fusion Equilibrium Challenge data: https://fusion-equilibrium-challenge.sophelio.io/data/
- Fusion Equilibrium Challenge final results (published 2026-11-14): https://fusion-equilibrium-challenge.sophelio.io/results/
- Official starter kit: https://github.com/Sophelio/fusion-equilibrium-challenge-starter
- DOE Fusion Data Platform overview: https://ga-fdp.github.io/
- DOE FDP provenance and CMF: https://ga-fdp.github.io/cmf/
- NIF User Guide data handling: https://nifuserguide.llnl.gov/home/8-data-handling
- LHD analyzed data repository: https://www-lhd.nifs.ac.jp/pub/Repository_en.html
