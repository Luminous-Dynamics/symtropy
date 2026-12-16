# Reality-Based Economics (RBE) — research programme

**Status:** research proposal / external analytical sidecar; not a Symtropy runtime subsystem.  
**Owner:** Luminous Dynamics research.  
**Scope:** evidence contracts, cross-ledger accounting, uncertainty, physical feasibility and policy evaluation.

## Thesis

RBE investigates how to connect five distinct economic realities without collapsing them into one score:

1. Physical resources and ecological stocks/flows.
2. Productive capacity, labour, infrastructure and technology.
3. Financial claims, balance sheets, credit and ownership.
4. Institutions, rights, incentives and coordination.
5. Human needs, access and distributional outcomes.

RBE is a model-challenge and evidence architecture. It is not a replacement for national statistical systems, SNA/SEEA, OECD ICIO, EXIOBASE, GTAP, MFMod, CGE/SFC models, established causal estimators or wellbeing frameworks.

## Research directions

- Preserve the meaning, unit, classification, reference period, publication vintage and reuse rights of every observation.
- Reconcile monetary, physical and environmental accounts without forcing incompatible perimeters to agree.
- Propagate joint uncertainty, including dependence between constrained allocation shares.
- Compare multiple model families without averaging away structural disagreement.
- Enforce explicit physical-resource and subgroup outcome constraints.
- Separate observation, estimate, scenario, simulation output and AI-generated hypothesis.
- Require deterministic replay and independent verification for qualified computational claims.

## Current reference implementation

The local RBE prototype includes:
- source and evidence contracts, normalized data intake and revision-aware validation;
- monetary/physical accounting checks and constrained Leontief reference production model;
- policy feasibility screening with subgroup floors and resource ceilings;
- causal-design diagnostics and sensitivity red-team fixtures;
- joint Gaussian-copula/LHS uncertainty propagation for small EEIO systems;
- standard maximum-entropy Dirichlet reference sampling for simplex-constrained shares;
- LMDI accounting decomposition of manually transcribed experimental South African GHG/GVA tables.

The standard Dirichlet implementation is a reference for S1/S2 only. Generalized/hybrid methods are not implemented. The external MIT-licensed `maxent_disaggregation` package is the benchmark for broader S3/S4 methods. Neither external package execution nor empirical calibration is claimed in this environment.

## Evidence status and limitations

The current South Africa GHG dataset is a manual transcription of Stats SA D0401.8 published PDF tables: 33 annual series and 429 values, classified as experimental discussion-document evidence. Two published discrepancies remain open. The raw supplementary workbook, raw SUT workbook and PEFA workbook have not been imported. No detailed SIC8 emissions allocation or calibrated national EEIO model is claimed.

All current uncertainty and policy examples are synthetic fixtures. Passing software tests demonstrates code invariants, not statistical validity or economic truth.

## Symtropy boundary

RBE is proposed as an offline analytical sidecar. It may consume properly typed and provenance-qualified Symtropy simulation exports, and may produce read-only scenario bundles. It must not mutate game state, issue in-world policy commands, or interpret compact visualization scalars as physical or national-account measures.

See `UNCERTAINTY_AND_COMPOSITION_V0_1.md` and `SYMTROPY_ADAPTER_CONTRACT_V0_1.md`.
