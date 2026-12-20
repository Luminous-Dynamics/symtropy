# symtropy-architecture

First implementation slice for LITHOS-FORM-002.

## Included

- Typed artifact references and SHA-256 digest format checks.
- Eight architectural grammar operators with named input ports, required typed parameters and output kinds.
- Rule-application validation.
- Evidence records with PASS / FAIL / UNKNOWN / NOT_RUN states.
- Candidate qualification that fails closed on missing or unknown hard-constraint evidence.
- Unit tests for valid/invalid operator applications and qualification behavior.

## Explicitly not included

- Solid/B-rep/mesh generation or geometric validity checking.
- Structural, fire, accessibility-code, energy, daylight, acoustic, cost or lifecycle solvers.
- IFC import/export, IDS validation, BCF exchange or material-passport persistence.
- Cultural review, professional authorization or legal certification.

The crate is a domain contract and qualification core. Geometry and analysis engines must be integrated through later adapters and independently validated.

## Initial local checks

Run:

\`\`\`sh
cargo test -p symtropy-architecture
cargo clippy -p symtropy-architecture --all-targets -- -D warnings
\`\`\`

No result from these commands is claimed by the research branch until they are run against the exact commit.
