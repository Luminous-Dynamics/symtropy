# AERO Claim Obligation Census v0.1

**Status:** additive read-only aggregation layer; synthetic contract fixture and Rust tests added; exact-head build and independent review pending  
**Authority ceiling:** obligation-coverage inventory only; no ClaimGate parity, engineering acceptance, physical truth, physical-work authorization, airworthiness or certification  
**Relationship:** consumes the existing claim-specification, evidence-class, model, authority/observer/temporal and defeater adapter assessments

## 1. Why a census layer is needed

The individual adapters are intentionally narrow. They derive or evaluate different parts of the claim argument:

- evidence-class adapter: maps every required evidence class to source-owned records and per-record receipts;
- model adapter: binds model applicability, claim population strata, metric reports and uncertainty components;
- authority/observer/temporal adapter: binds the claim's designated authority role, observer report/receipt and historical knowledge cut;
- defeater adapter: records every declared assumption/exclusion disposition and validates any resolved support against the owner evidence cut.

Without an explicit census, a consumer has to join several partial outputs and may accidentally omit a derived obligation, lose an adapter-level rejection, or mix assessments from different claim/configuration/time cuts.

The census derives the registered obligation profile again and returns exactly one coverage row per derived obligation. It checks that all adapter outputs refer to the same claim, semantic digest, context digest, profile digest and obligation-manifest digest.

## 2. Aggregation semantics

For each mandatory obligation:
- all contributions must be BOUND for the row to be BOUND;
- any REJECTED contribution dominates;
- OUT_OF_SCOPE dominates unverified/incomplete/bound;
- UNVERIFIED dominates incomplete/bound;
- INCOMPLETE and UNASSESSED cannot be averaged away;
- if a mandatory derived obligation has no contribution, the row is UNASSESSED and mandatory coverage is incomplete.

The evidence and model adapter aggregate dispositions are preserved independently of individual rows. This matters for model-package rejection, split-integrity failure and other adapter-level hard gates: green metric rows must never hide a rejected model package.

Defeaters remain a distinct advisory channel. Each derived assumption/exclusion row is reported as ADVISORY_ONLY, with a separate explicit defeater state (ALL_REVIEWED, OPEN_ITEMS_REMAIN, UNVERIFIED, REJECTED, NOT_PRESENT). An open defeater is visible and counted as accounted for, but it does not silently become a mandatory hard gate. The registered profile determines severity; a caller cannot change it.

## 3. What MANDATORY_OBLIGATIONS_BOUND means

This census status means only that every mandatory obligation in the derived profile has a BOUND contribution from the adapter responsible for that obligation, and that the evidence/model adapter-level hard dispositions are also BOUND.

It does not mean that:
- the overall claim has passed ClaimGate;
- the claim has complete assurance;
- owner signatures/trust roots were authenticated by the census;
- underlying measurements or models are physically true;
- an engineering acceptance or physical-work approval exists;
- certification or regulatory credit is granted.

The output hard-codes claim_gate_parity_verified=false, complete_claim_assurance_state=false, assurance_state_mutated=false, physical_truth_established=false, engineering_acceptance_granted=false and physical_work_authorized=false.

## 4. Differential parity remains separate

The census is not a replacement for evaluate_claim_gate. The next release-blocking task is a differential harness that feeds the same exact frozen input/corpus into:
1. existing ClaimGate;
2. each source-bound adapter;
3. the census aggregation;
4. an independent oracle / human adjudication.

The comparison must cover exact per-obligation status, reason-code preservation, missing/duplicate entries, source substitutions, late knowledge, wrong configuration, model out-of-domain, observer incompleteness and all known negative controls. No authority migration should happen until exact parity and independent review pass on the entire frozen baseline plus separately versioned v0.4 extension.

## 5. Test strategy

Rust tests use the adapters' synthetic fixtures to exercise:
- a fully covered mandatory obligation set;
- missing model-stratum contribution remains unassessed/incomplete;
- an open advisory defeater does not downgrade mandatory coverage;
- cross-adapter context mismatch is invalid input;
- model adapter-level rejection cannot be masked by green per-obligation rows.

A Draft 2020-12 schema and CI-only Python oracle independently reconstruct the registered obligation universe and check the coverage rows, source-adapter provenance and authority ceiling. The JSON fixture is a synthetic contract example; it is not captured Rust output and does not constitute an engineering result.

## 6. Remaining limitations

- The census trusts the typed adapter assessments as inputs; those adapters are independently responsible for validating their source receipts and mapping manifests.
- It does not cryptographically authenticate trust roots or signatures.
- It does not verify physical source truth, measurement accuracy or model validity.
- It does not add observer, model, authority or defeater semantics beyond the registered profile and source adapter outputs.
- It does not yet compare its output to the existing ClaimGate over the full frozen challenge corpus.
