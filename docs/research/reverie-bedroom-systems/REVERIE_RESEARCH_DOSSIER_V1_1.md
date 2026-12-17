# REVERIE v1.1 — Research and engineering dossier

**Status:** Research specification and reference-model package. Not a certified product, medical device, building design, or validated controller.

## 1. Thesis

REVERIE is an interoperable engineering and assurance platform for bedrooms. Its design object is the **time-varying exposure experienced by each occupant**, not a thermostat setpoint, room-average score, or single smart device.

The bedroom is a coupled system: passive envelope, outdoor conditions, air distribution, moisture, radiant and convective heat transfer, sound, light, bedding, occupant preferences, equipment, and maintenance.

The product strategy is to integrate qualified third-party components where they already work well; design room geometry and service interfaces around them; provide bounded local control and independent evidence; develop proprietary hardware only where fair testing reveals a persistent gap; and publish a bedroom-specific benchmark that evaluates REVERIE and non-REVERIE configurations under matched conditions.

## 2. Research findings

### Personal thermal comfort is established; reliable deployment remains open

Xu and Ghahramani (2026) reviewed 35 real-world personal thermal-comfort deployments. The review reports energy reductions up to 39% in particular deployments, with 80% relying on rule-based control. These are heterogeneous building results, not a bedroom forecast or a REVERIE claim. DOI: 10.1016/j.buildenv.2025.114187.

Islam et al. (2026) reviewed 71 studies of fan-based personal comfort systems. Fan-based personal airflow must be a first-class comparator alongside hydronic, conductive, radiant and passive bedding options. DOI: 10.1016/j.enbuild.2026.117241.

Xu et al. (2025) reviewed 25 studies of personal comfort systems during sleep and identified promising but heterogeneous results and important research gaps. DOI: 10.1016/j.rser.2025.115474. Bhadra et al. (2026) reported a small overheated-bedroom study (n=17) of bed cooling; it supports further testing, not a universal sleep benefit. DOI: 10.1016/j.buildenv.2026.114213.

### Prediction is not deployment

Yun et al. (2026) reviewed 82 studies of non-intrusive occupant monitoring and occupant-centric control across thermal, air and visual domains. Privacy, labelled-data and field-validation barriers remain. DOI: 10.1016/j.buildenv.2026.114673.

Semasinghe et al. (2026) reviewed 92 personal-comfort modelling studies and emphasize that accuracy alone is insufficient. REVERIE should report calibration, uncertainty, abstention, held-out-person/home generalization and actual intervention utility. DOI: 10.1016/j.buildenv.2026.115160.

### Dynamic profiles must be physically realized

Zhang et al. (2026) evaluated dynamic bedroom air-temperature control in 18 Singapore homes. Only 44% of 285 valid dynamic nights met the target-profile alignment criterion; the study reported no clear overall sleep-outcome effect and greater preference for cooler pre-sleep conditions. DOI: 10.1016/j.buildenv.2026.115100.

This does not invalidate dynamic control. It establishes four distinct evidence layers: command acknowledgement; actuator execution; measured environmental realization at the intended location; and occupant response. A command sent is not proof of actuation. Actuation is not proof that the environment reached its target. Environmental realization is not proof of improved sleep.

## 3. Paradigm shifts

1. **Setpoint to exposure:** measure conditions at breathing, pillow and eye positions over time.
2. **One household objective to plural occupant agency:** publish each person's outcome and the worst-person result; do not hide one occupant behind a majority or household average.
3. **Smart device to coordinated passive/active architecture:** improve orientation, shading, envelope, acoustic separation and serviceability before adding actuators.
4. **Nightly average to trajectory:** report duration, degree-hours, episode count, longest excursion, peak deviation and recovery.
5. **Product claim to evidence passport:** bind every claim to configuration, sensor identity, calibration, uncertainty, coverage, conditions and test method.
6. **Device efficiency to total-system energy:** include HVAC, ventilation, bed conditioning, controls, dehumidification/humidification and all heat returned to the conditioned boundary.
7. **Cloud intelligence to bounded local authority:** essential operation is local; AI is advisory or constrained and cannot relax deterministic safety limits.
8. **Novel hardware to repairable interoperability:** use replaceable modules and documented interfaces; integrate existing products before inventing replacements.

## 4. Reference architecture

~~~text
SITE / OUTDOOR CONDITIONS
  sun | weather | particles | outdoor noise | pressure
                  |
PASSIVE ENVELOPE + SPATIAL DESIGN
  orientation | shade | insulation | glazing | acoustic shell
                  |
ROOM ENVIRONMENT
  measured supply/extract | filtration | temperature | humidity | light | sound
                  |
PERSONAL ZONES (per occupant)
  bed microclimate | local air movement | task/night light | physical controls
                  |
LOCAL CONTROL SUPERVISOR
  hard safety -> IAQ -> moisture -> worst-occupant comfort -> noise -> energy
                  |
EXPOSURE PASSPORT + ASSURANCE
  records | calibration | uncertainty | coverage | configuration digest
