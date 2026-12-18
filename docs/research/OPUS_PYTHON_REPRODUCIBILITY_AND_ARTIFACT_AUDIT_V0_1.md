# OPUS Python reproduction and artifact provenance audit v0.1

**Audit date:** 2026-12-16  
**Related work:** #8116 (child of #1759); draft PR #8117  
**Scope:** public-source inspection and static output-shape audit.  
**Execution claim:** no OPUS or MOCAT-pySSEM simulation has been executed in this environment.

## Executive assessment

The public Python fork `blueriver212/OPUS` is a useful first reproduction target: it is MIT-licensed, contains the OPUS source, a Python MOCAT dependency, policy configuration files, and precomputed scenario output artifacts. It is not yet a self-contained reproducibility package for the published PMD-bond results.

Three issues must be resolved before describing its checked-in `ESDC_run` outputs as independently reproducible:

1. The repository README says `python OPUS/main.py` runs simulations, but the checked-in `OPUS/main.py` has the actual scenario execution loop commented out in its `__main__` block. The current entrypoint configures a model and calls plotting against a named `Results/extensive_new` directory. This is a mismatch between instructions and the checked-in entrypoint.
2. The precomputed `ESDC_run` JSON files contain 30 time records and arrays of 30 shell values per record. The configuration files currently checked into `OPUS/configuration/` use shell counts of 2, 8, 10, 15, 20, 25 or 40; none declares 30 shells. The default `multi_single_species.json` is 20 years and 20 shells. The checked-in configuration set therefore does not identify the exact configuration that generated those `ESDC_run` artifacts.
3. The precomputed outputs are not accompanied by a per-run manifest tying each output to an exact source commit, dependency lock, configuration digest, initial-population/catalogue digest, data license, seed/solver configuration, and execution receipt. The Git blob ID identifies the current stored file bytes, but it does not identify the run that produced those bytes.

These are provenance and replayability gaps in this particular GitHub snapshot, not evidence that the published Nature Communications work is invalid or that the Zenodo archive is unavailable. The PMD-bond paper states code and data are archived at Zenodo DOI `10.5281/zenodo.20506352`; that archive must be treated as the authoritative reproduction target until exact file/version equivalence is established.

## 1. Source snapshot and licensing

Repository: https://github.com/blueriver212/OPUS  
Default branch commit inspected: `c0363006e6fb3c013bae383f82a912b291e1d070`  
Commit date: 2026-05-23T08:57:44Z  
License file: MIT  
Repository README identifies this as a Python fork of the original MATLAB OPUS.

The repository README describes:
- Python 3.9+;
- minimum 8 GB RAM, 16 GB recommended for larger cases;
- Python OPUS source under `OPUS/`;
- `pyssem==0.1.dev294`;
- NumPy, pandas, SciPy, SymPy, joblib and plotting dependencies;
- `python OPUS/main.py` as the execution command;
- 20-year examples and policy scenarios for bonds and taxes.

The checked-in `requirements.txt` constrains `pyssem` to `0.1.dev294`, but most other numerical dependencies are minimum-version constraints rather than a complete lock. The Dockerfile uses Python 3.10-slim but does not, on its own, provide a complete artifact-level run receipt.

## 2. Entrypoint discrepancy

The README instructs the user to execute `python OPUS/main.py` and says it will:
- create bond scenario CSVs;
- run the scenarios in parallel using `ProcessPoolExecutor`;
- write results below `Results/<simulation_name>/<scenario_name>/`.

Static inspection of `OPUS/main.py` at the inspected repository commit shows:
- the loops that call `process_scenario` are commented out in the `__main__` block;
- the current block sets `simulation_name = "extensive_new"`;
- it configures MOCAT with `multi_single_species.json`;
- it eventually constructs a model and invokes `PlotHandler(..., comparison=True)`.

Therefore the documented command is not sufficient evidence that this exact snapshot will generate the referenced runs. A reproduction harness should call an explicit scenario-run function, or the repository should restore/document the actual execution path and pin its inputs. Do not fix this discrepancy by merely plotting the precomputed outputs and calling that a simulation.

Static source locations:
- `OPUS/main.py`, around the `if __name__ == "__main__":` block near lines 430–520.
- `OPUS/utils/PostProcessing.py` writes results under `Results/<simulation_name>/<scenario_name>/`.
- `OPUS/utils/MocatParameters.py` configures MOCAT-pySSEM and species parameters.

