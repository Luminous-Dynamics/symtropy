# AERO Claim-to-Relation Obligation Compiler v0.1

**Status:** research implementation on a draft stacked PR. Rust unit tests, schema and the independent Python oracle are authored; the exact-head CI and independent engineering review are pending.

## 1. Why this layer exists

A query-semantic verifier cannot establish completeness if it trusts a caller-supplied relation manifest. The caller could omit one mandatory claim obligation, recompute the manifest digest and still obtain a perfectly consistent source query for the smaller, incorrect relation universe.

AERO therefore needs a deterministic compilation chain:

`Typed claim specification`
→ `closed registered requirement profile`
→ `complete mandatory obligation manifest`
→ `authority-controlled obligation-to-relation policy`
→ `required source-relation manifest`
→ `query semantic coverage`.

The first transformation is already implemented in the canonical claim-obligation profile module. This workstream adds the next transformation while importing that exact registered module rather than implementing a competing obligation derivation.

## 2. Compiler inputs

The v0.1 compiler consumes:
- the typed claim specification and the exact registered requirement profile;
- a decision context with claim/configuration identity, acquisition window, as-known cutoff and trust-policy snapshot;
- a versioned source relation catalogue with a deterministic commitment;
- an authority-controlled claim-obligation-to-relation binding policy.

The policy binds claim ID, source-system identity, exact decision-context digest, trust-policy digest, relation-catalogue digest, registered profile ID and digest, complete claim-obligation manifest digest, upstream verification status, receiver first-seen chronology and authority effectivity.

Each explicit mapping rule binds one exact obligation ID to one source relation family, with any additional projection requirements and allowed exclusion-rule references.

## 3. Non-downgrade invariant

A mapping rule deliberately has **no caller-controlled mandatory, hard-gate or obligation-kind fields**.

The compiler re-derives the full obligation profile and copies:
- obligation ID;
- obligation kind;
- mandatory status;
- hard-gate status;
- requirement-source path.

It then adds the relation-family mapping. Every mandatory obligation must have at least one valid mapping rule. Missing mappings produce `INCOMPLETE`. Unknown obligation IDs, unknown source relation families, duplicate pairs, invalid or unapproved exclusions, catalogue mismatch, context mismatch or policy commitment mismatch produce `REJECTED`.

Advisory assumption/exclusion defeaters may be mapped for traceability, but cannot change a mandatory obligation's status or hard-gate severity.

The compiled relation manifest binds the exact decision-context digest, source catalogue digest, claim obligation manifest digest and relation-policy digest. Downstream query coverage also rejects a relation row whose mandatory/hard-gate flags disagree.

## 4. Dispositions

| Disposition | Meaning |
|---|---|
| `COMPILED` | Every mandatory claim obligation is mapped to one or more known source relation families under the exact verified policy and historical context |
| `INCOMPLETE` | One or more mandatory obligations has no source relation binding |
| `UNVERIFIED` | The policy receipt is unverified, not yet known at the historical cutoff or outside its authority effectivity |
| `REJECTED` | Claim, profile, context, catalogue, policy or rule identity/commitment contradicts the frozen input |

A compiled result does not say the source query was executed correctly, that the source catalogue lists every real-world relationship, that evidence is truthful, or that engineering acceptance or physical work is authorized.

## 5. Synthetic reference case

The frozen fixture uses:
- 14 derived claim obligations;
- 12 mandatory/hard-gate obligations;
- two advisory assumption/exclusion defeaters;
- four relation families: claim basis, evidence, model and authority;
- 14 explicit mapping rules;
- one authority-bound policy and one historical decision context.

The independent oracle re-derives the claim semantic digest, closed requirement-profile digest, complete obligation manifest, decision-context digest, source catalogue, relation policy and exact compiled relation-manifest digest.

## 6. Adversarial controls

The authored Rust tests and independent Python oracle cover:
- omission of a mandatory obligation even after the policy is re-committed;
- unknown obligation and unknown relation family;
- duplicate obligation/relation mapping;
- late policy receipt and expired authority;
- catalogue and trust-policy substitution;
- unapproved exclusion rules;
- attempted caller-supplied mandatory/hard-gate downgrade;
- rule/catalogue ordering invariance.

A re-committed incomplete policy is still incomplete. Recomputing a digest cannot convert an omitted mandatory obligation into a valid mapping.

## 7. Trust and scope limits

The compiler relies on upstream VERIFIED dispositions for the registered requirement profile, source catalogue, policy owner and authority. The module does not authenticate digital signatures or decide whether a relation catalogue is physically complete. The authority-approved relation binding policy remains a bounded domain input and must be subject to independent review.

The source-query semantic verifier tests whether each compiled relation family is represented in the normalized query IR with required projections, temporal and configuration scope, joins and independently controlled execution lineage. The source-universe adapter tests whether the declared query execution inventory closes over its pagination, sequence, inventory and exclusion commitments.

These layers answer distinct questions; none establishes global dependency-universe completeness or physical truth.

## 8. Reproduction

```bash
python -m pip install "jsonschema==4.23.0"
python tools/aero/validate_claim_relation_obligation_compiler.py
python tools/aero/validate_source_query_semantic_coverage.py
cargo fmt --manifest-path Cargo.toml --package symtropy-aero-material-qual -- --check
cargo test --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual
cargo clippy --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual --all-targets -- -D warnings
```

These commands are the reproducibility contract, not claims that they have passed on the current draft head.
