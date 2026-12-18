# Symtropy Fusion Assurance

A small, dependency-free Rust research crate for auditable screening calculations.

## Scope

This crate provides:
- Explicit-boundary annual energy accounting for pulsed fusion concepts.
- Weighted scenario summaries including P05/P50/P95, positive-export probability, and lower-tail CVaR.
- A restricted two-channel beta-factor mission-reliability calculation without repair.
- Exact finite-state, one-experiment EVSI with posterior action recommendations.
- Golden tests for units, failed-attempt accounting, nonpositive export, probability boundaries, and invalid inputs.

It does **not** provide plasma physics, neutronics, radiation transport, tritium breeding, thermal-hydraulics, reactor safety analysis, component qualification, licensing evidence, or a complete LCOE model.

## Build and test

From the repository root:

~~~bash
cargo fmt --manifest-path research/fusion-assurance/Cargo.toml -- --check
cargo test --locked --manifest-path research/fusion-assurance/Cargo.toml
cargo clippy --locked --manifest-path research/fusion-assurance/Cargo.toml --all-targets -- -D warnings
~~~

The crate is deliberately an isolated Cargo workspace, so it does not modify the main Symtropy workspace member list or dependency graph.

## Energy boundary

The model reports successful-event target gain, expected target gain per attempted shot, gross fusion energy, gross electric generation, grid-delivered generation after export losses, driver electricity, target-factory electricity, other process electricity, online and offline auxiliary electricity, and net grid export.

All per-shot inputs and failed attempts are charged consistently. Negative net export is preserved. A cost-per-net-MWh quotient is withheld for zero or negative export.

Callers must explicitly include omitted loads. This is a screening ledger, not a claim that the model contains every load in a particular fusion concept.

## Reliability boundary

The beta-factor function is limited to two identical, non-repairable redundant channels. It is not a repairable availability model and must not be generalized to higher-order redundancy without an appropriate CCF method.

## Uncertainty boundary

The ensemble accepts weighted joint scenarios. Callers should preserve known dependencies by supplying joint scenarios; independently sampled inputs can produce physically incoherent uncertainty distributions.

## EVSI boundary

The EVSI model is exact for small finite-state decision problems with mutually exclusive states and normalized outcome likelihoods. It is not a continuous Bayesian inference engine or a sequential scheduling optimizer.

## Evidence discipline

A passing test establishes only that the implementation reproduces its declared synthetic mathematical cases. It does not validate a fusion device, establish commercial feasibility, or qualify a power plant.


## Public experimental-data track

The next validation target is the public Fusion Equilibrium Challenge 2026 dataset:
- Dataset registry: ../../docs/research/fusion/fec_2026_dataset_manifest.json
- Holdout and data-quality protocol: ../../docs/research/fusion/FUSION_PUBLIC_DATA_AND_HOLDOUT_PROTOCOL_V0_1.md
- Public benchmark gates: ../../docs/research/fusion/public_data_benchmarks.csv
- Adversarial data controls: ../../docs/research/fusion/public_data_negative_controls.csv

The challenge provides DIII-D training and public-test inputs plus a MAST zero-shot transfer set under CC BY 4.0. The full dataset is 98 GB. This PR only registers the dataset and freezes the protocol; it has **not** downloaded or ingested the corpus, reproduced the challenge scorer, or trained a model.

NIF raw archive access is not treated as unrestricted public data. Use the NIF user process and data-use limitations. Public MAST/LHD resources and the DOE Fusion Data Platform are documented in the protocol; use FDP/TokSearch/CMF where applicable instead of duplicating facility adapters.

## Independent checks

The Python oracle and public-dataset registry validator are dependency-free:

~~~bash
python research/fusion-assurance/validation/independent_oracle.py
python research/fusion-assurance/validation/validate_public_data_manifest.py
~~~

The Python oracle checks synthetic arithmetic independently of the Rust implementation. The manifest validator checks registry metadata, declared split counts, documented errata, published reference metrics, benchmark IDs and negative-control IDs. Neither script proves any physical model.


A second, narrower data track is registered for the MIT PSFC Open Density Limit Database:
- Registry: ../../docs/research/fusion/open_density_limit_dataset_manifest.json
- Discharge-level evaluation gates: ../../docs/research/fusion/precursor_benchmarks.csv
- Temporal/leakage controls: ../../docs/research/fusion/precursor_negative_controls.csv

This initial Alcator C-Mod release is a subset intended primarily for pedagogical use. The label is a density-limit precursor phase, not a confirmed disruption outcome. Evaluation must split by discharge and report warning lead time and false alarms per discharge-hour.


## Current industry and SOTA synthesis

See ../../docs/research/fusion/2026_STATE_OF_FIELD_AND_SOTA.md for:
- DOE roadmap and existing availability-centric metrics;
- NIF experimental data operations and access boundaries;
- DOE Fusion Data Platform / TokSearch / CMF prior art;
- Fusion Equilibrium Challenge 2026 leaderboard and benchmark strategy;
- C-Mod density-limit precursor and MAST/LHD extension tracks;
- staged promotion gates from dataset registration through plant/commercial claims.


## Pinned Fusion Equilibrium Challenge starter

The benchmark track now pins the upstream starter commit and six Git LFS sample objects:
- Exact starter + LFS manifest: ../../docs/research/fusion/fec_starter_kit_manifest.json
- Starter baseline audit and next model bets: ../../docs/research/fusion/FEC_STARTER_BASELINE_AUDIT_V0_1.md
- Checkout validator: validation/validate_fec_starter_checkout.py
- Reference workflow: .github/workflows/fusion-equilibrium-reference.yml

