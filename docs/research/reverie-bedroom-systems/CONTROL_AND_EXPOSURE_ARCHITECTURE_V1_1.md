# REVERIE v1.1 — Control and Exposure Passport architecture

## Control hierarchy

- Tier 0: independent deterministic safeguards and hardware interlocks.
- Tier 1: constrained supervisory control inside a verified envelope.
- Tier 2: adaptive prediction and advice; must abstain under invalid data or out-of-distribution conditions.
- Human override and per-occupant control remain available.

No AI or network dependency may disable mandatory ventilation, electrical protection, thermal cut-outs, condensate protection or manual override.

## Multi-occupant fairness

Do not optimize majority preference. Use lexicographic priorities: safety; IAQ; moisture; worst-occupant deviation; total occupant deviation; noise/maintenance; energy/lifecycle. Publish each occupant's outcome and any Pareto conflict. Do not treat inactivity as consent.

## Exposure Passport record

The Draft 2020-12 schema carries record/run ID; zone, channel, unit and sensor identity; offset-aware start/end UTC; aggregation type; numeric value or explicit null; quality (valid, suspect, invalid, missing or estimated); uncertainty, measurement range and calibration reference; configuration digest; reason, estimation method and source record IDs.

Quality-dependent semantics:
- valid: numeric value, uncertainty and calibration reference required;
- missing: value must be null and a reason required;
- estimated: numeric value, method and source-record IDs required;
- suspect/invalid: retained with reason and never counted as valid coverage.

Application validation additionally enforces positive interval duration, unique IDs, stream-local non-overlap, clock quality and expected-window coverage. Coverage identity is (zone, channel, sensor_id), so left/right or redundant sensors can legitimately overlap.

## Coverage and realization

Valid coverage = valid interval union / full predeclared reporting window for each expected stream. An expected but absent stream = 0%.

Profile realization = measured duration inside declared environmental tolerance / full scheduled controllable duration. Report command acknowledgement, actuator execution, observation coverage and environmental realization separately. Missing observation time cannot count as realized time.

## Privacy

No camera or microphone recording is required. Acoustic records contain levels/spectra, not speech. Wearables are optional research instruments with separate consent and retention. No default cloud telemetry or subscription requirement for essential operation.
