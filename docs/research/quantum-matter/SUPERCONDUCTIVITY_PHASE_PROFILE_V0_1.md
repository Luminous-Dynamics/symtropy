# QMA Superconductivity Phase Profile v0.1

**Status:** research/evaluation profile. **Evidence ceiling:** profile validity is not a physical discovery. QMA dispositions remain `CANDIDATE`, `QUALIFIED_FOR_REVIEW`, `REJECTED`, and `DEFER`.

## 1. Rationale

"Superconducting" is not one observable. A resistance drop, diamagnetic response, finite-frequency stiffness signal, vortex feature, or phase-map label supports a different claim. Preserve these witnesses separately; do not collapse them into one classifier target.

This profile reuses the QMA v0.1 evidence envelope. It adds no solver, confirmation state, or route around independent review.

## 2. Required witness families

Applicability must be preregistered. Missing or inapplicable witnesses are explicit, never imputed.

1. **Transport / zero-resistance**
   - Preserve raw four-terminal voltage/current traces, contact and voltage-tap geometry, noise floor, filtering, current polarity, sweep direction/rate, temperature calibration, field and orientation.
   - Define the zero-resistance bound numerically relative to a documented noise floor; include voltage resolution and tap length. "Below plotted resolution" is insufficient.
   - Preserve complete (R(T)), (V(I)), and where available (dV/dI) traces, including hysteresis and sweep history.

2. **Diamagnetic / magnetic screening**
   - Record background subtraction, sample geometry, demagnetization treatment, field history/orientation/amplitude, temperature, instrument and uncertainty.
   - Distinguish Meissner/shielding response from fluctuation diamagnetism, magnetic ordering, trapped flux and substrate artifacts.
   - A magnetic anomaly alone does not establish zero-resistance transport.

3. **Phase stiffness / coherent response**
   - Where applicable, retain superfluid stiffness, kinetic inductance, phase-sensitive/Josephson response, or another explicitly defined coherence observable.
   - A BKT interpretation in 2D requires a stated model, fitting window, finite-size/noise treatment and competing-model comparison. Do not impose BKT assumptions where they do not apply.
   - Finite-frequency response is not DC equilibrium superfluid density without a justified conversion and uncertainty.

4. **Critical surface / field orientation**
   - Preserve (I_c(T,B,\theta,\epsilon)), electric-field criterion, voltage-tap length, strain, field-angle convention and transition method.
   - Report (H_{c2}), (H_{irr}), and critical-current surfaces as separate observables. Distinguish thermodynamic transitions, transport criteria and crossovers.

5. **Magnetic / symmetry-breaking**
   - Record the measured order parameter/proxy, probe coupling, symmetry assumptions, field history, and dependencies with other observations.
   - Parameter-space proximity or temporal correlation alone does not establish that magnetic order causes or enhances superconductivity. Require a preregistered competing-mechanism analysis and an intervention or held-out prediction for causal claims.

## 3. Anomalous-metal separation

An anomalous-metal state is a distinct finite-resistance regime. It must not be merged with a zero-resistance superconducting region because both occur nearby in gate-voltage, density or field space.

For each phase-map point preserve resistance/conductance and uncertainty, operational zero-resistance threshold, temperature/current, observation window, sweep history, device identity and calibration epoch. A saturating finite-resistance plateau is not a zero-resistance witness. A resistance threshold alone does not identify the microscopic nature of an anomalous metal.

## 4. Rhombohedral graphene profile

Preserve at minimum:
- layer number and stacking assignment, structural method and uncertainty;
- device identity, fabrication batch, contacts, encapsulation and substrate;
- top/bottom gate voltages, carrier-density sign convention and displacement-field sign/conversion calibration;
- top- and bottom-surface observables separately where available;
- field magnitude/orientation, temperature, sweep history, measurement current and excitation frequency;
- surface-sensitive capacitance/compressibility, magnetometry, transport and stiffness observations as separate records;
- analysis distinguishing single-surface from dual-surface carrier populations.

Do not assert independent phase coherence or tunnel coupling merely because superconducting regions are observed on two surfaces. For the December 2026 dual-surface result, the paper's proposed intersurface tunnelling interpretation remains an interpretation until independently tested.

### Data provenance

Keep these datasets separate:
- Kumar et al. (5 June 2026), DOI `10.1038/s41567-026-03277-5`, associated data DOI `10.5281/zenodo.19675446`.
- Guo et al. (8 December 2026), DOI `10.1038/s41567-026-03457-3`, associated data DOI `10.5281/zenodo.21251475`.

Before reanalysis, retrieve and verify the DOI record/archive, preserve terms, hash raw bytes, inventory files and record missing acquisition metadata. This profile has not downloaded or independently validated either archive.

Also keep distinct:
- Deng et al. (21 October 2026), DOI `10.1038/s41567-026-03443-9`, rhombohedral hexalayer graphene and ferroelectric orbital magnetism.
- *Anomalous metal and superconducting phases in rhombohedral graphene*, DOI `10.1038/s41586-026-11033-1`.

## 5. Evaluation design and anti-leakage

