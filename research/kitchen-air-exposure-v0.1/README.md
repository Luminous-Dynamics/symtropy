# Kitchen Air Exposure Benchmark V0.1

**Status:** research protocol and synthetic executable oracle; no physical kitchen results.

Parent: [KITCHEN-SYSTEMS-001 #2313](https://github.com/Luminous-Dynamics/symtropy/issues/2313). Work item: [KITCHEN-AIR-EXPOSURE-001 #8177](https://github.com/Luminous-Dynamics/symtropy/issues/8177).

Compose existing work; do not fork the kitchen scheduler or generic spatial-design / metrology framework:
- [SPATIAL-DESIGN-001 #1766](https://github.com/Luminous-Dynamics/symtropy/issues/1766)
- [KITCHEN-METROLOGY-001 #5894](https://github.com/Luminous-Dynamics/symtropy/issues/5894)
- [KITCHEN-OPS-001 #2227](https://github.com/Luminous-Dynamics/symtropy/issues/2227)
- [CULINARY-EXPERIENCE-001 #2374](https://github.com/Luminous-Dynamics/symtropy/issues/2374)
- [KITCHEN-WORKCELL-001 #5618](https://github.com/Luminous-Dynamics/symtropy/issues/5618)

## Run locally

Python 3.10+, standard library only:

```bash
python research/kitchen-air-exposure-v0.1/src/oracle.py --test
python research/kitchen-air-exposure-v0.1/src/oracle.py --compare \
  research/kitchen-air-exposure-v0.1/fixtures/baseline.json \
  research/kitchen-air-exposure-v0.1/fixtures/candidate.json
```

The fixture values are synthetic and exist only to test the accounting contract.

## Outputs and claim boundary

Oracle contract version 1.2.0. The oracle computes two separate output families: (1) zone-wide mean, maximum interval mean, nearest-rank p95 interval mean and concentration-time integral for every monitored zone; and (2) occupant-path metrics obtained by mapping each declared occupant zone trace to the corresponding time interval. Zone-wide results help detect a rise in another monitored area while occupant-path results preserve dwell/context. The result is an **occupied-zone concentration-time proxy**, not a personal breathing-zone measurement, inhaled dose, health-risk estimate, ventilation certification, source-capture result or code-compliance determination.

For physical observations, each pollutant-zone series requires a registered instrument with a model, serial number, calibration reference, calibration status and calibration validity confirmed at trial time. Paired runs also require a randomization reference and distinct run-order identifiers. Paired comparisons require matching controlled context, occupancy traces, zone/pollutant sets, sampling windows, measurement methods and instrument identities. The declared intervention is allowed to differ and must differ.

No synthetic, simulated or literature value may be promoted to observed physical evidence. No composite score is produced. Unknown or incomplete data fail closed.

## Evidence and safety

The current package contains zero physical runs and zero selected/calibration-verified instruments. Physical cooking-emission trials require competent laboratory / occupational-hygiene review, instrument suitability and calibration, participant privacy/consent, and local professional review. This project does not provide hazardous tracer-generation, ozone or high-voltage construction instructions.
