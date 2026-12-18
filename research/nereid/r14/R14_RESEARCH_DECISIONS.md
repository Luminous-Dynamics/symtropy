# R1.4 research decisions and SOTA comparison

## What changed after the 16–18 Dec 2026 evidence scan

1. Wind propulsion has moved beyond isolated demonstrations: a 2026 review inventories 96 equipped ships by end-2025, 90 still in service. This validates wind-assist as a real comparison class, not a speculative novelty.
2. The 16 Dec 2026 industry discussion highlights the measurement problem: thrust sensors / fibre-optic strain, LiDAR, on-off testing, counterfactual voyages, wind potential and operational confounders. NEREID therefore adopts realised-performance accounting as a first-class benchmark.
3. A 2026 rotor-sail study reports an approximately 22.6% lift-to-drag improvement for a tested 26-degree endplate geometry within that study's configuration. This is a testable geometry hypothesis, not a universal optimum or an NEREID prediction.
4. A 2026 study on rotor-sail stability reports that selected criteria and operating assumptions materially change permissible operating wind speeds. NEREID must preserve criteria provenance and not encode one universal operational wind limit.
5. ITTC seakeeping CFD guidance emphasises problem-specific verification and validation, including wave quality, transient control and output-specific validation. R1.4 must not collapse all outputs into one solver pass.

## Proposed advantage over SOTA

Do not claim superior rotor aerodynamics or CFD. Compete on:
- net realised voyage-energy accounting;
- matched-service and matched-envelope comparison;
- explicit counterfactual and confounder control;
- uncertainty and calibration provenance;
- automatic invalidation after geometry / configuration changes;
- coupled energy, mass/CG, stability, manoeuvring, maintainability and mission service;
- sealed holdouts and adversarial accounting tests.

## Next research experiments

- Reproduce endplate angle sweep using independently specified geometry and CFD / wind-tunnel reference; include Reynolds number, aspect ratio, tip/endplate geometry, spin ratio and uncertainty. Do not hard-code 26 degrees as global optimum.
- Build a multi-device interference experiment: spacing, relative spin, superstructure blockage, wake interaction, side-force balance and rudder penalty.
- Run a PV geometry study with plane-of-array irradiance, shading graph, bypass topology, module temperature, fouling and service access.
- Establish a paired-voyage realised-performance protocol with a preregistered counterfactual, on/off windows where safe, sensor calibration and independent holdout.
- Compare NSGA-II, MOEA/D, multi-fidelity Bayesian optimisation and naval-architect DOE under equal solver budgets; report hypervolume, epsilon, regret, feasible yield, uncertainty calibration and wall-clock.
- Create common-cause failure cases: shared met mast, shared GNSS/PTP clock, common power supply, calibration lineage and communication bus.

## Release boundary

R1.4 is an accounting and research harness. It is not a validated ship model, not a marine power prediction, not a class submission and not an operational controller.