# CAP-Q — Base-metal-electrode translation for high-energy lead-free MLCCs

## Research question

Can high-energy lead-free relaxor/TTB ceramic architectures be translated from laboratory Pt/Pd multilayer stacks into repeatable, manufacturable electrode/process systems without losing their energy/efficiency advantage or introducing unacceptable leakage, interface degradation, humidity sensitivity, fatigue or yield loss?

## Literature-grounded parent devices

1. Polarization-discontinuity TTB MLCC: 15.8 J/cm3 Wrec, 97.5% efficiency; four effective ~15 µm layers, Pt internal electrodes and Ag terminations; sintered at 1180 °C. Separate 25–150 °C point: ~13.04 ± 0.41 J/cm3 and 95.43 ± 2.61%.
2. Targeted polar-entropy TTB MLCC: 17.6 J/cm3 Wrec, 96.8% efficiency; Pt internal electrodes, ~3.7 µm layers, tape cast and sintered at 1200 °C. Separate -40 to 125 °C service point: 15.0 ± 0.1 J/cm3 and 95.1 ± 2.1%.
3. Multi-coating TTB/perovskite MLCC: 23.2 ± 1.2 J/cm3 Wrec, 92.8 ± 0.4% efficiency, mean breakdown field 1404 ± 19 kV/cm; ~19 µm layers, Pd internal electrodes, Ag terminations and 1280 °C sintering. A separate discharge test reports 34.7 ns at a different field; temperature, frequency and fatigue measurements are separate tests.

These distinct designs show that the TTB literature spans ~3.7–19 µm dielectric layers and Pt/Pd internal electrodes. Do not treat the performance points as one frontier or pair energy, efficiency, endurance and discharge time unless the primary paper measures them at the same conditions.

## Why BME translation is difficult

Industrial BaTiO3 BME-MLCCs use nickel internal electrodes and reducing-atmosphere co-firing to suppress Ni oxidation. That same oxygen chemical potential can reduce the oxide dielectric, create oxygen vacancies and electronic defects, increase leakage, or cause secondary phases. Reoxidation may restore insulation but can also affect the electrode/interface. Temperature, oxygen partial pressure, dwell, shrinkage, electrode diffusion and dielectric defect chemistry form a coupled process window.

A 2024 critical review identified Ni/dielectric compatibility as a key obstacle for high-energy lead-free MLCC translation and noted that the high-energy devices it surveyed had not used Ni internal electrodes. This is a time-bounded review statement, not a universal claim about every later paper. The 2026 TTB examples above specifically use Pt or Pd.

Ni-Sn and Ni-In alloy studies in BaTiO3 show that electrode alloying can change interfacial segregation, diffusion, barrier behavior and lifetime. These are mechanism comparators, not transferable recipes for TTB or BNT compositions.

## Paradigm shifts

1. Electrode–dielectric co-design, not dielectric-first design.
2. Process-window-first candidate selection: temperature, pO2, dwell, shrinkage, redox and reoxidation compatibility must be screened before electrical optimization.
3. Engineer the interface deliberately: quantify reaction layers, elemental diffusion, segregation, electrode continuity, adhesion, contact resistance and local voiding.
4. Use architecture-specific thickness ladders, not a leap from thick research layers to submicron commercial layers.
5. Optimize reliability distributions and independent lots, not showcase samples.
6. Include manufacturing yield, process mass intensity, firing energy, rejected units and cost per accepted component.

## Work packages

### Q0 — Reproduce parent device

Reproduce the published-electrode reference (Pt or Pd, matching the selected parent) from a frozen powder lot. Lock powder history, tape casting, binder, green density, layer thickness, active layer count, electrode geometry, terminals, firing profile, fixture and electrical waveform.

Measure phase fractions, density/porosity, layer thickness distribution, electrode continuity, interface chemistry, leakage/IR, P–E loops, Wrec, efficiency, breakdown distribution, pulse discharge and fatigue.

### Q1 — Redox and co-fire map

Map oxygen partial pressure, temperature and dwell. Record the actual pO2 at the sample zone, not just the furnace setpoint. Use TGA/dilatometry, XRD/Rietveld, impedance/IR and appropriate defect-sensitive characterization. Measure reduction damage and reoxidation recovery separately.

### Q2 — Electrode/interface comparison

- Parent electrode (Pt or Pd) is the positive control.
- Ni is the primary BME candidate only after Q1 establishes a plausible redox window.
- Ni-Sn and Ni-In are mechanism comparators, not assumed solutions.
- A lower-temperature Ag/Ag-Pd route is a separate branch if densification below ~950 °C can be achieved without unacceptable secondary phases or loss of energy performance.

Compare reaction-layer thickness, diffusion profiles, electrode continuity, adhesion, leakage, IR, breakdown and failure distribution.

### Q3 — Thickness ladder

Use architecture-specific progressions. For the ~15 µm parent: 15 → 10 → 5 → 3 µm. For the ~3.7 µm parent: 3.7 → 3 → 2 → 1 µm. For the ~19 µm parent: 19 → 15 → 10 → 5 µm. Each stage must pass before proceeding.

Track shrinkage mismatch, warpage, cracks, delamination, pore distribution, electrode discontinuity, field concentration and breakdown tails.

### Q4 — Product and manufacturing gate

Use multiple independent powder/electrode lots and firing runs. Report yield with a confidence interval. Test temperature cycling, humidity-with-bias, voltage-hold, pulse endurance, insulation resistance, thermal rise, mechanical handling and failure analysis. Record finished-component dimensions/mass, terminal materials, process energy, process mass intensity, rejected-material fraction and cost per accepted unit.

## Stop conditions

Stop a candidate branch for an uncorrectable secondary phase, pervasive cracking/delamination, unacceptable electrode discontinuity, leakage/IR outside the predeclared limit, or breakdown-tail collapse against the matched parent. Missing or uncertain data are not passes.

## Decision

The first deliverable is a process-compatibility map and a matched parent-electrode versus BME dataset. It is not a new recipe or a claim that Ni is already compatible.
