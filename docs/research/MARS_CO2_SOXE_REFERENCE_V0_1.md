# Mars Ambient CO2 to O2 SOXE Reference v0.1

## Why this narrow slice exists

MOXIE demonstrated oxygen generation from the ambient Martian atmosphere. It did not perform crew-cabin CO2 removal. This reference keeps the atmosphere feedstock and the occupied ECLSS stream distinct so an ISRU oxygen plant cannot be credited as cabin atmosphere control.

## Model boundary

This is a stoichiometric and atmospheric-intake reference, not a SOXE stack model, compressor design, CO containment design, ECLSS sizing model, or flight qualification. It calculates:
- CO2 mass fraction from mole fraction and mean molar mass;
- ideal reaction mass closure for 2 CO2 -> 2 CO + O2;
- raw Mars atmosphere mass/volume needed for a declared O2 service;
- explicit uncollected CO2, non-CO2 gas, unreacted CO2, oxygen and carbon monoxide streams;
- density, capture, conversion and availability sensitivities;
- a linear MOXIE rate/power screen, with exclusions stated.

## Reference arithmetic

The source fixture uses NASA NSSDC's mean surface density of 0.016 kg/m3, CO2 mole fraction of 95.1%, and mean molar mass of 43.49 kg/kmol. The CO2 mass fraction is derived, not equated to the 95.1% mole fraction.

NASA OCHMO-TB-004 supplies a standard mission-day metabolic reference of 0.82 kg O2 and 1.04 kg CO2 per person per day. For four crew the oxygen demand is 3.28 kg/day; the separate cabin CO2 stream is 4.16 kg/day.

At ideal 100% capture/conversion:
- reacted ambient CO2: about 9.022 kg/day;
- CO coproduct: about 5.742 kg/day;
- raw atmosphere: about 9.375 kg/day or 585.95 m3/day at mean density;
- density sensitivity across 0.010–0.022 kg/m3: about 937.52–426.14 m3/day.

MOXIE's NASA mission summary reports 12 g/h best-run rate, while the technical table on the Perseverance instruments page lists up to 10 g/h and 300 W. Both are preserved as separate source statements. Linear extrapolation of 300 W/10 g/h is a screen only, not a scalable plant estimate.

## Safety and accounting invariants

1. SOXE ambient intake accepts only mars_ambient_atmosphere as feed source.
2. crew_cabin_metabolic_co2 is separately labelled and cannot enter the ambient SOXE stream.
3. CO coproduct receives no useful-service credit.
4. Product is not firm supply unless feedstock, process, purity and storage/delivery evidence are independently qualified.
5. Mass residual is reported; source or product uncertainty is not silently set to zero.

## Benchmarks to pursue

- 100% source/units/provenance on every reported flow.
- zero source-mixing negative controls accepted.
- mass residual within measurement uncertainty on a physical test.
- matched system-level comparison from ambient intake to accepted O2 delivery, including compressor, heater, dust conditioning, standby, thermal rejection, product quality, storage and maintenance.
- at least 20% withheld low-pressure mixture, density and fault cases after calibration.

## Composed Symtropy ownership

- #1803 owns generic resource-to-product chains.
- #1972 owns historical MOXIE capability/evidence.
- #4298 owns cabin ECLSS supportability and crew life-support sustainment.
- #3952 owns habitat/bioloop integration.
- #1840/#3421 own energy-to-service accounting.

This module is a source-bounded Mars-specific adapter and must not duplicate those owners.
