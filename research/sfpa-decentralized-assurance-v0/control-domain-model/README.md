# FAS-DEC-01 control-domain model

A dependency-free Rust model for measuring common-mode compromise and outage in
a four-validator Symtropy FAS committee.

## Status

**Research model only — source and tests are authored but not test-verified.**

This model separates:
- **safety-assumption exposure:** how many validator identities can be
  compromised through shared operators, key custody, or build dependencies;
- **quorum availability:** how many validators remain reachable, and whether
  required consensus communication services remain available;
- **epoch-transition availability:** whether a new membership/authority epoch
  can be established when identity/membership dependencies are unavailable;
- **evidence availability:** whether independent replay/audit evidence can be
  retrieved when evidence-storage dependencies fail.

It does not infer real beneficial ownership, prove that two organizations are
independent, discover hidden dependencies, model cryptographic attacks, or
provide a complete network partition simulator. Domain relationships are
explicit fixture inputs. Unknown real-world relationships must not be silently
treated as independent.

## Run

```sh
cargo test --offline
cargo fmt -- --check
```

No third-party dependencies are required. This crate has its own Cargo workspace
and is outside the production Symtropy workspace.

## Four-validator fixture

The baseline profile is n=4, f=1, q=3. It includes:
- four operator domains;
- one common build pipeline used by all four validators;
- independent key-custody domains;
- one cloud provider shared by two validators, with other validators hosted
  separately;
- separate finality, membership/epoch, and evidence service dependencies.

The model demonstrates why:
- compromising one operator only compromises its associated validator;
- compromising the common build domain can compromise every validator binary;
- losing a cloud provider shared by two validators can remove enough validators
  to prevent a 3-of-4 quorum;
- losing a required relay path can block finality even while validators remain
  powered on;
- losing an evidence store does not by itself rewrite or prevent a certified
  state transition;
- losing a membership issuer may block a future epoch transition without
  invalidating finality under a membership snapshot already established.

These are modeled consequences of the declared dependency graph, not claims
about any actual deployment.

## Cut-set semantics

A cut set is a smallest set of modeled control domains whose compromise or
failure reaches a specified target. The enumerator checks subsets in increasing
cardinality and returns inclusion-minimal sets. Exhaustive enumeration is
limited to at most 20 domains to keep the model bounded.

Targets:
- exceeding the Byzantine fault budget;
- losing validator quorum;
- disabling a required finality service;
- disabling a required epoch-transition service;
- disabling required evidence retrieval.

Safety and availability remain separate; no weighted "decentralization score"
can compensate for exceeding the modeled fault budget.

## Limits and next work

This model does not establish that real validators are independent. An operator
or control-domain claim must be evidenced and audited. It also does not model
adaptive corruption over time, collusion beyond the declared domain graph,
message-level partition topologies, quorum cryptography, governance capture,
or economics.

The next stage should add evidence-bearing domain attestations, unknown-domain
sensitivity modes, and network-graph cut sets after this simple dependency
model is reviewed and executed.
