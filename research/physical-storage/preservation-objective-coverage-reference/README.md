# Preservation Objective Coverage Reference

Dependency-free Rust consumer for projecting scenario-specific dependency loss onto essential-property verification obligations.

This crate consumes an owner-produced, already-closed dependency projection. It does not create or traverse a dependency graph, compute cut sets, infer common causes, qualify readers, authenticate evidence, or execute remediation.

## Owners

- Mycelix LEX-NET-030 (#1243): canonical evidence-dependency/corroboration relations.
- Mycelix ASSURE-DEPENDENCY-PROJECTION-001 (#6124): graph-to-closure adapter and path witnesses.
- Mycelix ASSURE-PORTFOLIO-CUT-002 (#5762), reference PR #5765 and receiver PR #6121: multi-valued identities and common-cause/fault-domain semantics.
- Symtropy Semantic Recovery #7707: property definitions and semantic recovery.
- Symtropy Preservation Watch #7654: monitoring/intervention proposals.
- This consumer: property/obligation-to-owner-projected-dependency impact results.

The adapter contract ID is explicitly marked proposed. This PR does not claim that the upstream adapter has landed.

## Status semantics

PASS means every mandatory obligation in a property/claim domain has current evidence and a viable qualified path. FAIL requires a known loss and a profile-declared failure consequence. INCOMPLETE represents missing or unresolved evidence. NOT_EVALUATED is preserved at obligation level and cannot be promoted by available dependencies.

Authenticity/provenance, semantic preservation, format conformance, operational closure and accessibility remain separate. Alternative paths require an external owner qualification assessment. Optional/fallback paths are not treated as mandatory single points. For an owner-qualified alternative (OR) group, one passing viable path is sufficient; FAIL is allowed only when every candidate path is explicitly disqualified or known to fail. Any unresolved candidate keeps the group INCOMPLETE until it is ruled out.

## Evidence boundary

Receipts bind graph/profile/object/scenario references and property-level blocker/unknown/viable-path references. Digest and identifier syntax is checked, not authenticated. No migration, overwrite, source deletion or remediation is authorized.