## 3. Output artifact shape versus checked-in configurations

Inspected output examples under `ESDC_run/`:

| Artifact | Git blob ID | Observed shape |
|---|---|---|
| `ESDC_run/Baseline/other_results_Baseline.json` | `59735d2278a112b99f8d44579ec9a10c49b9a6f4` | 30 time keys; 30 shell entries per metric |
| `ESDC_run/Baseline/species_data_Baseline.json` | `e28fd3bdded810b413b02f4839719cfa6962705d` | 7 species; 30 time records; 30 shell values per record |
| `ESDC_run/Baseline/econ_params_Baseline.json` | `d88bf74f61fc34cd7219e8a5338ccb69a131028f` | Per-shell economic arrays of length 30 |
| `ESDC_run/bond_200k_25yr/other_results_bond_200k_25yr.json` | `276b5c0ea2015c2f7b3fe7222ca11cfeb9617238` | 30 time keys; 30 shell entries per metric |
| `ESDC_run/bond_200k_25yr/species_data_bond_200k_25yr.json` | `b3eaa699a3306467777f6a84d3c027b8d88d4689` | 7 species; 30 time records; 30 shell values per record |
| `ESDC_run/bond_200k_25yr/econ_params_bond_200k_25yr.json` | `a77964a08b253e22e12771e1146a2c1e1f114718` | Per-shell economic arrays of length 30 |
| `ESDC_run/bond_500k_25yr/other_results_bond_500k_25yr.json` | `a236b5a3cf0a31751b2af4842fee8cc977f6fc6b` | 30 time keys; 30 shell entries per metric |
| `ESDC_run/bond_800k_25yr/other_results_bond_800k_25yr.json` | `21f76fdd0069086ef54f7337c438cbe044ab35ac` | 30 time keys; 30 shell entries per metric |

The currently checked-in JSON configurations under `OPUS/configuration/` declare the following shell counts and simulation durations:
- `OPUS_comparison.json`: 40 shells, 20 years;
- `bonded_species.json` and `bonded_species_new.json`: 15 shells, 2 years;
- `grid_search_output.json`: 2 shells, 10 years;
- `multi_single_species.json` and `multi_single_species_joey.json`: 20 shells, 20 years;
- `multi_species.json`: 8 shells, 5 years;
- `single_species.json`: 10 shells, 10 years;
- `three_species.json`: 25 shells, 3 years.

No checked-in configuration declares 30 shells. The output array shape therefore cannot be reconciled to a currently checked-in configuration without an omitted/historical configuration or a separate output-generation process. The 30 output time indices also exceed the 20-year duration of the default example. This is an observed metadata mismatch; it is not safe to infer the missing configuration.



## 4. Candidate substitution-parameter defect in this GitHub snapshot

Static inspection found a likely parameter-name mismatch affecting the species-competition/substitution term:

- `OPUS/utils/EconParameters.py` assigns `self.substiution_rate = params.get("substitution_rate", 1.0)` (the attribute name is misspelled).
- `OPUS/utils/MultiSpeciesOpenAccessSolver.py` later reads `getattr(opus_species.econ_params, 'substitution_rate', 0)` (correctly spelled, defaulting to zero).
- The checked-in `OPUS/configuration/bonded_species.json` and `bonded_species_new.json` use the misspelled key `"substituion_rate"` in their example competition configurations.
- Repository-wide GitHub code search at the inspected commit found these two source occurrences and no compatibility alias or setter for `substitution_rate`.

A minimal Python reproduction of the two attribute operations gives: configured `substiution_rate=0.7`; stored attribute `substiution_rate`; solver lookup `getattr(..., "substitution_rate", 0)` returns `0`. This reproduces Python attribute semantics, not the OPUS simulation.

**Interpretation:** in the inspected GitHub snapshot, the competitor populations are summed but multiplied by `gamma=0` under this code path, so the configured substitution-rate parameter appears ineffective. This is a candidate static defect in this repository snapshot. It is not established that the published Zenodo archive or the code version used for the paper contains the same mismatch. The archived paper reports substitution sensitivity, and its code/data archive must be checked before making any claim about the published results.

A reproduction harness must include a parameter-effectiveness test: vary the configured substitution rate from 0 to a non-zero value while holding all other inputs constant, and verify that the modeled effective market supply or equilibrium changes in the expected direction. If it does not, stop the reproduction and record the defect; do not silently patch the code and call the result a reproduction. A corrected fork can be a separate sensitivity experiment with a patch digest and explicit divergence from the archived publication code.

