# BENCH-SPACE-017 — Physical model and data baseline audit v0.1

**As-of date:** 2026-12-16  
**Purpose:** prevent model-role conflation and establish a realistic order for external reproduction.  
**Parent:** #1759 · **Child:** #8116 · **Draft integration:** #8117  
**Claim ceiling:** this is a source/availability audit. No model in this document has been executed by this work.

## Executive conclusion

There is no single SOTA model that should be treated as a universal oracle. The relevant systems have different state representations, domains, outputs and fidelity.

The sensible path is:
1. use public MOCAT-SSEM as a first aggregate physical-model integration candidate after its runtime/dependency contract is resolved;
2. use the public OPUS/PMD-bond code+data archive as an economic-physical reproduction target, subject to retrieving and pinning the Zenodo archive;
3. use Kessler@home v2 published validation figures as external reference points for now, not as an executable reproduction, because the project stated its simulator source and raw sweep output were closed/unavailable while the paper programme was underway;
4. use NASA LEGEND and ORDEM only for compatible model comparisons (long-term population evolution versus engineering flux), never compare unlike outputs as one score.

## 1. Kessler@home v2 — substantial physical baseline; not presently an open execution target

The project states that its v2 application has been used for the sweep since 2026-11-29. Its 2026-11-28/29 validation reports:
- 10 cm+ starting population at 0.98 of ESA MASTER-8 across 200–2,000 km, within 5% in 400–1,200 km;
- historic 2009/2017/2024 population hindcasts with 3–18% differences by object class/year, with residual directional errors (8–16% too few fragments deorbit, 14–16% too many dead satellites);
- 31.7 catastrophic collisions in the 200-year IADC comparison scenario versus six agency-model range 22–40;
- 1–10 cm debris at 1.36 × MASTER-8 and corresponding flux 1.2–6 × ORDEM 3.2, noting the reference models differ themselves;
- 200-year population growth +11.8% versus six-agency mean +30% (19–36%), with the remaining cause not established;
- explicitly states that 200-year predictions cannot be checked against historical observations and that **operators do not change launches, disposal reliability or collision-avoidance response as the simulated environment changes**. A reported “runaway probability” is conditional on one scenario's fixed assumptions, not a forecast.

The project status page reported (2026-12-16 11:00 UTC) 7,169,898 of 120,960,000 work units complete (5.93%) and 14,017 of 302,400 scenarios completed. This is a dated progress snapshot, not a final result.

**Availability constraint:** the project's public forum stated on 2026-11-06 that the app/model source was closed at that time and that full raw results would likely not be available before the research papers. No later public release was established in this audit. Therefore:
- do not claim bitwise reproduction or raw-output comparison;
- do not make Kessler@home a required build dependency;
- use only cited, dated, scope-qualified published validation facts until a public source/data release and license are confirmed.

Sources:
- V2 validation: https://www.kesslerathome.org/validation_v2.php
- live project status: https://www.kesslerathome.org/server_status.php
- project statement on source/data access: https://kesslerathome.org/forum_thread.php?id=2

## 2. MOCAT-SSEM — best first public aggregate-model adapter candidate

Repository: https://github.com/ARCLab-MIT/MOCAT-SSEM  
Pinned source snapshot inspected: `1c3babc63dfc580b1f132ce969f5c07ea5fd6f5f` (main, 2026-12-16 audit)  
License file: MIT (copyright ARCLab, 2023).

Its README describes MOCAT-SSEM as a probabilistic source–sink evolutionary model for long-horizon LEO population evolution. It propagates **species** and altitude shells rather than individual objects; README describes this as faster while omitting single-object information. Workbooks include:
- MOCAT-3 (unslotted satellites, derelicts, debris);
- MOCAT-4S (slotted and unslotted satellites, derelicts, debris);
- multi-mass species model.

The public README marks optimizer-run demos, endogenous initial population and mass-binned debris as work-in-progress for the described beta release. The repository contains MATLAB live workbooks (`.mlx`) and MATLAB functions; for example the scenario constructor has configurable altitude shells, integrator and density model. A launch function called `launch_func_model_loop` can update launch rates from a secondary model run, and PMD functions define active-to-derelict transitions. These code paths should be inspected at the exact selected commit before an adapter is written; their existence does not prove that an end-to-end OPUS-style calibrated feedback model is available out of the box.

**Use it for:** aggregate shell/species population trajectories, source/sink and policy sensitivity, long-horizon lower-fidelity coupling.

**Do not use it for:** individual conjunction geometry, object-level trajectories, CDM/Pc calculations, or claims that its aggregate state replaces an orbit-determination catalog.

**Execution blocker in the present environment:** no MATLAB or Octave executable is installed. MOCAT uses `.mlx` workbooks and MATLAB functions including `datetime`, `ode15s` and symbolic arrays; Octave compatibility and toolbox requirements have not been established. Pin and inspect dependencies first; do not assume the public repo is directly executable under Octave.

Source:
- repository README and code: https://github.com/ARCLab-MIT/MOCAT-SSEM/tree/1c3babc63dfc580b1f132ce969f5c07ea5fd6f5f
- MIT license: https://github.com/ARCLab-MIT/MOCAT-SSEM/blob/1c3babc63dfc580b1f132ce969f5c07ea5fd6f5f/LICENSE

## 3. OPUS — existing coupled economic/physical baseline; reproduction target