~~~

### Local control authority

- **Tier 0 — independent safety:** electrical/fire/over-temperature/condensate/ventilation protections and hardware interlocks.
- **Tier 1 — constrained supervisory control:** schedules, ventilation, shading, temperature, fans and bed conditioning within approved limits.
- **Tier 2 — adaptive advisory:** learn preferences, predict disturbances and suggest bounded changes; abstain outside the validated operating envelope.
- **Human authority:** physical override and independent occupant preferences remain available.

### Multi-occupant objective

Use lexicographic priorities rather than a single weighted wellness score: satisfy safety and mandatory ventilation; satisfy pollutant and condensation constraints; minimize worst-occupant deviation; minimize total occupant deviation; minimize acoustic burden, maintenance and actuator wear; then minimize whole-system energy and lifecycle impact.

When preferences cannot be jointly satisfied, disclose the Pareto conflict and let occupants choose an explicit policy. Inactivity is not consent.

## 5. Measurement and evidence

Instrumented prototype channels should include outdoor and indoor CO2; temperature/RH at room and breathing-zone positions; PM2.5 where relevant; supply/extract airflow; filter differential pressure; room-HVAC and bed-device electrical power; surface temperature at condensation-critical locations; pillow-position sound; and spectral light measurement at representative eye positions.

No camera or microphone recording is required. Store acoustic metrics, not conversations. Wearables are optional research instruments only, with separate consent and retention rules.

A valid measurement record carries a timestamped interval, zone, channel, sensor identity, quality state, unit, configuration digest and uncertainty/calibration context. Missing, suspect, invalid and estimated values remain distinct. An absent expected stream has zero coverage; estimated data do not count as calibrated observations.

## 6. Standards and scope

- ASHRAE 62.2-2025 is a residential ventilation/IAQ framework, not a guarantee of acceptable IAQ under every pollutant source, outdoor condition or maintenance state. Track addenda; Addendum e is listed 30 November 2026. Obtain controlled copies through authorized channels.
- ISO 7726:2025 is the measurement-instrument/method reference for thermal-environment quantities.
- ISO 7730:2025 provides contextual PMV/PPD and local-discomfort methods; it is not sleep-specific.
- CIE PS 001:2024 gives population-scoped melanopic EDI recommendations for healthy day-active adults. Preserve visual-task and accessibility needs; do not generalize the values to every population.
- WHO community-noise guidance lists indoor-bedroom reference values of 30 dB LAeq over eight hours and 45 dB LAmax,fast. These are guidance values, not a product certification or guarantee of sleep.
- ASHRAE Standard 235P is a proposed integrated IEQ project authorized in February 2026, spanning indoor air, thermal, light, acoustics and building/system factors. It is not a published requirement or REVERIE certification pathway.
- South African SANS compliance requires the controlled applicable editions, amendments, approval context and competent local professional review. This dossier does not assert compliance with a specific edition.

ASHRAE copyrighted standards text is not reproduced here; only public metadata and scope are identified. Use authorized controlled copies.

## 7. Competitive positioning

The market already has dual-zone active bed climate, adjustable firmness, fan-based bed systems, heat-recovery ventilation, tunable lighting and healthy-building frameworks. REVERIE does not claim to invent these technologies.

The defensible opportunity is system integration and assurance: room/bed heat accounting, independent occupant zones, measured breathing-zone airflow, multi-domain exposure, local-first control, uncertainty-aware provenance, matched-service energy and repairability.

A “better than SOTA” claim requires the same room, occupancy, outdoor weather, IAQ, comfort acceptability, instrument support, intervention duration and declared device boundaries. Report absolute results and confidence intervals. No weighted aggregate may conceal a hard-gate failure.

## 8. REVERIE-Bench challenge families

The proposed open benchmark has six independent suites:
- **EXP-PASS:** exposure-record integrity, calibration, missing-data and overlap negative controls.
- **PAIR-FAIR:** two occupants with opposing preferences; per-person and worst-person outcomes.
- **LOOP-FIDELITY:** commands, actuators, physical realization, settling, overshoot and disturbance recovery.
- **MATCHED-SERVICE:** room-only, passive bedding, fan PCS and hydronic/conductive PCS under matched IAQ and comfort.
- **MOISTURE-SAFE:** high humidity, cold surfaces, condensate and uncertainty margins.
- **TRANSFER-GENERALIZATION:** chronological, person-held-out and home/site-held-out performance, uncertainty and intervention utility.

Publish a result vector and hard gates, not a universal bedroom wellness score. This is a research proposal, not an established industry standard.

## 9. Status and non-claims

The local package contains screening models, a Draft 2020-12 Exposure Passport schema, calculation fixtures, benchmark requirements, experiment protocols and local tests. It does not establish physical performance, HVAC suitability, CFD/acoustic validity, SANS compliance, sleep efficacy or a state-of-the-art victory. Physical commissioning, supplier evidence, thermal-surrogate testing and prospective human feasibility work remain separate gates.
