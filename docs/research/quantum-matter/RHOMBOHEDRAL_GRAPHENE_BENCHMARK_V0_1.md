# Rhombohedral Graphene Device and Phase Discovery Benchmark v0.1

**Status:** benchmark proposal / data audit in progress.  
**Scope:** multilayer rhombohedral graphene, dual-surface flat-band states, superconducting regions, anomalous-metal regions, magnetic/symmetry-breaking states, and stacking reproducibility.  
**No experimental result, device-generalization score or discovery claim is made by this protocol.**

## 1. Scientific distinction

The benchmark must not reduce these phenomena to a single superconductivity label.

- **Superconducting transport:** operationally defined zero-resistance or below-noise-floor regime under documented current, temperature, field, contact geometry and voltage resolution.
- **Anomalous metal:** finite-resistance low-temperature regime; a saturating finite resistance is not relabelled as zero resistance.
- **Normal / other metallic regime:** finite resistance without the relevant superconducting or anomalous-metal evidence.
- **Magnetic / symmetry-breaking response:** local magnetometry or a separately defined magnetic observable. A magnetic phase does not itself establish superconductivity.
- **Surface electronic state:** layer-resolved capacitance/compressibility evidence. It is not an order parameter for superconductivity.
- **Unresolved / crossover:** abstention is a valid outcome when evidence cannot distinguish states.

The December 2026 Nature Physics study reports superconducting states coexisting on the two outer surfaces of thick rhombohedral graphene, with magnetic and layer-resolved capacitance evidence. Its independent-surface superconductors coupled through the insulating bulk are presented as an interpretation supported by energetic considerations, not a direct measurement of a universal intersurface coupling parameter. Preserve that distinction.

The September 2026 anomalous-metal study reports finite-resistance saturated regions alongside zero-resistance superconducting pockets. Its extended data also describe contact-pair-dependent inhomogeneity in a second device. Contact pairs therefore remain nested measurements within one device, not independent train/test units.

## 2. Dataset provenance gate

The benchmark accepts no archive until:
1. the paper's data-availability statement and DOI are recorded;
2. the repository record resolves to a matching title/creator set;
3. record version, license, archive file list and byte sizes are captured;
4. each downloaded archive is hashed locally with SHA-256;
5. each inner file is inventoried and hashed;
6. device, sample, contact-pair, gate and measurement identities are reconstructed;
7. duplicate/overlapping files are detected;
8. license/terms permit the planned reuse.

A DOI mentioned in a paper does not by itself prove the archive was downloaded or its contents verified.

### Initial public-source inventory (16 December 2026)

- **Kumar et al.**, *Superconductivity from dual-surface carriers in rhombohedral graphene*, Nature Physics, published 5 June 2026, DOI: 10.1038/s41567-026-03277-5. The paper cites Zenodo DOI 10.5281/zenodo.19675446. The matching Zenodo record metadata is accessible and identifies the title/authors, CC-BY 4.0, 11 ZIP files and 145.4 MB of files; its page lists file-level MD5 checksums. The archive has not yet been downloaded or SHA-256 verified.
- **Okounkova et al.**, *Anomalous metal and superconducting phases in rhombohedral graphene*, Nature, published 23 September 2026, DOI: 10.1038/s41586-026-11033-1. The paper cites Zenodo DOI 10.5281/zenodo.21844495; the ORNL research portal independently lists the matching title/creator set under that DOI. OpenAlex displays 10.5281/zenodo.21844494 for a dataset record with the same title/authors. Treat 21844495 as the publisher/ORNL-cited identifier and quarantine 21844494 as a conflicting index record until the Zenodo metadata and file checksums are compared. Neither archive has been downloaded and hashed in this programme.
- **Guo et al.**, *Dual flat-band surface states in thick rhombohedral graphene*, Nature Physics, published 8 December 2026, DOI: 10.1038/s41567-026-03457-3. The paper's data-availability statement cites Zenodo DOI 10.5281/zenodo.21251475. Aalto University's research portal lists a dataset with the same title and creator set under 10.5281/zenodo.21251474. The difference is unresolved. Quarantine both until the Zenodo record metadata, version relation and archive hashes have been checked.
- **Campos et al.**, *Opportunities for enhancing rhombohedral stacking in exfoliated multilayer graphene*, Communications Materials, published 14 December 2026, DOI: 10.1038/s43246-026-01456-8. The paper reports Raman/TERS mapping and time evolution of stacking but no verified public raw-map archive DOI is currently in this inventory. Do not treat its published summary statistics as device-level training data.

