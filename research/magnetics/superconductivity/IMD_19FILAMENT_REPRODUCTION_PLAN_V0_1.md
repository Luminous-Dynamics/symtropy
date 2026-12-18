# 19-Filament IMD MgB2 Reference Reproduction Plan v0.1

**Source:** Kováč et al., *Square filamentary MgB2 wire fabricated by the internal Mg diffusion method*, Superconductivity 17 (2026), 100238, DOI: 10.1016/j.supcon.2026.100238.  
**Status:** source-derived reproduction protocol; no reproduction experiment has been performed.

## 1. Why this is a multi-endpoint reference

The article's headline result is not sufficient to characterize the conductor. The 19-filament MgB2/Nb/CuNi30 wire has a 14.2% MgB2 area fraction and 17.6% void area; average filament size is about 160 µm. The paper reports the source-defined threshold engineering current density (J_{e,t}=10^4;\mathrm{A\,cm^{-2}}) at 4.2 K and 6.5 T for the 1.1 mm wire. The main text also reports a 1 µV cm−1 transport criterion and 70 mm short samples.

The same material family has significant process and scale-transfer trade-offs:
- the best critical current for the 1.1 mm wire occurs after 640 °C / 30 min, while the highest onset transition temperature ((T_{c,on}\approx39.1) K) is reported after 655 °C / 30 min in the large furnace;
- the 0.68 mm wire has its best (I_c(B)) around 635 °C in the small furnace and reaches the same (J_{e,t}) threshold at 5.8 T;
- the 19CuNi short sample has an irreversible strain around 0.27% and an irreversible stress around 200 MPa at 4.2 K / 6 T;
- the two non-insulated wind-and-react coils recover only about 85% (1.1 mm wire) and 62% (0.68 mm wire) of the corresponding short-sample critical current under the article's reported comparisons.

These must be reproduced as separate endpoints. An improvement in one cannot compensate for failure in another.

## 2. Source-locked architecture and process metadata

Recover and preserve the following source-reported details as a reference manifest:

- 19-filament undoped MgB2 conductor with Nb barrier and CuNi30 outer sheath (70% Cu / 30% Ni).
- Initial Mg rod: 3.18 mm, 99.93% purity; pre-anneal 280 °C / 45 min.
- Nb tube: 6.22 / 7.87 mm dimensions; pre-heat-treatment 1000 °C / 45 min.
- Amorphous B powder: 99.8% purity, particle size below 1 µm.
- Hand densification followed by rotary swaging; reported B theoretical density rises from about 26% after hand densification to close to 50% after swaging.
- Mg/B/Nb composite swaged to 1.95 mm, annealed 280 °C / 45 min and divided into 19 pieces.
- Nineteen pieces inserted into CuNi30 tube (10 / 12 mm), annealed 650 °C / 30 min in Ar, then swaged to 7 mm and rolled to 1.1 mm square, with about 10% area reduction per pass.
- Further two-axial rolling with applied tension produced 0.9, 0.78, 0.68 and 0.59 mm square samples.
- Heat treatment: 630–655 °C for 30 min in high-purity Ar near atmospheric pressure. Small- and large-furnace thermal histories differ materially: the reported small furnace has a fast ramp (~100 °C/min) and cooling (~63 °C/min) with up to ~7 °C overshoot; the large furnace has a slower ramp (~16 °C/min), slow cooling and no overshoot.
- Geometry fractions for the 1.1 mm square wire: CuNi30 35.8%, Nb 32.4%, MgB2 14.2%, void space 17.6%.

Do not replace a missing detail with a guessed default. The field angle reference, voltage-tap spacing, exact current-field point used for every coil ratio, and full raw instrument settings must be transcribed from supplementary material or marked unknown and requested from the authors.

## 3. Reproduction tiers

### Tier 0 — source-data reconstruction

Before synthesis:
1. Digitize the published (I_c(B)), (J_e(B,T)), (n(B)), (T_c), strain, stress and coil curves using version-pinned tools.
2. Preserve the source figure/page, pixel coordinate calibration, digitization scripts, extracted points and digitization uncertainty.
3. Separate the 1.1 mm and 0.68 mm wires, the two furnace profiles, short samples and coils.
4. Recreate the source's (J_{e,t}) crossings without converting them into an ordinary (J_c) result.
5. Record unreported measurement conditions as unknown.

