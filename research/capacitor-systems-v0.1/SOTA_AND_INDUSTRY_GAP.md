# SOTA and industrial gap — CAP-001 R11

## Lead-free ceramic operating points

| Architecture | Reported point | Device/process detail |
|---|---|---|
| TTB polarization-discontinuity MLCC (2026) | 15.8 J/cm3 Wrec; 97.5% efficiency | Four effective ~15 µm layers; Pt internal electrode; Ag termination; 1180 °C sinter |
| Targeted polar-entropy TTB MLCC (2026) | 17.6 J/cm3; 96.8%; service point 15.0 ± 0.1 J/cm3 / 95.1 ± 2.1% over -40 to 125 °C | Pt internal electrode; ~3.7 µm layers; tape-cast; 1200 °C sinter |
| Multi-coating TTB/perovskite MLCC (2026) | 23.2 ± 1.2 J/cm3; 92.8 ± 0.4%; Eb 1404 ± 19 kV/cm | ~19 µm layers; Pd internal electrode; Ag termination; 1280 °C sinter |
| High-entropy BNT MLCC (2026) | 20.64 J/cm3 Wrec; 94.2% efficiency | Separate Wdis, thermal and fatigue points remain distinct |
| Multisite high-entropy TTB MLCC (2025) | 20.2 J/cm3; 93.8% | Electrode and process details require supplementary-source extraction |

Sources:
- https://doi.org/10.1002/adma.73913
- https://doi.org/10.1038/s41467-026-75156-9
- https://doi.org/10.1038/s41467-026-75708-z
- https://doi.org/10.1038/s41467-026-69279-2
- https://doi.org/10.1021/jacs.5c12566

## Industrial manufacturing context

Industrial BaTiO3 BME-MLCCs use Ni internal electrodes, reducing-atmosphere co-firing and carefully controlled reoxidation/defect compensation. Published BaTiO3 manufacturing literature discusses common class-II dielectric layers below 3 µm and advanced research examples around 400 nm. These are manufacturing references, not direct performance comparators for high-field pulse TTB MLCCs.

The 15 µm Pt example is 37.5 times the thickness of a 400 nm reference; the 19 µm Pd example is 47.5 times; the 3.7 µm Pt example is 9.25 times. These ratios describe thickness difference only, not a performance gap. The 3.7 µm TTB stack is a useful starting point for progressive process translation.

The 2024 critical review describes Ni oxidation/reducing-atmosphere co-fire conflict, reduction defects and reactions with some Bi-containing dielectrics. Later BaTiO3 Ni-Sn/Ni-In work shows that alloying can change interface barriers and diffusion. None of those results proves a transferable electrode recipe for the TTB or BNT compositions.

## Proposed internal translation gates

These are experiment-specific programme targets, not standards:
- Reproduce parent-electrode device within a frozen tolerance before any electrode substitution.
- Preserve at least 95% of matched parent Wrec at the first BME demonstration while meeting the same predeclared efficiency floor.
- Pilot electrode continuity ≥97% with an explicit sampling plan and confidence interval; this is a screening target, not a universal industrial limit.
- No detected continuous conductive reaction layer above the declared microscopy detection limit.
- No delamination or through-layer cracks in the predeclared sample set.
- Candidate lower-tail breakdown quantile not statistically inferior to matched parent under the same field protocol.
- Progress thickness only one stage at a time.
- Report pilot yield numerator/denominator and confidence interval; do not infer high population yield from a handful of selected devices.
- Report cost and manufacturing energy per accepted component; no cost claim until a bill of materials and process inventory exist.

## Device-level comparator rule

Compare finished capacitors only when application, voltage, pulse width, temperature, field, dimensions, mass, terminals and service-life protocol are matched. A 400 nm portable MLCC is an industrial process benchmark, not an equivalent energy-storage device to a high-field pulsed-power MLCC.
