# OCF → Agulhas Observation Cohort mapping v0.1

**Status:** proposed cross-repository mapping  
**Owners:** Mycelix-DeSci (per-observation evidence), Symtropy Oceans (cohort/evaluation), Sol Atlas (read-only spatial projection)  
**Compatibility:** no Mycelix canonical event codec or Symtropy cohort schema changes  
**Data status:** synthetic examples only; no real Agulhas dataset has been ingested by this mapping

## 1. Three records, three different questions

Do not collapse these records into one universal "trusted observation" object.

1. **OCF Ocean Observation Manifest (Mycelix):** What exactly was observed or derived? By which procedure, sensor/platform, support, units, QC scheme, uncertainty, source artifact and processing chain? Who owns/operators the contributing platform, and which evidence artifact contains the record?
2. **Agulhas Observation Cohort (Symtropy):** Is this record eligible for this particular evaluation? What is its evidence class, assimilation/training ancestry, known shared dependencies, observation operator, split/group assignment and independence rationale?
3. **Sol Atlas projection:** How may an already-authorized and validated public observation be represented spatially and temporally without losing source, uncertainty, QC, support or rights metadata?

A valid Mycelix signature proves an authorized actor signed the attached artifact under the applicable Mycelix rules. It does **not** prove that a measurement is accurate, independent of a model, correctly calibrated, representative, or eligible for a blind holdout.

## 2. Field mapping

| OCF manifest v1 | Agulhas cohort v0.1 | Mapping rule |
|---|---|---|
| `manifest_id`, Mycelix EvidenceArtifact content hash | cohort record's stable `record_id` / source reference | Keep the OCF manifest artifact digest and original source-file digest distinct. Cohort ID should remain stable and bind both references. |
| `observation.procedure.kind` | `evidence_class` | `in_situ_sensor`, `remote_sensor`, `laboratory_analysis`, `human_observation` can support `direct_observation` only when the source is a direct measurement. `derived_product` maps to `derived_observation`; `model_output` must be classified as model analysis, reanalysis or forecast from source lineage, not procedure label alone. |
| `observation.observed_property`, `result`, units, `vertical_coordinate` | `variable` | Preserve source variable, CF standard name, quantity kind, original unit and vertical-coordinate basis. A pressure coordinate is not a depth coordinate. |
| `observation.phenomenon_time`, result time | `coverage.time_start/time_end` | Preserve phenomenon time separately from result time and retrieval/ingestion time. Do not use retrieval time as observation time. |
| `feature_of_interest.geometry` | `region` and record coverage | Preserve native CRS/axis order and actual point/track/swath/grid-cell support. Region bounding box is not a substitute for record-level coverage. |
| `measurement_support.horizontal/temporal/vertical` | `coverage.spatial_support`, temporal bounds, `coverage.vertical_support`, `observation_operator` | Map support dimensions explicitly. Nominal grid spacing is not automatically measurement footprint or effective resolution. |
| `platform.id`, owner/operator and `sensor.id` | `platform.platform_id`, `deployment_id`, `trajectory_id`, instrument identity | Preserve stable platform/deployment/trajectory grouping. Mycelix organization ownership is useful provenance but not a model-independence test. |
| `sensor.calibration` | cohort quality and evidence/uncertainty notes | Calibration status and certificate references remain distinct from QC flags. Unknown calibration must stay unknown. |
| `quality.source_flag` | `quality.qc_scheme`, `qc_level`, `flag_values`, `flags_state` | Preserve the scheme and native flag meaning. Never map flags by integer across Argo, IODE and QARTOD. OCF diagnostics are additive and must not rewrite the source flag. |
| `quality.diagnostics` | cohort quality metadata / preprocessing | Each diagnostic requires policy ID/version and test outcome. It is not an official QARTOD pass unless the exact community test specification and implementation are qualified. |
| `uncertainty.measurement` | `uncertainty.representation/value_field/units` | Map only when a numeric, documented uncertainty is available. Unknown must not become zero. |
| `uncertainty.representativeness` | `uncertainty.representativeness_error` | Keep separate from instrument uncertainty; include the observation operator and method. |
| `provenance.source_dataset/source_file/source_record_id` | `source.provider/product/uri/version/digest`, `lineage.ancestors` | Preserve original file SHA-256 and GDAC/catalogue snapshot; include product edition/revision and source parentage. |
| `provenance.processing.steps` | `derivation`, source preprocessing and lineage | For derived values, the cohort must include method, equations/reference, parameters, assumptions, sensitivity cases and model/data ancestry. OCF processing labels alone do not prove a method is scientifically complete. |
| `provenance.source_selection` | source variable/QC/lineage | For Argo core use the profile DATA_MODE; for BGC use parameter-specific PARAMETER_DATA_MODE. Preserve selected value, QC and error variables. |
| no equivalent field | `lineage.assimilation_status`, `training_overlap`, `independence_classification`, `known_shared_dependencies` | Cohort-level evaluation decision. Must be established by model/product ancestry research. Never infer from Mycelix signature, organization reputation, source network or OCF manifest validity. |
| no equivalent field | `split.partition`, `group_ids`, cohort `split_policy` | Cohort owner assigns after platform/deployment/trajectory/event/time/space/source-product leakage checks. Unknown lineage must be excluded or isolated per predeclared policy. |
| `access.classification/license/access_policy_uri` | source licence and redistribution permissions | Cohort retrieval and redistribution must separately honor both source terms and Mycelix access policy. Public metadata does not imply public source bytes. |

## 3. Independence and split authority

The Symtropy cohort is the sole owner of evaluation split and independence classification.

