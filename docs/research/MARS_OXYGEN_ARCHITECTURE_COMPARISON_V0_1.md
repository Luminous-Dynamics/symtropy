# MARS-OXYGEN-ARCH-001 — compare SOXE, plasma and low-pressure compressor architectures

## Purpose

Compare candidate methods for supplying qualified oxygen to a Mars surface system. The comparison object is accepted O2 service at a declared delivery boundary, not a reactor's nominal production rate or a single stack/compressor efficiency.

## Candidates and source anchors

- MOXIE ambient CO2 -> compressor -> SOXE: Hecht et al. (2021), DOI 10.1007/s11214-020-00782-0. Published point: 66.7 g/h Mars feed, 6 g/h O2, 26% CO2 utilization. Table power and narrative whole-system power are separately preserved.
- Microwave plasma conversion: Kelly et al. (2024), DOI 10.1016/j.jcou.2024.102668. Experimental 2.45 GHz reactor at 25 mbar, 1 kW, 10 NL/min, ~76 g/h O2 and ~3 g/h NOx; reported energy ~0.013 kWh/g. This is a low-pressure lab experiment, not a Mars deployment.
- Adaptive full system: Rapp & Hinterman (2023), DOI 10.34133/space.0041. 420 sols / 20,164 half-hour inputs; adaptive RPM, 3 kg/h O2; mean/peak whole-system power 24.15/24.40 kW including SOXE, compressor and LOX liquefaction. The MEDA source spreadsheet is not bundled and a full replay is not claimed.
- Low-pressure compressor: Veismann & Tosi (2025), DOI 10.1016/j.actaastro.2024.12.020. Reciprocating single-stage compressor prototype ~35% measured efficiency, optimized model projected up to ~74% at 1.2 to ~6 kPa. Compressor subsystem only.
- Cabin recovery: Priebe et al. (2026), NASA NTRS 20260002849 / ICES-2026-161. Separate SOCE/CFR ECLSS projection at TRL 2; not ambient Mars ISRU.

## Normalized reported-boundary screens

- MOXIE production-table: 250.4 W / 6 g/h O2 = 41.73 kWh/kg.
- MOXIE narrative whole-system order: ~300 W / 6 g/h = 50.0 kWh/kg.
- Plasma experiment: 1,000 W / 76 g/h = 13.16 kWh/kg, while the paper reports rounded 13.0 kWh/kg.
- Rapp & Hinterman adaptive modeled whole-system: 24.15 kW / 3 kg/h = 8.05 kWh/kg mean; 24.40 / 3 = 8.13 kWh/kg peak.

These are not a single ranked comparison. The plasma boundary does not establish all intake/conditioning/storage loads; MOXIE's source contexts differ; Rapp is a full system model with liquefaction; compressor efficiency is a subsystem metric; cabin SOCE/CFR is a different feedstock service. Missing loads are unknown, never zero.

## Required boundary

For ambient routes, trace the same external Mars gas from intake to accepted oxygen at a named delivery point. Include intake, all compression stages, drive and motor losses, reactor, coproducts, thermal management, start-up, standby, product purification, storage, boil-off, maintenance, repair and service availability.

For cabin routes, preserve the distinct metabolic CO2 origin, contamination constraints, capture/reduction chain and safe-air interface. Never merge cabin CO2 with ambient Mars feed.

## 2026 related work

- Semel et al. (25 Nov 2026), DOI 10.1016/j.ijhydene.2026.158422: dynamic SOEC operating sensitivity, degradation and control review; includes PID, neural, MPC, optimization and RL; calls for long-duration tests and validated controls.
- Wu et al. (Jan 2026), DOI 10.1016/j.rser.2025.116166: multiphysics dynamic SOEC models and cooperative multi-objective control.
- Beyrami et al. (28 Sep 2026), DOI 10.1016/j.ijhydene.2026.157286: modular SOEC dispatch, degradation leveling and cooldown lifetime hypotheses.

These are adjacent industrial SOEC findings, not proof of Mars flight readiness.

## Paradigm shift

Replace device-centric efficiency claims with a system-level, multi-objective oxygen-service benchmark. Keep all candidates on their own evidence tier; only rank candidates after a matched input, output-quality, system boundary and environmental campaign have been reproduced.

## Proposed acceptance gates (not achieved)

- 100% of comparison rows carry source, evidence class, units, envelope and boundary.
- Zero scalar ranking from unmatched system boundaries.
- No NOx/CO product credit as oxygen.
- No ambient/cabin source mixing and no promotion of projected CO2 conversion into measured O2 recovery.
- At least three independent arithmetic implementations agree on supported unit normalization.
- Report Pareto fronts for energy, peak power, mass, volume, availability, maintainability, purity and product delivery.
- At least 20% time-ordered environmental holdout for calibrated controllers.
- No physical/flight qualification claim without independent evidence.

## Composition

Composes with #8145, #8153, #1803, #1972, #1840/#3421, #4298 and #3952. It does not create another resource ledger, generic power optimizer, ECLSS simulator or flight-control authority.