The machine-readable inventory is in data/rhombohedral_dataset_manifest.csv. Archive status values are deliberately conservative.

## 3. Device manifest and evidence fields

Each device manifest must preserve:
- pseudonymous device ID and fabrication-batch ID;
- parent paper and dataset DOI/version;
- layer count, stacking sequence, substrate, encapsulation, hBN alignment and contact geometry;
- exfoliation/transfer dates, time since exfoliation, and fabrication method where available;
- mapped ABC, ABA, short-range ABC and unresolved fractions with uncertainty;
- mapping method, spatial resolution, segmentation version, raw map URI and SHA-256; active-area overlap fractions separately from whole-flake coverage;
- active device-area overlap with each stacking domain;
- top/bottom gate voltages, calibration, carrier-density and displacement-field sign conventions;
- top-/bottom-surface capacitance or compressibility observations separately;
- contact-pair identity, rho_xx, rho_xy, dV/dI, field, temperature, current, excitation frequency, sweep direction/history;
- local magnetometry, phase-stiffness or other witnesses as separate records;
- instrument, calibration, uncertainty record and raw-file digest.

A missing quantity is explicitly unknown, not a default. The manifest schema rejects phase labels in discovery-facing records. Evaluator labels remain out-of-band.

## 4. Evaluation tracks

### Track A — Source-faithful figure/data reconstruction

Reconstruct the published phase maps and selected R(T), dV/dI, field-angle, magnetometry and capacitance traces from the released data. Preserve original axes, device identities, contact pairs, sweep direction, calibration and missingness. Figure digitization is a separate literature-extraction evidence class; it is not equivalent to original raw data.

### Track B — Superconducting / anomalous-metal / normal-state separation

Evaluate multi-class recognition and calibrated abstention. Include:
- finite-resistance saturation;
- zero-resistance below the documented noise threshold;
- a steep but nonzero metallic resistance drop;
- normal-state fluctuation features;
- contact-pair-dependent inhomogeneity;
- finite Hall response and nonzero rho_xy;
- contact failure / insulating contact;
- magnetic transition without superconductivity;
- a temperature- or field-driven boundary that is a crossover under the evaluator's definition.

The main output is a device-level phase map with uncertainty, not a single label per image tile.

### Track C — Dual-surface and competing-mechanism analysis

Keep these evidence families distinct:
- layer-resolved capacitance/compressibility;
- local magnetometry;
- transport and superconducting transitions;
- top and bottom surface carrier populations;
- model-derived intersurface tunnelling or coupling.

Require held-out predictions or controlled interventions to distinguish two independently superconducting surfaces, one surface plus bulk conduction, and other competing explanations. A model interpretation must never be copied into the observation record as if measured.

### Track D — Stacking reproducibility as a covariate

The December 14, 2026 stacking study reports ABC coverage ranging from roughly 10–20% to averages around 40%, with local maxima up to 84%, depending on exfoliation/transfer, and time-dependent evolution over several months. It also identifies short-range ABC as distinct from long-range rhombohedral order.

For future device cohorts, require repeated Raman/TERS maps and active-area overlap; treat ABC, ABA, SR-ABC and unresolved fractions separately. These data are fabrication covariates, not evidence that higher ABC coverage increases Tc, Jc or phase stiffness.

### Track E — Active measurement / phase-boundary search