- Mycelix proves artifact identity, signature, actor/org authority and event/evidence history within its trust model.
- The source provider and scientific curation establish measurement provenance and processing history.
- Symtropy cohort curators classify assimilation overlap, training/tuning ancestry, shared dependencies, grouping and blind-holdout eligibility.
- Sol Atlas displays the classification as a source-bound reference; it cannot upgrade the class.

Recommended conservative mappings:

| Condition | Cohort disposition |
|---|---|
| Mycelix signature valid, but product assimilation ancestry unknown | `unknown_lineage`; not blind independent |
| Argo profile candidate with delayed-mode QC but no model assimilation audit | potentially a direct observation, independence remains unknown |
| Operational forecast or analysis with known Argo assimilation | `operational_assimilated_diagnostic` |
| Reanalysis with observation assimilation overlap | `reanalysis_reference` |
| eSQG vertical velocity derived from SWOT SSH | `derived_not_independent` relative to the source/parent dependence; retain method and parameter sensitivity |
| Synthetic fixture | `synthetic_only` |
| Training/assimilation overlap demonstrably absent and all other ancestry reviewed | `blind_independent_candidate`, subject to split grouping and independent review |

Do not equate "not known to be assimilated" with "known not assimilated". Absence of evidence is not evidence of independence.

## 4. Required lineage rules for the Agulhas cohort

1. Group Argo and glider records by float/platform, deployment, trajectory, event and time as applicable before splitting.
2. Keep real-time, adjusted and delayed-mode QC states distinguishable.
3. For a product with model assimilation, record which source networks, profile cycles, satellite products or derived products may contribute.
4. Record product edition, run/initialization time, forcing and assimilation configuration when published.
5. Treat GLORYS/Copernicus and HYCOM/NCODA analyses as model/data-assimilation products, not independent ocean truth when their source observations overlap the test cohort.
6. Separate direct SWOT SSH from derived eSQG subsurface vertical velocity and from model-generated reference fields.
7. Make missing lineage, missing licensing or unavailable source files explicit. Do not substitute a paper's headline metric for a matched evaluation.

## 5. Sol Atlas projection constraints

The Sol Atlas OCF adapter is a read-only projection of one public OCF manifest. Before projection, upstream services must validate the OCF schema and cross-field rules, authorize source/artifact retrieval through Mycelix and verify the exact evidence artifact digest.

The map may show:
- observation position or geometry, time support and variable;
- native QC scheme/flag and OCF diagnostic summary;
- measurement and representativeness uncertainty states;
- platform, sensor and owner/operator references, subject to access policy;
- source network, dataset/file digest and cohort independence classification as a linked reference.

The map must not:
- convert pressure to depth without a separately evidenced, versioned conversion;
- display controlled/embargoed/restricted coordinates in a public layer;
- render a reanalysis or synthetic fixture as a direct observation;
- imply navigation clearance, safety, vessel capability or regulatory approval;
- infer that an observation is independent because it is signed, public or visually mapped.

## 6. Standards alignment and boundaries

- Argo GDAC remains the source format and data-management authority for Argo profiles.
- OceanGliders OG1.0 remains the glider mission-level NetCDF/CF/ACDD and IODE-QC convention.
- OGC SensorThings 2.0 is an exchange API and observation semantic framework; this OCF sidecar is not a claim of full SensorThings API conformance.
- Symtropy's finite-volume/mimetic kernel is a numerical operator reference, not a fully qualified global ocean circulation model.
- Use established ocean circulation models (for example MOM6, NEMO, MITgcm or HYCOM) as appropriately documented nature-run, analysis or forecast systems. Match forcing, grid, precision, physics, observation operators and assimilation ancestry before comparing skill.

## 7. Acceptance tests for this crosswalk

- 100% of OCF observation manifests mapped to one stable cohort source-record reference and exact manifest/source digest.
- 100% preservation of native QC scheme/value/meaning and support/units.
- Zero blind-holdout promotions based solely on signature, organization identity or successful schema validation.
- Zero pressure/depth/height semantic substitutions without explicit transformation evidence.
- 100% of model/reanalysis/derived records retain evidence class, source ancestry and assimilation/training-overlap state, including explicit unknowns.
- Group-leakage tests ensure platform/deployment/trajectory/event/source-product groups cannot cross forbidden splits.
- Historical cohort reconstruction is deterministic from pinned OCF artifacts, source versions, split policy and curator decision records.
- Any unavailable file, missing license, unknown uncertainty, unresolved metadata contradiction or unknown ancestry is reported in cohort attrition and not silently dropped.

## 8. Related implementation

- Mycelix OCF profile: https://github.com/Luminous-Dynamics/mycelix/pull/7075
- Sol Atlas typed read-only projection: https://github.com/Luminous-Dynamics/sol-atlas-leptos/pull/1041
- Symtropy Agulhas cohort protocol/schema: this branch's `AGULHAS_COHORT_PROTOCOL_V0_1.md` and `AGULHAS_COHORT_SCHEMA_V0_1.json`
- Symtropy conservative finite-volume/mimetic reference core: https://github.com/Luminous-Dynamics/symtropy/pull/8047
- Symtropy 2-D mimetic/C-grid research obligations: https://github.com/Luminous-Dynamics/symtropy/issues/8048
- Symtropy conservative cross-domain exchange contract: https://github.com/Luminous-Dynamics/symtropy/issues/8065

## 9. Non-claims

This crosswalk does not create an observation dataset, prove source independence, verify source licensing, qualify a model, implement a live SensorThings service, establish S-100 product conformance, or demonstrate improved Agulhas forecast skill. Those require source acquisition, curator review, model-run lineage, matched OSE/OSSE experiments and independent validation.