The starter-kit code is MIT licensed. The challenge dataset has its own CC BY 4.0 terms; the two licenses must not be conflated.

From a local checkout of the pinned starter, materialize Git LFS data, install the exact upstream lockfile and run:

~~~bash
uv sync --locked
python /path/to/symtropy/research/fusion-assurance/validation/validate_fec_starter_checkout.py --starter-dir . --require-lfs
python local_score.py --mode perfect --n-shots 2
python local_score.py --mode zeros --n-shots 2
~~~

The first command validates six real Parquet samples and invokes the upstream DIII-D Ip / MAST Thomson correction helpers. The perfect/zero controls exercise the official local DIII-D scorer. They do not evaluate a learned model or a MAST score.


## Physics-first vacuum-coil prior

The Rust module src/circular_coil.rs implements the standard axisymmetric thin circular-loop Green function for vacuum poloidal flux, using complete elliptic integrals evaluated with an arithmetic-geometric mean and a small-parameter expansion near the magnetic axis.

It supports signed current, turns and superposition on an [z][r] grid. Tests cover elliptic reference values, the analytic on-axis field limit, current/turn scaling, superposition, exact axis flux, filament singularity rejection and invalid geometry.

This is a vacuum coil prior only. It does not solve Grad-Shafranov, include plasma current/pressure, represent finite-cross-section coil packs, or establish FEC machine geometry. See:
- ../../docs/research/fusion/CIRCULAR_COIL_GREEN_FUNCTION_V0_1.md
- ../../docs/research/fusion/circular_coil_benchmarks.csv
- ../../docs/research/fusion/circular_coil_negative_controls.csv


## Finite-area coil geometry and explicit current conventions

The physics prior now includes a finite-area rectangular PF-coil integrator with tensor-product Gauss-Legendre quadrature and EFIT AF shear. Nonzero AF2 is rejected until its geometry transform is independently validated.

The current adapter requires an explicit convention for each current input and, for total kA-turn inputs, per-element branch weights keyed by coil_name. We do not infer equal current splits from conductor counts. This matters for MAST P2 inner/outer parallel-fed branches. FEC's plain-kA solenoid, ECOILA and TF/EFPS channels remain excluded pending an independently qualified winding/current model.

- Geometry and unit contract: ../../docs/research/fusion/RECTANGULAR_COIL_GEOMETRY_AND_CURRENT_CONVENTIONS_V0_1.md
- Finite-area benchmark gates: ../../docs/research/fusion/rectangular_coil_benchmarks.csv
- Geometry/current negative controls: ../../docs/research/fusion/rectangular_coil_negative_controls.csv


## Geometry-only vacuum response basis

The new src/vacuum_basis.rs module separates static machine geometry from the time-varying current history:

1. Build one Green-function response map per coil/conductor at 1 A-turn.
2. Keep the basis with a stable [coil][z][r] layout.
3. For each EFIT timestamp, apply the current vector using multiply-add superposition.
4. Reuse the same basis for every frame in a shot and every shot with identical geometry.

This avoids recomputing complete elliptic integrals at every timestamp. The basis exposes coil count, grid shape and response payload memory so a machine adapter can report its computational cost.

The current geometry adapter deliberately requires explicit per-coil ampere-turn distribution weights. FEC total kA-turn signals are converted to A-turn and distributed with weights summing to one across elements sharing the input column. It does not assume that parallel-fed branches share current equally. Plain-kA channels with unresolved winding/current conventions stay excluded until calibrated independently.

The official FEC data dictionary states that DIII-D provides 19 lumped rectangles (18 F-coils plus ECOILA) while MAST supplies 812 individual conductor elements. DIII-D F-coil currents and MAST P-coil currents are already kA-turn; do not multiply their turn counts again. DIII-D ECOILA and MAST solenoid are plain kA with additional unresolved effective-turn/current-share conventions; MAST TF/EFPS and DIII-D bcoil are toroidal or other fields, not poloidal-plane coil rows.

Reference:
- docs/research/fusion/FEC_STARTER_BASELINE_AUDIT_V0_1.md
- docs/research/fusion/fec_starter_kit_manifest.json
- docs/research/fusion/CIRCULAR_COIL_GREEN_FUNCTION_V0_1.md


## Independent Grad-Shafranov residual diagnostic

The new src/grad_shafranov.rs module evaluates the SI Grad-Shafranov differential operator on an EFIT-convention psi=R*A_phi (Wb/rad) map with caller-supplied pprime and FFprime source maps. It reports RMS, mean-absolute, maximum and normalized residual over the centered-stencil interior.

Manufactured-solution tests cover a harmonic solution, a nonzero source with known sign, a reversed-sign negative control, nonuniform-grid rejection, shape mismatch and non-finite profiles.

This is an independent physics-consistency diagnostic only. It does not solve Grad-Shafranov, infer pprime/FFprime, prove stability, or establish machine validity. Source-profile provenance must be independent of held-out EFIT labels before the residual can be described as validation.

See:
- ../../docs/research/fusion/GRAD_SHAFRANOV_RESIDUAL_DIAGNOSTICS_V0_1.md
- ../../docs/research/fusion/grad_shafranov_benchmarks.csv
- ../../docs/research/fusion/grad_shafranov_negative_controls.csv
