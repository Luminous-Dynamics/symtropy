# AERO Source-Boundary Adequacy v0.1

**Issue:** [#8281](https://github.com/Luminous-Dynamics/symtropy/issues/8281)  
**Schema:** `aero_source_boundary_adequacy_v0_1.schema.json`  
**Fixture:** `aero_source_boundary_adequacy_v0_1.json`  
**Independent oracle:** `tools/aero/validate_source_boundary_adequacy.py`

## 1. Purpose and assurance ceiling

AERO already has bounded source-query closure (#7990/#7994), typed query-semantic coverage (#7998), claim-derived relation obligations (#8005/#8006), production query-adapter conformance (#8018), transformation lineage closure (#8251), and owner/observer failure-domain work (#8022).

Those layers can all be internally consistent while the *initial set of declared source systems or interfaces is incomplete*. A complete extract from a declared PLM source does not discover an omitted QMS, test-lab, NDE, calibration, software configuration, supplier or manufacturing system.

This contract treats the claim's source boundary as a falsifiable hypothesis. A positive result is bounded to the named claim, subject, configuration, operating envelope, intended use, authority policy, architecture snapshot and as-known cutoff. It does not mean that the organization's architecture model or claim ontology is globally complete.

The positive disposition is deliberately named:

`CLOSED_FOR_AUTHORIZED_CLAIM_BOUNDARY`

It is not "globally complete", "engineering accepted", "safe", "certified" or an authorization to conduct physical work.

## 2. Three non-interchangeable closure propositions

1. **System-boundary adequacy:** required source families and interfaces are independently derived from the architecture/configuration boundary and the registered claim-obligation profile, then reconciled with an authority-bound source boundary.
2. **Catalogue census closure:** each source's supported catalogue object classes and relevant security surfaces are enumerated under a discovery principal whose effective visibility and authority are evidenced.
3. **Claim-to-source mapping closure:** mandatory claim obligations map to source relations and transformations. This remains owned by #8006, #7998, #8018 and #8251.

A positive result at one layer cannot imply another. The present v0.1 profile provides the first cross-boundary evaluator and checks the minimum census-envelope facts needed to prevent an empty or partial catalog from being called complete; it is not yet a production PostgreSQL adapter or an authenticated source discovery service.

## 3. Independent expected-boundary derivation

The envelope carries two required derivations:

- `architecture`: source families and interfaces derived from a pinned architecture/configuration snapshot (the intended first source is a controlled SysML v2 / PLM interface baseline);
- `claim_obligations`: source families and interfaces derived from a registered claim-obligation profile and its evidence requirements.

Each derivation binds its input basis, implementation identity, source/interface sets, dependency/failure-domain set and commitment. The two derivations must agree with the authority-approved boundary. Their basis, deriver and material failure domains must be distinct under policy.

This is stronger than two independent database scans of the same declared list: one path derives *what should exist* from architecture/configuration; the other derives *what evidence the claim needs*. A missing QMS or calibration source can therefore be exposed even when owner and observer scans both omit it.

It still does not prove that either upstream model is truthful. If both upstream models share a hidden source, ontology, requirements generator or governance failure, the result must remain bounded and the residual common cause must be disclosed. For any material failure domain whose identity or completeness is unknown, the evaluator abstains.

## 4. Census and authority envelope

The envelope binds:

- authority profile, authority receipt and receipt-to-boundary digest;
- architecture snapshot and registered claim-obligation-profile digests;
- required source-family/interface inventory and required catalogue object classes;
- owner and observer census IDs, source owner, catalogue snapshot, discovery principal and discovery-tool identity;
- privilege-evidence status, catalogue-visibility status, enumerated object classes and unresolved transitive-dependency count;
- receiver first-seen time and authority effectivity interval;
- failure-domain identities and the independence policy;
- explicit exclusions with authority, reason and effective interval.

The schema and oracle treat `VERIFIED`, `UNVERIFIED` and `DENIED` as upstream dispositions. The prototype does **not** verify a cryptographic signature or turn caller-controlled flags into authenticated authority. That admission boundary belongs to #8017. A production implementation must accept only a privately constructed verified authority receipt.

### PostgreSQL-first catalogue profile

The first real adapter should be narrow and explicit, not "generic SQL":

- enumerate supported schemas and relation kinds;
- enumerate tables, views, materialized views, functions, procedures, foreign tables, publications, subscriptions and row-level-security policies;
- bind source schema/catalogue snapshot, server version, authenticated role, membership/delegation, grants, RLS flags and session context;
- inspect view/rule and supported function dependencies;
- represent unresolved dynamic SQL, external API calls, foreign-source links and opaque procedure behavior as `UNKNOWN`;
- prove the discovery principal has the visibility required by the profile; missing privileges are not proof that no object exists.

PostgreSQL documents that row-level-security policies can change which rows a user can see and stores those policy definitions in `pg_policy`. A catalog census must therefore bind the role and relevant policy surface, not just table names:
- [PostgreSQL row security policies](https://www.postgresql.org/docs/current/ddl-rowsecurity.html)
- [PostgreSQL `pg_policy` catalog](https://www.postgresql.org/docs/19/catalog-pg-policy.html)
- [PostgreSQL system catalogs](https://www.postgresql.org/docs/current/catalogs.html)

## 5. Deterministic commitments

The reference oracle uses SHA-256 over typed, sorted line records with versioned domain separators. It separately commits:

- the authority boundary (profile, authority, architecture snapshot, claim profile, expected source/interface set and required object classes);
- each independent boundary derivation (basis, deriver, source/interface sets and failure domains);
- each owner/observer census (census/source/snapshot/principal/tool, visibility/privilege states, inventory classes, unknown dependency count, first-seen/effectivity and failure domains).

The authority receipt must bind the exact expected-boundary digest. A self-recomputed boundary digest without a matching authority receipt is rejected. These digest rules establish byte-level identity only; they do not authenticate the issuer or prove source completeness by themselves.

## 6. Disposition semantics

The independent oracle uses non-compensatory precedence:

1. `REJECTED`: invalid time window, mismatched commitment, receipt not bound to the boundary, explicitly denied authority/privilege/exclusion, or malformed provenance.
2. `BOUNDARY_GAP`: a required source family or interface is absent from an otherwise complete, mutually consistent owner/observer census.
3. `CATALOGUE_CENSUS_INCOMPLETE`: supported catalogue object classes are missing, visibility is partial, or unresolved transitive dependencies remain.
4. `UNVERIFIED`: authority/privilege/visibility is unknown, observer is absent or late, boundary derivations disagree, owner/observer cuts disagree, or a required independence condition is not established.
5. `CLOSED_FOR_AUTHORIZED_CLAIM_BOUNDARY`: all bounded checks pass.

Explicitly denied authority is not the same as unknown authority. Partial catalogue visibility is not the same as a complete census that reveals a missing required system. A disputed owner/observer inventory cannot be promoted to closure.

## 7. Frozen reference controls

The initial independent Python oracle contains 13 targeted controls covering:

- a whole required source omitted from both agreeing censuses;
- a required interface omitted from both agreeing censuses;
- owner/observer inventory disagreement;
- partial catalogue visibility and unverified discovery privileges;
- shared discovery tool or critical metadata failure domain;
- missing RLS policy object class;
- observer receipt first-seen after the historical cutoff;
- explicitly denied exclusion;
- authority receipt/boundary digest mismatch;
- common basis between supposedly independent boundary derivations;
- claim-obligation derivation omitting a required source;
- set-order permutation invariance.

Generated mutations are deterministic controls, not independent operational episodes. The baseline is synthetic; no production database has been scanned and no operational false-ready rate is claimed.

## 8. Interoperability rather than replacement

AERO should consume and export established standards/data models:

- **SysML v2 / Systems Modeling API 1.0:** structured architecture and configuration/interface inputs, not a new architecture language. [OMG announcement](https://www.omg.org/news/releases/pr2025/07-21-25.htm)
- **W3C PROV-O:** Entity/Activity/Agent provenance vocabulary for boundary derivation and census activities. [W3C Recommendation](https://www.w3.org/TR/prov-o/)
- **SLSA v1.2 / in-toto:** build provenance for the census agent and verifier. Build provenance is not proof that a particular database query executed or that rows were complete. [SLSA build provenance](https://slsa.dev/spec/v1.2/build-provenance) [SLSA FAQ](https://slsa.dev/spec/v1.2/faq)
- **OMG SACM / GSN:** map source-boundary evidence into existing assurance cases. SACM 2.3 is formal; SACM 2.4 is beta as of September 2026. AERO should not invent a competing assurance-case exchange format. [OMG SACM status](https://www.omg.org/spec/SACM)
- **ALM/PLM/safety-analysis tools:** retain Polarion, Windchill, medini and domain systems as authoritative engineering workspaces; AERO composes evidence across them rather than replacing them.

## 9. Benchmark targets

Hard correctness gates precede performance claims:

- zero false `CLOSED_FOR_AUTHORIZED_CLAIM_BOUNDARY` results on independently adjudicated whole-source omission episodes;
- 100% detection of seeded required source/interface omissions in the supported bounded architecture profile;
- 100% detection of missing/insufficient discovery capability or metadata-visibility ambiguity, otherwise abstain;
- zero positive independence outcomes when a required failure-domain identity or completeness manifest is missing;
- 100% correct historical treatment of facts first learned after the selected cutoff;
- 100% deterministic replay of pinned boundary/census capsules;
- publish false-ready, false-reject, abstention, unsupported coverage, worst-stratum performance and common-cause clusters separately;
- only after correctness gates, measure p50/p95/p99 census cost, connector maintenance, change-impact precision/recall and operator review time.

Statistical confidence must count independently adjudicated root-cause episodes. If zero false-ready events occur in 299, 2,995 or 29,956 independent episodes, the rule-of-three approximation gives one-sided 95% upper bounds of about 1%, 0.1% or 0.01%, respectively. Synthetic mutations do not increase those independent sample counts.

## 10. Explicit limitations / next steps

This is a research contract and synthetic reference oracle. It does not yet implement the PostgreSQL catalog query, verify live privileges, authenticate signatures, resolve arbitrary dynamic SQL, prove upstream model completeness or discover undocumented organizational systems.

Next implementation stages:

1. Bind #8017 verified authority receipts with a private-constructor API.
2. Implement the PostgreSQL profile as a read-only adapter with explicit supported catalog objects and privilege probes.
3. Add a disposable PostgreSQL fixture with RLS roles, views, functions, foreign tables and hidden-schema negative controls.
4. Independently reimplement the catalog census and compare exact object identities/edges, not counts.
5. Integrate actual #8006 claim-obligation output and #8018 query/adapter receipts.
6. Extend the preregistered cross-system holdout through #8261 / IAB v0.6 (#8263), keeping deterministic mutants and independent field episodes separate.
