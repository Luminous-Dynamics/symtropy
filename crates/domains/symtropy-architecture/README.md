# symtropy-architecture

First implementation slice for LITHOS-FORM-002.

## Included

- Typed artifact references and SHA-256 digest format checks.
- Eight architectural grammar operators with named input ports, required typed parameters and output kinds.
- Rule-application validation.
- Evidence records with PASS / FAIL / UNKNOWN / NOT_RUN states.
- Candidate qualification that fails closed on missing or unknown hard-constraint evidence.
- Candidate-scoped evidence binding: evidence must name the exact candidate artifact and a required claim.
- Connected provenance chains: transformation inputs must match registered source or preceding output artifacts; final output must match the candidate.
- Imported/architect-authored baseline support through explicit source-artifact identity.
- JSON Schema and a checked-in Great Archive fixture for the candidate record.
- Unit tests for valid/invalid rule applications, provenance-chain integrity, foreign/orphan evidence and fail-closed qualification.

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
