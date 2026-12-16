# Symtropy Water Exchange Oracle

This crate provides deterministic semantic checks for paired water-domain exchange receipts described by the v0.1 JSON Schema.

It must be run after Draft 2020-12 structural JSON Schema validation. The Rust oracle checks cross-field semantics: producer/consumer signs and closure, constituent closure and quantity-kind unit families, integrated volume versus mean flux and interval, producer/consumer temporal-support overlap, mass-density-volume consistency with tolerance propagation, boundary state, medium transitions, potable release references, evidence lineage, uncertainty availability, and duplicate exchange IDs within a submitted bundle.

## Run

Evaluate one receipt:

    cargo run --locked -p symtropy-water-exchange -- path/to/receipt.json

Or pass a JSON array of receipts on standard input to check bundle-local duplicate IDs:

    cat receipts.json | cargo run --locked -p symtropy-water-exchange

Exit codes: 0 = assessable for the declared evidence class, 1 = invalid, 2 = not assessable, 64 = invocation or JSON input error.

## Claim ceiling

An assessable result means only that the record's declared numerical exchanges close within its declared tolerances and that the semantic checks in this crate are satisfied. It does not establish that a model flux is physically accurate, an observation is authentic or independent, a quality release is legitimate, a water right is lawful, or an intervention is safe or authorized.

Bundle-local duplicate detection is not persistent replay protection. A durable evidence store must enforce uniqueness across the full receipt history.