Random pixel-level train/test splits do not support device-generalization claims. Neighbouring gate points from one device share fabrication, contacts, disorder, calibration and sweep history.

Use nested holdouts:
- primary: entire devices;
- stronger: fabrication batches or measurement campaigns;
- external: different laboratory/publication, when data rights permit.

Freeze processing, labels, thresholds and boundary tolerances before evaluator labels are revealed. Report phase-region precision/recall and rare-region recall, boundary distance/interval coverage, superconducting-versus-anomalous-metal confusion, calibration/abstention, invariance to gate/field sign conventions, between-device/batch generalization, and compute/measurement/human cost.

Baselines: uniform grid, random/low-discrepancy, standard Bayesian active learning, and relevant autonomous-discovery/phase-mapping methods. Compare at matched solver/measurement budgets and blind device splits. Headline results from different devices, Hamiltonians or budgets are contextual, not a direct leaderboard.

## 6. Adversarial controls

Include:
- normal metal with steep but nonzero resistance decline;
- finite-resistance anomalous-metal plateau;
- fluctuation-diamagnetic normal state;
- magnetic ordering without superconductivity;
- superconducting transport with undetectable bulk shielding due to geometry/sensitivity;
- contact/substrate artifact;
- hysteretic sweep-history artifact;
- calibration-shifted boundary;
- one device duplicated across splits under aliases;
- gate-sign or field-angle inversion;
- missing noise-floor or tap metadata;
- finite-frequency stiffness incorrectly relabeled as DC equilibrium response.

The evaluator rejects or defers unsupported claims rather than forcing a phase label.

## 7. Claim language

A candidate superconducting region is not a confirmed discovery. A candidate mechanism is not causal proof. A literature extraction is not a replication. A synthetic fixture is only a software test. Novel-phase claims require expert review, appropriate independent witnesses, and replication or independent numerical verification appropriate to the claim.


## 5A. Stacking-yield and device reproducibility covariates

Campos et al., *Opportunities for enhancing rhombohedral stacking in exfoliated multilayer graphene* (Communications Materials, published 14 December 2026; DOI `10.1038/s43246-026-01456-8`) report Raman-mapped ABC coverage ranging from roughly 10–20% to averages around 40%, with local maxima up to 84%, depending on exfoliation and transfer conditions. They also report time-dependent evolution of stacking configurations over months.

For rhombohedral graphene superconductivity studies, record:
- full-flake Raman/TERS map, spatial resolution, reference spectra and segmentation thresholds;
- ABC, ABA, short-range ABC and unresolved area fractions with uncertainty;
- local stacking domain sizes, boundaries and spatial distribution in the active device region;
- exfoliation/transfer method, substrate, encapsulation, time since exfoliation and time since transfer;
- repeated stacking maps or stability checks when measurement campaigns span weeks/months.

Use the measured active-region stacking map as a device-level covariate and as a preregistered stratification variable. Do not infer that a larger ABC fraction necessarily increases superconducting (T_c), (J_c), phase stiffness or device yield; the cited study establishes stacking controllability, not superconductivity improvement. Device-level and fabrication-batch holdouts remain mandatory.

## 5B. Dataset identifier reconciliation

The Guo et al. Nature Physics paper's data-availability statement cites Zenodo DOI `10.5281/zenodo.21251475`. Aalto University's research portal lists a dataset with the same title and authors under DOI `10.5281/zenodo.21251474`. These identifiers conflict. This profile quarantines both identifiers pending authoritative Zenodo API/record verification and archive fingerprinting; neither is an approved ingestion source until reconciled.

The Okounkova et al. anomalous-metal/superconductivity paper explicitly links raw data to Zenodo DOI `10.5281/zenodo.21844495`. The Kumar et al. dual-surface-carrier paper links raw data to DOI `10.5281/zenodo.19675446`; the indexed Zenodo record lists 145.4 MB across figure-level ZIP archives. These remain not downloaded or independently revalidated by this profile.


## 5C. Updated source archive audit (16 December 2026)

- Kumar et al. (Nature Physics, 5 June 2026): the paper cites Zenodo 10.5281/zenodo.19675446; the matching Zenodo record is verified, CC-BY 4.0, with 11 ZIP files (145.4 MB) and file-level MD5 checksums. No archive has yet been downloaded or locally SHA-256 checked.
- Okounkova et al. (Nature, 23 September 2026): the paper and ORNL portal identify 10.5281/zenodo.21844495. OpenAlex separately indexes 10.5281/zenodo.21844494 with the same title/creator set. Keep the alternate ID quarantined until Zenodo record/version and archive checksums are compared.
- Guo et al. (Nature Physics, 8 December 2026): the paper cites 10.5281/zenodo.21251475; Aalto's portal lists a matching title/creator set under 10.5281/zenodo.21251474. The relation remains unresolved. Keep both quarantined.
- Campos et al. (Communications Materials, 14 December 2026): the article supports the stacking-yield covariate, but no public raw Raman/TERS mapping archive DOI has been verified.

See RHOMBOHEDRAL_GRAPHENE_BENCHMARK_V0_1.md and the machine-readable data manifests. Published summary statistics remain literature evidence; they are not substitute training rows for raw device maps.