### Tier 1 — short-sample reproduction

Use at least three independently fabricated lots as the experimental units. Multiple cut samples from the same lot are nested technical replicates, not independent (n).

Primary reference arms:
- 1.1 mm square, 19 filaments, source-matched CuNi30/Nb architecture, 640 °C / 30 min large-furnace profile: critical-current reference.
- Same architecture, 655 °C / 30 min large-furnace profile: (T_{c,on}) / transition-width reference.
- 0.68 mm rolled wire, 635 °C / 30 min small-furnace profile: thin-wire critical-current reference.

A matched small-furnace / large-furnace comparison is required. Nominal setpoint and dwell are not enough: record specimen temperature as a function of time, ramp, overshoot, dwell, cooling, furnace position, Ar purity/flow/pressure and sample thermal mass.

Per lot, take longitudinal samples from declared head/middle/tail positions. Preserve the 50 mm resistivity geometry and 70 mm transport-current geometry as separate measurement types. The paper reports (R(T)) from 25–300 K at 100 mA and (I_c) using 1 µV cm−1 at 4.2 K and elevated temperatures / fields; reproduce these exact source conditions before adding new conditions.

### Tier 2 — strain and coil transfer

- Measure (I_c(\epsilon)) and (I_c(\sigma)) at 4.2 K / 6 T using a documented strain gauge, load train, calibration and uncertainty.
- Report the irreversible-strain definition and irreversible-stress definition separately.
- Wind one matched non-insulated coil from each independent lot where feasible. Record turns, length, diameter, interlayer insulation, winding tension, reaction profile and voltage compensation.
- Compare coil and corresponding short-sample (I_c) at the same temperature, field, electric-field criterion and voltage-tap definition.
- Report inter-filament/current redistribution, self-field, ramp-induced voltage and contact geometry.

The 85% and 62% values are source-specific transfer references, not universal pass thresholds. A different coil geometry or insulation scheme is not directly comparable.

## 4. Required measurement and uncertainty contract

Every transport result must include:
- (I_c), (J_e), and any (J_{e,t}) separately;
- metric definition and exact denominator;
- sample and voltage-tap lengths;
- voltage criterion in µV/cm and raw (V(I)) traces;
- temperature and calibration;
- field magnitude, orientation and reference axis;
- geometry digest and cross-sectional segmentation;
- (n)-value fitting voltage interval and method;
- uncertainty budget, instrument/calibration IDs, raw-data digest and specimen/lot provenance.

For a source-defined (J_{e,t}), the schema must retain the paper's definition. It must not be silently normalized into an assumed universal threshold.

## 5. Proposed reproduction gates

These are programme targets, not published standards or achieved results.

1. **Transport reproduction:** 1.1 mm reference (J_{e,t}) at 4.2 K / 6.5 T within a preregistered ±10% engineering reproduction band, after source geometry and measurement conditions are matched.
2. **Transition reproduction:** recover the two distinct annealing outcomes: 640 °C / 30 min for high (I_c), and 655 °C / 30 min large-furnace profile for the highest reported (T_{c,on}); do not force these into one optimum.
3. **Mechanical reproduction:** independently resolve the ~0.27% irreversible strain and ~200 MPa irreversible stress reference, with measurement uncertainty and specimen geometry reported.
4. **Coil transfer:** report per-lot coil/short-sample ratios under matched conditions; investigate source-reported 85% and 62% outcomes rather than averaging them.
5. **Longitudinal uniformity:** report full-length variation and confidence intervals. A short coupon result cannot qualify a long-length conductor.

A failed hard gate remains visible; do not collapse endpoints into a weighted average.

## 6. Limitations and unresolved source items

The main article text does not expose every detail needed for exact reproduction, including full field-angle setup, voltage-tap length and all coil comparison points. These stay open items for supplementary-material review or author clarification. The reproduction protocol is not itself a reproduced result.
