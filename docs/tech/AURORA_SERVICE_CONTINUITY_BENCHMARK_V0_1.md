# AURORA service-continuity benchmark v0.1

## Purpose

Compare life-support, power, thermal, food, cargo and maintenance systems by the service they actually deliver to the consumer over time. This prevents an individual process from appearing successful through high nominal conversion or uptime while product quality, distribution, reserves, repair or timing fail at the mission boundary.

## Core definitions

For a service s, let:

- D_s(t) be required demand rate at the consumer boundary;
- Q_s(t) be measured delivered quantity rate at that same boundary;
- G_s(t) be the Boolean result of all mandatory product-quality and operating-envelope gates.

Define accepted delivery rate:

`Qacc_s(t) = Q_s(t)` when all mandatory quality gates pass, otherwise `Qacc_s(t) = 0`.

The integrated qualified service fraction over a declared interval T is:

`C_s = integral_T min(D_s(t), Qacc_s(t)) dt / integral_T D_s(t) dt`.

This is bounded from 0 to 1 when total demand is positive. It measures delivered, quality-qualified demand coverage. It is not a substitute for reporting catastrophic threshold breaches, because an average can hide a short but unacceptable event.

Also report separately:

1. **Unmet demand:** `U_s = integral_T max(0, D_s(t) - Qacc_s(t)) dt`, with physical units (kg, kWh, litres, meals or service-specific units).
2. **Critical service-floor exposure:** total duration and count of intervals where accepted delivery falls below the mission-defined minimum floor. The floor is not set by this generic document; the safety authority and mission profile must define it.
3. **Quality excursion exposure:** total duration, count, severity and disposition of any mandatory quality-gate failure. A rejected product contributes zero accepted delivery for the affected interval.
4. **Time to restore qualified service:** from confirmed fault/detection state to first independently accepted delivery at the consumer boundary. Report detection, isolation, diagnosis, repair, verification and requalification components separately.
5. **Reserve autonomy:** inventory of quality-qualified reserve divided by the time-varying critical demand profile, with shelf life, losses, distribution constraints and reserve uncertainty included.
6. **Maintenance burden:** planned and unplanned crew/robot hours, access/gather/stow time, consumable and spare mass, downtime, tools and post-maintenance requalification.
7. **Energy and thermal burden:** average/peak electric power, energy per accepted service unit, rejected heat, transient duty and radiator allocation.

## Reporting vector — not one weighted score

For every service and scenario publish:

`(C_s, U_s, T_floor, T_quality, t_restore, T_reserve, M_s, P_avg, P_peak, Q_heat, m_spares, uncertainty)`.

Do not collapse this vector into one composite value before hard safety/quality/service floors pass. A high C_s cannot compensate for an out-of-spec product release, an uncontained contaminant, a failed independent fallback or a critical service-floor breach.

## Matched-comparison protocol

- Same mission profile, crew demand trace, duration, environmental envelope and consumer-side acceptance criteria.
- Same accounting boundary: all sources, rejects, purges, storage, distribution and downstream quality acceptance included.
- Same measurement coverage and calibration/uncertainty treatment; missing intervals remain visible and cannot be silently imputed as successful service.
- Separate nominal, peak, transient, degraded, single-fault and common-cause scenarios.
- Include maintenance actions, outages, replacement parts, shelf life, crew/robot time and post-maintenance qualification.
- Freeze scenarios and scoring before holdout runs; publish failures, aborts, manual interventions and missing data.
- Compare component-level, subsystem-level and consumer-level results separately. Component MTBF or uptime does not equal service continuity.

## Proposed AURORA gates

The initial gate is methodological: instrument and demonstrate this accounting on a ground test with a frozen demand trace and independent consumer-side measurement. Numeric M3/M4 service floors remain open until the responsible canonical domain owner and mission safety authority define them.

Candidate research targets may be established only after a baseline distribution exists. For example, an improvement target should be stated as a reduction in unmet-demand exposure or restoration time under matched scenarios, while preserving product quality and all critical service floors. No percentage-improvement target is accepted if it masks more quality excursions or a worse tail-risk profile.

## Example applications

- **CO2 removal:** count only cabin-side CO2 delivery within the approved limit, not sorbent adsorption mass alone.
- **Oxygen:** count only oxygen meeting purity/pressure and distribution criteria at the crew interface, not electrolyzer stack outlet alone.
- **Water:** count only accepted potable water at the point of use, not gross processed water or a recovery percentage with an unmatched denominator.
- **Food:** count nutritionally qualified, safe, edible and available meals, not biomass dry mass.
- **MFECR:** count no crew service until product streams are characterized and accepted; lab conversion/selectivity remains a process research result.
- **Maintenance:** count service as restored only after independent inspection and requalification, not when the replacement or repair command completes.

## Claim ceiling

This benchmark definition is a proposed integration metric. It is not a measured AURORA result, does not set human-rated safety limits, and does not establish mission feasibility. Canonical subsystem owners retain detailed physical models, test procedures and qualification authority.