Two relevant 2026 publications should be distinguished:
- *Do economic principles explain orbital use in space?* Journal of Environmental Economics and Management 139 (August 2026), DOI 10.1016/j.jeem.2026.103396. OPUS combines endogenous launch decisions with MOCAT-4S and compares predicted orbital use with a satellite-year panel (1957–2022). It explicitly treats collision risk as a deterrent to launch at congested/risky altitudes.
- *Bonds improve post mission disposal compliance and the sustainability of low Earth orbit*, Nature Communications 17 (15 September 2026), DOI 10.1038/s41467-026-77660-4. The study uses OPUS coupled to MOCAT-SSEM; it runs 25-year scenarios, uses 30 shells from 200–2,000 km, and has three active satellite species (constellation, non-constellation and CubeSat). The paper's code and data are stated to be publicly available at Zenodo DOI 10.5281/zenodo.20506352, with no access restrictions.

The PMD paper's own method/limitation text is important:
- The economic model describes launch choices of a **representative operator**, solved for multiple satellite species.
- It explores a three-market substitution illustration (20%, 40%, 40%), with substitution rates 0–0.9; the authors state satellite service market substitution elasticity has not been published and the range is explored rather than estimated.
- Its disposal compliance function (C_h(b)) combines historical baseline compliance with a parametric bond-response curve.
- Its derivation assumes no random failures during active lifetime ((w=0)).
- Authors explicitly identify omitted factors: heterogeneous operator risk preferences and financing costs, insurance/underwriting constraints, spectrum/licensing interactions, and stochastic failures affecting disposal capability.
- It evaluates debris-based sustainability measures (including UMPY) and explicitly identifies re-entry atmospheric effects as an area for future work.

This is not a criticism of OPUS; it is a well-defined extension surface. Our question is whether the conclusions remain stable when those omitted mechanisms are populated with defensible, independently measured heterogeneity and when physical-model uncertainty is propagated into policy decisions.

**Reproduction status:** the Zenodo archive has not yet been retrieved or executed here. The DOI and publication are public references, not a reproduced result. Do not claim reproduction until exact archive files, license, source revision, dependencies, input data and reference outputs are captured.

Sources:
- OPUS orbital use: https://doi.org/10.1016/j.jeem.2026.103396
- PMD bond paper and code/data availability: https://doi.org/10.1038/s41467-026-77660-4
- PMC full text: https://pmc.ncbi.nlm.nih.gov/articles/PMC13672303/
- Zenodo archive: https://doi.org/10.5281/zenodo.20506352

## 4. Launch-cost and access dataset — useful, but for a narrow estimability target

Dataset: *Geopolitics and space access: cost asymmetries and strategic dependence*  
Mendeley DOI: 10.17632/h3zd97dzfm.1  
Version 1, published 2026-07-17, CC BY 4.0.  
It contains 6,740 launches from 1960–2025, covers 16 geographical entities and standardizes costs to 2024 USD LEO-equivalent.

The associated October 2026 Economics Letters paper reports 2025 average cost estimates from $3,225/kg for the US to $13,302/kg for India; Europe $9,897/kg, Russia $6,682/kg, China $5,809/kg, Japan $5,287/kg. It notes that India's high number reflects small launcher size and fixed-cost amortization. It reports over 80% US payload share in 2025 and a concentration of global payload at one large provider. These are author estimates, not a universal current price quote.

**Identifiable use:** launch-cost/access asymmetries, country/launcher concentration, experience curves and sensitivity of modeled launch cost assumptions.

**Not identifiable from this dataset alone:** satellite-service demand elasticity, firm-specific finance/credit constraints, disposal preference, insurance access, PMD success, servicing uptake, operator risk preference or causal policy effects.

Sources:
- Mendeley record and license: https://data.mendeley.com/datasets/h3zd97dzfm/1
- Economics Letters paper: https://doi.org/10.1016/j.econlet.2026.113182

## 5. NASA ORDEM / LEGEND — distinct roles

- **ORDEM 3.2** is an engineering debris-environment model for debris flux and impact directionality, and may be used to benchmark ground-based debris measurements/observations. It is not interchangeable with long-horizon source–sink or orbital-evolution models.
- **NASA LEGEND** is a long-term 3D debris-environment evolutionary model; comparisons require compatible size, population, altitude, time horizon and output semantics.

Sources:
- ORDEM 3.2: https://www.nasa.gov/odpo/ordem-3-2-od-engineering-model/
- NASA Orbital Debris Program Office / LEGEND material: https://orbitaldebris.jsc.nasa.gov/

## 6. Consequence for BENCH-SPACE-017

The defensible next sequence is:

1. **MOCAT-SSEM profile and dependency audit**: pin exact source commit, inventory required toolboxes/data files, identify a small official workbook/reference run, and establish MATLAB execution route. This can become the first aggregate physical receipt if and only if the run actually executes.
2. **OPUS replication**: retrieve Zenodo 20506352; hash all source/data files; capture environment; reproduce one paper figure/table/reference case. OPUS is the stronger behavior/economics baseline.
3. **Kessler@home comparison**: ingest only dated published validation results until the source and raw data are released under an accessible license. Mark its execution profile `NOT_ASSESSED`.
4. **Matched extension**: keep physical engine and initial conditions fixed; vary operator financing, size, risk preferences, insurance, market access, disposal failures, information freshness and regulatory leakage. Use common random numbers and pathwise joins.
5. **Independent challenge**: compare policy conclusions against another compatible model family. If feasibility/ranking reverses, report the reversal and withhold a robust policy claim.

The first empirical model is therefore not “our new simulator”: it is a faithful, traceable MOCAT-SSEM/OPUS baseline with a behavioral overlay only after baseline reproduction.

## 7. Explicit environment state

At audit time in this execution environment:
- `python3` exists (3.13.5);
- `jq` and `unzip` exist;
- `matlab`, `octave`, `cargo` and `rustc` are absent.

No MOCAT, OPUS, Kessler@home, NASA LEGEND or ORDEM execution is claimed here. No external dataset bytes have been ingested. The current PR's schema checks are only record-shape/admission-class checks.