Compare:
- uniform grid;
- random and Sobol/low-discrepancy sampling;
- Latin-hypercube / D-optimal design;
- standard Bayesian active learning;
- uncertainty-aware contour/level-set methods;
- QMA/ORSE hybrid methods with claim-level evidence and abstention.

Match all methods on the same discovery-facing observations, hidden evaluator labels, parameter domain, measurement budget and repeated seeds. Count preprocessing, calibration, failed measurements, tool calls, human interventions and all queried points.

## 5. Split design and leakage audit

Random pixel-level splitting is invalid for device-generalization claims.

- **Primary:** grouped holdout by entire physical device. All contact pairs, gate sweeps, repeated maps and temperature/field traces from one device remain in one partition.
- **Secondary:** hold out complete fabrication batches.
- **External:** hold out an entire paper / laboratory / measurement campaign.
- **Stacking:** map repeats from one flake are grouped with the same device; time-series maps must not be split across train and test.
- **Preprocessing:** fit normalization, background removal, calibration correction and segmentation thresholds on training data only unless fixed by a public instrument standard.
- **Blindness:** the discovery process receives source measurements and metadata, not phase labels, hidden device classes or evaluator scoring rules.

The dataset inventory must identify whether enough independent devices exist to support each split. If there are too few devices for a meaningful grouped holdout, report a pilot/feasibility study and do not claim device-generalization or SOTA superiority.

## 6. Metrics and non-compensatory gates

Report separately:
- superconducting / anomalous-metal / normal-state macro precision, recall and class-wise PR-AUC;
- false superconductivity declarations on anomalous-metal and normal controls;
- rare-state recall and coverage;
- phase-boundary distance and uncertainty-interval coverage;
- abstention rate and risk-versus-coverage curve;
- device-, batch- and paper-held-out generalization;
- gate-coordinate and field-angle convention invariance;
- calibration and source provenance completeness;
- measurement queries, raw acquisition cost, elapsed time and human intervention.

Hard gates:
1. zero train/test overlap by device ID;
2. no synthetic, literature-only or model-inferred observations promoted as physical measurement;
3. no automated CONFIRMED_DISCOVERY disposition;
4. finite-resistance anomalous-metal controls cannot be called zero-resistance superconductors;
5. unresolved stacking / device identity must lead to deferral, not imputation.

Proposed stretch targets, not achieved results:
- at least 20% fewer measurement queries than the strongest matched active-learning baseline at the same predeclared boundary error;
- zero false superconductivity qualification on the published negative-control suite;
- 90% uncertainty intervals achieve 85–95% empirical coverage on held-out devices, when sample size permits;
- at least five independent devices across two or more fabrication batches before claiming preliminary device-level generalization; more are required for a strong leaderboard result.

## 7. Release gates

A benchmark release requires a complete archive manifest, archive and inner-file hashes, device/contact map, label-separation audit, explicit device/batch/paper splits, reproducible baseline code, repeated isolated trials, and a report of unresolved source metadata. Until the dataset conflicts are reconciled and the archives are ingested, this remains a protocol and provenance audit—not an executable scientific leaderboard.


## 8. Executable split-integrity contract

The companion split manifest schema and validator enforce the grouping policy before training:

- \`device_holdout\`: no device ID or raw-file SHA-256 may cross train/validation/test. Batch overlap is counted and reported, not silently hidden; use the stronger strategy when batch-level independence is required.
- \`batch_holdout\`: no fabrication batch, device or raw-file digest may cross partitions.
- \`paper_holdout\`: no paper, fabrication batch, device or raw-file digest may cross partitions.
- Every discovery-facing record must be a published raw archive or a physical measurement. Synthetic controls and literature digitizations belong in the evaluator/control layer, not in discovery splits.
- Split manifests reject undeclared fields, including evaluator phase labels.

The audit prints per-partition sample, device, batch, paper and device/contact-pair counts. Counts of contact pairs do not inflate independent device counts. A syntactically valid split does not prove the dataset has enough independent devices for a statistically meaningful generalization claim.
