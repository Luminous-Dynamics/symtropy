# AERO Proof-Carrying Assurance Composition v0.1

**Status:** research implementation on a draft stacked branch. Rust tests, schema, fixture and an independent Python oracle are authored. Exact-head CI and independent engineering review are pending.

## 1. Why composition needs its own assurance boundary

AERO is becoming a federation of specialized evaluators rather than a monolithic score:
- claim specification and closed obligation-profile derivation;
- claim-obligation-to-source-relation compilation;
- query semantic coverage;
- source-universe execution closure;
- source-bound evidence and owner receipts;
- model credibility and intended-use applicability;
- observer coverage and historical knowledge;
- temporal assurance-delta impact.

A collection of individually valid outputs is not automatically a valid combined conclusion. A caller could omit a missing subsystem, mix results from different configurations or historical cutoffs, accept a late receipt, substitute a predecessor result, or average incompatible states into an attractive score.

The composition kernel makes the combination itself deterministic and independently replayable.

## 2. Paradigm shift: proof composition, not scoring

AERO does not calculate a single assurance percentage. It composes typed propositions with explicit scopes, authorities, validity intervals, predecessor dependencies and residual limitations.

A successful output is only:

`READY_FOR_AUTHORITY_REVIEW`

This means the registered evidence package is internally complete under its declared claim, configuration, trust-policy snapshot and historical cutoff. It does **not** mean:
- that the engineering claim is accepted;
- that a certification decision has been made;
- that physical truth has been established;
- that every real-world dependency is represented;
- that physical work is authorized.

The decision authority remains external and explicit.

## 3. Closed v0.1 component profile

The composition profile is versioned in code and committed by a deterministic digest. Its required components and predecessor graph are fixed; callers cannot remove a component or downgrade its hard-gate status.

| Component | Bounded proposition | Required predecessor |
|---|---|---|
| Claim obligation profile | Claim obligation universe derived | None |
| Claim relation manifest | Mandatory obligations mapped to source relations | Claim obligation profile |
| Query semantic coverage | Required relations covered by normalized query IR | Claim relation manifest |
| Source-universe execution closure | Declared query execution closed | Query semantic coverage |
| Evidence binding | Evidence bound to claim, owner and configuration | Claim obligation profile; source-universe closure |
| Model credibility | Model applicability and uncertainty verified | Claim obligation profile; evidence binding |
| Observer/temporal coverage | Observer coverage and historical knowledge verified | Source-universe closure |
| Assurance-delta impact | Impact classified over declared dependency graph | Claim relation manifest; query semantic coverage; source-universe closure |

Each receipt binds the same:
- claim, subject and configuration;
- decision-context digest;
- trust-policy digest;
- historical cutoff;
- component proposition and result digest;
- source namespace, authority namespace and authority role;
- receiver-first-seen time and authority effectivity;
- exact predecessor result digests.

The evaluator rejects duplicate or missing components, invalid component/receipt commitments, scope mismatch, late or expired receipts, incorrect predecessor sets/digests, failed component states and components that attempt to exceed the authority ceiling.

## 4. Non-compensatory composition algebra

The output uses explicit precedence rather than a weighted average:

1. **REJECTED** — invalid commitments, duplicate receipts, scope conflicts, failed components, invalid predecessor chains or authority-ceiling violations.
2. **UNVERIFIED** — a required receipt is late, expired, unverified or otherwise cannot establish its proposition at the historical cutoff.
3. **INCOMPLETE** — a mandatory component is missing or reports incomplete evidence.
4. **READY_FOR_AUTHORITY_REVIEW** — every required component is satisfied, verified and correctly linked.

A valid result in one component cannot compensate for another component's failure. A 100% evidence-integrity result cannot compensate for expired authority. A complete graph cannot compensate for an unverified source inventory. A perfectly executed query cannot compensate for an incomplete relation manifest.

The component disposition records, state digest and reason codes remain inspectable. There is no scalar assurance score.

## 5. Evidence-acquisition recommendations are orthogonal

EVSI can recommend a permitted evidence-acquisition action, but the recommendation does not become an assurance receipt and does not mutate the state from which it was derived.

Every acquisition recommendation binds:
- the same decision context;
- the exact assurance-state digest before the recommendation;
- the exact assurance-state digest after the recommendation;
- an explicit permission disposition.

A permitted recommendation is labelled `RECOMMENDATION_ONLY_STATE_PRESERVED` only when the before/after digests both equal the current state digest. Denied or unknown permissions remain non-permitted or unverified. A changed state digest or physical-work recommendation is rejected.

The assurance composition can remain ready for authority review while an optional EVSI recommendation is rejected; this is intentional separation of evidence readiness from future action planning. A recommendation never authorizes acquisition or physical work by itself.

## 6. Synthetic fixture and mutation controls

The frozen fixture contains eight components with a complete predecessor graph. The independent Python oracle reconstructs:
- the static composition-profile commitment;
- each component-receipt commitment;
- the predecessor digest chain;
- the complete assurance-state commitment.

The authored Rust tests and Python mutation controls cover:
- a missing model-credibility component;
- a failed model hard gate despite all other positive receipts;
- a late observer receipt;
- a predecessor-digest mismatch;
- wrong configuration scope;
- authority expired at the historical cutoff;
- an input component attempting to claim global dependency-universe completeness;
- duplicate component receipts;
- receipt-order invariance;
- a permitted EVSI recommendation preserving the exact state digest;
- a recommendation attempting to mutate the state;
- a physical-work recommendation.

The oracle checks that a positive composition can only reach `READY_FOR_AUTHORITY_REVIEW`, while all acceptance, certification, physical-truth and work-authority flags remain false.

## 7. Integration and remaining limits

The v0.1 profile is deliberately closed and narrow. It is not a generic user-configurable workflow engine. Adding a component or changing a predecessor relationship requires a versioned profile change, new fixtures, updated oracle and independent review.

Upstream `VERIFIED` statuses are consumed as bounded inputs; this module does not authenticate signatures or source-owner identity itself. Each adapter and source system must establish its own trust and tool-use assurance. A different namespace alone does not prove independence.

The source-universe component establishes execution closure only for its declared query. Query semantic coverage establishes relation coverage only against its registered catalogue and claim-derived relation obligations. Neither proves global-world completeness or physical truth.

The composition kernel cannot create a missing proposition, repair a weak source catalogue or replace engineering judgement. It can only refuse to compose invalid, incomplete or unverified inputs into a positive readiness conclusion.

## 8. Reproduction

```bash
python -m pip install "jsonschema==4.23.0"
python tools/aero/validate_assurance_composition.py
cargo fmt --manifest-path Cargo.toml --package symtropy-aero-material-qual -- --check
cargo test --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual
cargo clippy --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual --all-targets -- -D warnings
```

These commands define the reproduction contract. They are not claims that the current draft head has passed CI.
