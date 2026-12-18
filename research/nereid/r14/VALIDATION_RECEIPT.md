# NEREID R1.4 validation receipt

Status at authoring: files committed to an isolated research branch; remote exact-head workflow has not yet been observed for the final head.

## Authored checks
- AETHER ledger schema and fixture.
- Dependency-free validator for nonnegative ledgers, PV module-to-bus consistency, paired baseline/candidate identity, route-window identity, evidence digest/method/uncertainty and explicit net wind-propulsion accounting.
- Six unit/adversarial tests.
- CI workflow runs unit tests, explicit synthetic-fixture opt-in, and a negative control proving synthetic data is rejected by default.

## Not claimed
- No PV yield, wind thrust, net fuel saving, turbine benefit, voyage energy, stability, CFD, FEA, seakeeping, structural, class, flag, physical-test or sea-trial result.
- The synthetic fixture is not vessel evidence.
- A schema/ledger pass is not a physics validation.

## Exact-head policy
Record the final commit SHA and its workflow conclusion. A queued, skipped, stale-head or cancelled workflow is not a pass. Any change after a pass requires requalification at the new exact head.