Source artifacts are separately recorded in `docs/research/fixtures/opus-econ-parameters-substitution-source-reference-v0.1.json` and `docs/research/fixtures/opus-open-access-substitution-lookup-source-reference-v0.1.json`. They are source references, not execution receipts.

## 5. Precomputed numerical summaries: do not over-interpret

The `other_results_*.json` artifacts expose fields named `umpy`, `launch_rate`, `collision_probability_all_species`, `ror` and `excess_returns`. A static parser can read and summarize those arrays, but the checked-in result snapshot does not by itself establish:
- the exact physical meaning/units of every array and index;
- whether an outer key is a simulation year or another solver index;
- the complete simulation configuration used;
- the data snapshot and initial population;
- uncertainty or Monte Carlo seed semantics;
- source/build/environment identity at the time of execution.

Consequently, sums or arithmetic means over these vectors must not be represented as calibrated total UMPY, aggregate collision probability, welfare, or physical environmental outcomes without a metric-definition and configuration audit. No cross-scenario policy ranking is asserted in this document.

## 6. Runtime and dependency state in this work environment

Observed local tool availability at audit time:
- Python 3.13.5: present;
- NumPy, pandas, SciPy, SymPy, Matplotlib, joblib: present;
- `pyssem`: absent;
- `loky`: absent;
- Cargo/rustc, MATLAB and Octave: absent.

The OPUS README documents Python >=3.9 and Docker Python 3.10-slim. The pinned `pyssem==0.1.dev294` dependency is the likely next installation target, but installation and compatibility have not been tested here. Do not infer Python 3.13 support from the README's lower bound; its tested environment may be Python 3.10.

## 7. MOCAT-pySSEM dependency audit

Public repository: https://github.com/ARCLab-MIT/pyssem  
Inspected main commit: `21763efaafcd191942e2ae84db9ec86ae3b392e6`  
Commit date: 2026-06-12T17:47:08Z  
License: MIT.

The current repository describes an aggregate species/altitude-shell source–sink model. It is suitable for long-horizon population evolution and policy sensitivity in its declared domain, but not individual-object conjunction geometry or CDM/Pc computations. The OPUS environment pins the package version `0.1.dev294`; the current repository main commit must not be assumed identical to that installed package version. Compare package metadata and source before reproducing an OPUS figure.

## 8. Correct reproduction sequence

1. Retrieve the paper's Zenodo archive (DOI `10.5281/zenodo.20506352`) and record the actual archive, file hashes, licenses, source revision, and configuration files. No archive bytes were downloaded in this audit.
2. Compare the archived source with `blueriver212/OPUS` commit `c0363006e6fb3c013bae383f82a912b291e1d070`. Do not assume equivalence.
3. Pin a tested Python version and all runtime dependencies, including the exact `pyssem` artifact. The current repo only lower-bounds most dependencies.
4. Identify the exact configuration and initial-population data for one published baseline and one PMD policy case.
5. Restore or document an explicit execution entrypoint. Verify that a fresh run creates the output files rather than simply loading/plotting checked-in output.
6. Execute the smallest reference case, capture stdout/stderr and all output digests, and compare with published reference output under declared tolerances.
7. Only then add operator heterogeneity, financing, insurance, stochastic disposal failures, servicing uptake and adaptive information policies. Maintain matched exogenous conditions and separate model-form uncertainty.

## 9. Status and claim ceiling

This audit is based on public GitHub source inspection and static JSON shape inspection. It is **not** an OPUS reproduction, MOCAT-pySSEM execution, validation of the published paper, or verification of the physical correctness of precomputed outputs.

The `ESDC_run` files can be ingested as third-party result artifacts for format testing, but they cannot be admitted as independently reproduced physical-model runs until their exact configuration, input data, source/package, execution environment and receipts are bound.

References:
- OPUS Python fork: https://github.com/blueriver212/OPUS
- OPUS inspected source snapshot: https://github.com/blueriver212/OPUS/tree/c0363006e6fb3c013bae383f82a912b291e1d070
- MOCAT-pySSEM: https://github.com/ARCLab-MIT/pyssem
- PMD bond paper and stated code/data archive: https://doi.org/10.1038/s41467-026-77660-4 ; Zenodo DOI 10.5281/zenodo.20506352
