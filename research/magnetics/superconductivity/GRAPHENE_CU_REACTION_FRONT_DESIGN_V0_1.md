# Graphene/Cu Reaction-Front Study Design v0.1

**Status:** preregistration proposal. No synthesis or measurement has been performed.  
**Primary question:** what physical and chemical state does a graphene-derived precursor produce during MgB2 IMD processing, and which state—if any—causally changes phase formation, connectivity, pinning and transport?

## 1. Separate the variables before combining them

Two mechanisms must not be conflated:

1. **Cu activation:** nanoscale Cu coating on the Mg rod changes local Mg-Cu chemistry and reaction kinetics. Sonmez et al. (2026), DOI 10.1016/j.jma.2026.102157, report Cu layers spanning 200–800 nm, MgB2 phase formation at 575 °C, a 200 nm / 625 °C condition with reported (J_c=3.9\times10^4\;\mathrm{A/cm^2}), sharper transition for 800 nm Cu, and likely MgCu2 segregation / suppressed intergranular transport at excessive Cu.
2. **Carbon-additive fate:** graphene, GO or rGO may be transformed during reaction. Starting with a graphene label does not establish that intact graphene survives or that carbon substitutes into MgB2.

The first experiment must estimate Cu effects without carbon additives. Carbon treatments are a second, separately controlled experiment. A combined Cu × carbon factorial is justified only after both main effects are independently reproduced.

## 2. Stage A — Cu activation and reaction kinetics

### Treatments

Use a source-matched baseline and a compact initial comparison:
- no Cu coating;
- 200 nm Cu;
- 800 nm Cu.

The 200 nm and 800 nm arms reproduce the reported endpoints; the uncoated arm isolates the Cu effect. If the source's full methods or data expose intermediate levels, add 400 nm and 600 nm in a preregistered response-surface extension.

Use two temperature anchors:
- 575 °C: low-temperature reaction/formation endpoint reported with Cu activation;
- 625 °C: source-reported 200 nm high-(J_c) treatment.

**Replication lock:** the available abstract does not specify every dwell, ramp, cooling, wire-geometry and transport-test detail. Before claiming a source replication, retrieve the complete methods/supplement and freeze those parameters. If unavailable, label the work an independent follow-on study, not an exact replication.

At least three independent precursor/coating/fabrication batches per treatment are proposed for the pilot; coupons from one batch remain nested replicates. Use a variance/power pilot to size the confirmatory batch count. Block furnace runs and randomize treatment positions within feasible thermal blocks.

### Direct reaction-front observations

- Measure initial Cu thickness, continuity and uniformity on Mg rods before assembly (cross-sectional microscopy and compositional mapping).
- Use differential thermal analysis / DSC to record onset, peak temperature and reaction enthalpy across matched heating rates.
- Where access permits, use in-situ high-temperature XRD to observe Mg-Cu and MgB2 phase evolution.
- Quench matched specimens at preregistered times around the measured reaction event; map radial MgB2 layer thickness, unreacted Mg/B, Mg-Cu phases and void development.
- Fit alternative reaction-front models (e.g. linear-front, parabolic/diffusion-limited and nucleation/growth forms) against the time-series. Select by held-out batch prediction and uncertainty, not by fitting one preferred kinetic law.

### Outputs

Phase onset and enthalpy; time-to-phase-fraction; radial reaction-front position and roughness; MgB2 phase fraction; MgCu2 and other secondary phases; grain size; porosity; filament connectivity; transition midpoint and width; (I_c(B,T)), (J_c), (J_e), (n)-value and strain retention.

The 800 nm condition's sharper transition is not automatically a better transport conductor. Report homogeneity and current-carrying connectivity independently.

## 3. Stage B — carbon chemical-fate experiment

Only after Stage A establishes a reproducible Cu/process background:

### Treatment arms

- no-carbon control;
- graphite control;
- graphene nanoplatelets / few-layer graphene;
- graphene oxide (GO);
- reduced graphene oxide (rGO);
- conventional carbon-additive control used in the relevant MgB2 literature.

Hold total carbon loading as closely matched as practical, but measure actual elemental C and O rather than trusting nominal additive mass. Characterize particle lateral-size/thickness distributions, oxidation state, water content, purity and dispersion before mixing. Report irreducible differences as treatment attributes, not nuisance-free equivalence.

Use one fixed Cu/process background selected before this stage. If Stage A shows strong Cu × thermal-history dependence, retain the interaction in a blocked design rather than selecting a winner post hoc.

### Chemical fate and causal mechanism

Characterize:
- pre-reaction additive morphology and C/O chemistry;
- post-reaction carbon distribution and chemical state;
- lattice parameters and possible carbon substitution;
- MgB2 grain boundaries and secondary phases;
- connectivity/porosity and grain-size distribution;
- vortex-pinning signatures and field-dependent transport.

Use complementary methods (XRD/Rietveld, Raman, XPS, SEM/EDS, STEM/EELS and, where justified, SIMS/NanoSIMS). Raman alone cannot prove substitution or survival of intact graphene after high-temperature reaction.

Optional high-cost mechanism test: use a (^{13}C)-labelled graphitic additive and isotope-sensitive SIMS/NanoSIMS to distinguish additive-derived carbon from background contamination. This is an optional tracer experiment, not a required v0.1 gate.

## 4. Independent units, blinding and anti-confounding

- Independent synthesis/fabrication batches are the statistical units.
- Multiple coupons, SEM fields and image tiles from one batch are nested observations.
- Hold out complete batches for all model selection and performance prediction.
- Blind microstructure segmentation to treatment labels.
- Randomize precursor preparation and furnace position; log actual thermal profiles.
- Keep Mg rod diameter, B particle lot, B density, Cu thickness, sheath/barrier geometry, deformation schedule and heat treatment as explicit variables.
- Do not change Cu thickness, carbon loading, sheath thickness and thermal schedule together in one unidentifiable comparison.
- Preregister exclusions, missing-data rules and primary endpoints; keep failed reactions and null results.

## 5. Hypotheses and falsifiers

| Hypothesis | Distinguishing observation | Falsifier / alternative |
|---|---|---|
| Cu promotes a local Mg-Cu liquid/eutectic pathway | thermal event plus time-resolved Mg-Cu/MgB2 phase and reaction-front change | no reproducible thermal/phase shift at matched profile |
| Excess Cu improves phase homogeneity but hurts connectivity | sharper transition / denser phase alongside Cu-rich boundary phases and lower transport | transport loss absent after independent-batch reproduction |
| Graphene-derived additive survives as interfacial carbon | post-reaction spatially localized graphitic signature | only dissolved/substitutional carbon or no additive-derived residual phase |
| Additive carbon substitutes into MgB2 | lattice/composition evidence plus independent chemical-state support | no substitution signature above detection and uncertainty |
| Interface changes improve pinning | reproducible field-dependence / pinning-force change independent of connectivity shift | apparent gain vanishes after geometry, phase fraction and connectivity adjustment |

A mechanism is not accepted from correlation alone. Require a held-out prediction or intervention that distinguishes it from the strongest alternative.

## 6. Primary endpoints and qualification

Primary endpoints are:
1. reaction-front kinetics and phase fraction;
2. final carbon/oxygen fate;
3. intergranular connectivity and porosity;
4. (T_c), (J_c(B,T)), (J_e(B,T)) and (n)-value;
5. strain tolerance and reproducibility across independent batches.

No single aggregate performance score is allowed. A treatment that raises (J_c) by reducing engineering fill factor, lowering (T_c), damaging strain tolerance or adding process variance must show those trade-offs separately.
