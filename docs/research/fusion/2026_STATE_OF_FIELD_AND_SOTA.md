# Fusion Assurance: 2026 State of Field and Competitive Strategy

**Date:** 2026-12-18  
**Status:** research synthesis; not a claim of SOTA performance by this repository.

## Executive assessment

The most defensible near-term opportunity is not another generic fusion digital twin or another standalone availability score. Both have serious prior art and active public programmes.

The opportunity is to build a small, reproducible qualification layer that:
- consumes real experimental and simulation datasets through established facility/data tools;
- freezes split, correction, scorer and configuration identities;
- distinguishes calibrated evidence from blind holdouts;
- evaluates cross-machine generalization and OOD behaviour;
- keeps physics, component reliability, energy accounting and plant economics on separate, explicit evidence boundaries;
- blocks advancement of a claim when its evidence does not support that claim.

The immediate executable target is a public tokamak-equilibrium benchmark. Whole-plant RAMI and energy accounting remain separate engineering-screening workstreams and must not borrow credibility from an equilibrium ML benchmark.

## 1. The competitive baseline is already advanced

### DOE Fusion Science and Technology Roadmap

DOE published its finalized Fusion Science and Technology Roadmap on June 9, 2026. It was developed with input from more than 800 scientists and engineers, and aligns science, infrastructure, AI/HPC, supply chain and commercialization activities around a mid-2030s pilot/commercialization pathway. Those dates are strategic targets, not operating demonstrations or guaranteed delivery forecasts.

Source:
https://www.energy.gov/articles/energy-department-releases-finalized-fusion-science-and-technology-roadmap-accelerate

The lesson: our work should map explicitly to recognized gaps in materials, confinement, fuel cycle, plant engineering, infrastructure and workforce. A small assurance crate addresses only a slice of plant engineering and evidence traceability.

### Availability-centric Q-metrics already exist

A September 2026 open-access paper introduced Q_ENG and an Engineering Burden Index (EBI), comparing maintainability/operability and availability across tokamak, stellarator and inertial-fusion concepts. It explicitly positions its framework as an extension toward Q_GLOBAL.

DOI:
https://doi.org/10.1016/j.fusengdes.2026.115874

Therefore, do not claim novelty for the broad idea that fusion viability must combine physics gain with availability and engineering burden. A possible distinction to test is whether an implementation can tie measured component evidence, explicit energy boundaries, joint uncertainty and action-changing experiment value into reproducible claims. Even that needs a deeper prior-art search before a novelty claim.

### NIF already has sophisticated experimental data operations

The NIF User Guide describes:
- tracking more than 100,000 installed hardware components with associated calibration data;
- 765 independent diagnostic-analysis modules that can run after each experiment;
- a shot archive containing more than 4,000 experiments and 300 million objects;
- immutable but versionable archive data;
- comparisons between pre-shot predictions and post-shot measurements.

This is a mature facility-specific data/analysis capability. Symtropy should not claim to replace the NIF archive or its automated diagnostic infrastructure. NIF raw/analysed user data is subject to user access, classification, sensitivity and proprietary restrictions.

Sources:
https://nifuserguide.llnl.gov/home/8-data-handling
https://nifuserguide.llnl.gov/home/8-data-handling/83-data-protocol-availability
https://nifuserguide.llnl.gov/home/8-data-handling/87-data-access

### DOE Fusion Data Platform already addresses FAIR provenance and federation

The DOE Fusion Data Platform describes TokSearch pipelines, common metadata, federated retrieval and provenance capture. For each run, its documentation says it can capture shot source, signal specifications, processing sequence, compute backend and source-code commit. The Common Metadata Framework combines code, data and metadata lineage.

FDP currently describes public FAIR MAST/MAST-U access and registered-user access for DIII-D.

Sources:
https://ga-fdp.github.io/
https://ga-fdp.github.io/cmf/

We should integrate with FDP/TokSearch/CMF rather than rebuild facility adapters or generic provenance. Symtropy's contribution should be the *qualification contract* layered on top: split discipline, scorer identity, uncertainty, validity domain, negative controls and explicit limits on promoted claims.

## 2. Benchmark portfolio

### Track A — Fusion Equilibrium Challenge 2026

Final results were published November 14, 2026:
https://fusion-equilibrium-challenge.sophelio.io/results/

The released dataset contains:
- 7,041 DIII-D training shots;
- 874 DIII-D public-test inputs with targets withheld;
- 1,206 MAST zero-shot transfer inputs with targets withheld;
- 98 GB total, one shot per nested Parquet record;
- CC BY 4.0 licensing.

The published leading DIII-D result is composite S = 0.997330, with R-squared(psi) = 0.999949. The best MAST result listed is S = 0.876103 with a DIII-D score of 0.922797.

The challenge authors warn that their transfer ratio can rise when DIII-D performance falls. We therefore require absolute machine-specific scores and a source-machine floor; never rank by the ratio alone.

Source:
https://fusion-equilibrium-challenge.sophelio.io/data/

Critical data hazards:
- split by shot, never by timestep;
- resample inputs to EFIT timestamps, never interpolate target labels;
- preserve nonuniform target times;
- apply the official DIII-D plasma-current timebase correction;
- apply the official MAST Thomson channel alignment;
- keep MAST labels blind for zero-shot transfer claims.

Competitive research strategy:
1. Reproduce the official scorer controls and starter baseline.
2. Reproduce a published finalist package before declaring a baseline.
3. Establish a physically conditioned model using machine geometry, coordinate-aware features and equilibrium structure.
4. Improve the MAST *absolute* score while preserving DIII-D performance.
5. Add uncertainty calibration, OOD rejection, diagnostic dropout and repeatability across seeds.
6. Report physics-derived shape consistency and uncertainty, not only global pixel R-squared.

Possible model families to test, not assumed winners:
- geometry-conditioned neural operators;
- low-dimensional flux bases with physics-constrained decoders;
- Grad-Shafranov-residual regularization where the required profiles/constraints are defensible;
- multi-fidelity ensembles separating sensor-derived, physics-derived and data-driven information;
- calibrated ensembles with abstention/OOD detection.

A stretch goal of DIII-D S >= 0.9975 and MAST S >= 0.90 is aspirational, not a result. These scores only benchmark equilibrium reconstruction; they say nothing about net fusion power, fuel cycle, materials or plant economics.

### Track B — Open Density Limit Database

The MIT PSFC Open Density Limit Database is a smaller, narrower Alcator C-Mod dataset:
- data distributed as CSV and HDF5;
- 10-ms interpolated timebase;
- one row per time point in a discharge;
- binary label for before/during a density-limit precursor;
- CC BY data license and MIT code license.

The repository describes this initial release as a subset and primarily pedagogical. It is useful for prototyping data validation and temporal decision metrics, but it is not a comprehensive disruption benchmark. A precursor phase is not equivalent to a confirmed disruption outcome.

Source:
https://github.com/MIT-PSFC/open_density_limit_database

Evaluation must:
- split by discharge_ID, not rows;
- add forward-in-time and operating-regime holdouts;
- report AUPRC and prevalence, not accuracy alone;
- calibrate probabilities and report Brier score;
- score event-level recall, false alarms per discharge-hour and warning lead-time distribution;
- avoid relabelling the target as a confirmed disruption.

### Track C — MAST/MAST-U multi-device extension

DisruptionPy describes standardized ingestion from MDSplus/Xarray sources and supports C-Mod, DIII-D, EAST, HBT-EP and MAST. Its documentation identifies MAST as the only listed public-access device, with other device archives potentially requiring institutional authorization.

Source:
https://mit-psfc.github.io/disruption-py/

Use this as an extension route after the public equilibrium challenge. A public dataset does not imply every raw facility archive is unrestricted.

### Track D — LHD open analysed data

The Large Helical Device repository exposes analysed data and shot summaries under its data-use rights and terms. It is a potential non-tokamak transfer and robustness dataset, but its variables and geometry differ from DIII-D/MAST and require a separate schema/physics review.

Source:
https://www-lhd.nifs.ac.jp/pub/Repository_en.html

## 3. What should differentiate Symtropy

A naive digital twin, a generic AI model or a composite engineering score is not enough. These capabilities already exist in public programmes and literature.

The differentiated implementation to test is:

1. **Claim-type safety.** Experimental measurements, derived labels, simulations, surrogates and company projections are separate evidence classes.
2. **Holdout integrity.** No promotion of a cross-machine claim without frozen source/target splits, scorer identity and independent reruns.
3. **Correction receipts.** Known data errata are explicit versioned transformations, not silent preprocessing.
4. **Physics-conditioned uncertainty.** Model uncertainty, diagnostic uncertainty and OOD uncertainty are reported separately.
5. **Decision-linked experiments.** EVSI selects tests that can change a consequential engineering decision, not merely improve one metric.
6. **Plant-linked consequences.** Equilibrium results do not become plant availability or economic claims without separate evidence linking the relevant physics to hardware and whole-plant accounting.
7. **Negative controls.** Data leakage, target interpolation, wrong units, hidden labels, omitted loads and scope inflation must be actively tested.

## 4. Recommended acceptance ladder

| Gate | Minimum evidence | Promotion allowed |
|---|---|---|
| G0 — Registry | Source, license, dataset version, schema, declared split and checksum | Dataset may be ingested |
| G1 — Reproducible baseline | Official scorer controls, exact preprocessing, pinned code and environment | Baseline may be compared |
| G2 — Blind validation | Shot-level holdout, no target leakage, external scorer identity | Model may claim held-out benchmark performance |
| G3 — Transfer | Absolute source and target machine scores, OOD detection, uncertainty calibration | Model may claim measured cross-machine transfer on named machines |
| G4 — Physics qualification | Independent physical diagnostics, conservation/consistency checks and declared validity domain | Limited physics claim may be promoted |
| G5 — Plant engineering | Component, fuel-cycle, thermal, maintenance, reliability and energy boundaries with plant-specific evidence | Engineering viability claim may be considered |
| G6 — Commercial qualification | Long-duration operation, full lifecycle cost and net energy export under uncertainty | Commercial performance claim may be considered |

Passing an early gate never implies passing a later one.

## 5. Immediate next work

P0:
- get the isolated Rust crate through exact-head formatting/tests/Clippy;
- execute the manifest validators;
- reproduce the synthetic energy and EVSI golden cases independently;
- audit the public equilibrium starter kit's scorer and known data corrections;
- obtain and checksum the six sample shots before attempting full 98-GB ingestion.

P1:
- implement a machine-geometry-aware equilibrium baseline using official scoring code;
- freeze train/validation/test manifests at the shot level;
- add uncertainty and OOD baselines;
- create a discharge-level C-Mod precursor baseline with lead-time metrics.

P2:
- connect public MAST/MAST-U and LHD data via documented access mechanisms;
- integrate a TokSearch/CMF provenance adapter;
- connect qualified model uncertainty to EVSI and plant engineering decisions.

## 6. Non-claims

At this stage:
- no public experimental dataset has been downloaded or ingested by this PR;
- no challenge model or public scorer has been run here;
- no fusion plasma simulation was performed;
- no physical device has been validated;
- no plant availability or net-electric performance has been demonstrated.

The repository contains an executable mathematical screening crate, data registries, validation scripts and test definitions. The public experimental-data work is registered and gated, not yet a completed physical benchmark.
