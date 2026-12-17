# AURORA Canonical Owner Crosswalk v0.1

**Parent:** Symtropy issue #8188  
**Snapshot:** 2026-12-17 (GitHub API and public PR heads inspected)  
**Rule:** compose existing owners; do not fork their domain engines.

| Domain | Canonical owner / work | AURORA consumes | AURORA does not own |
|---|---|---|---|
| NASA ISAM inventory / capability evidence | Symtropy #6167 and #1972 | Evidence class, external capability crosswalk, gap ledger | Duplicate ISAM inventory |
| Orbital servicing physical M0 | Symtropy #6256 | Ground-test plan, capture/retention/service/inspection evidence | Capture physics solver, fluid solver, flight controller |
| Fluid transfer | Symtropy #6178 | Accepted fluid service contract, distinct fluid classes | Coupler design, transfer controller or CFD |
| Cryogenic thermofluid admission | Symtropy #6187 and #4487 | Model admissibility and V&V evidence | Generic cryogenic solver |
| ECLSS supportability | Symtropy #4298; PR #4301 | Time-resolved qualified service, R&R, MTBF/MTTR, spares and maintenance boundaries | ECLSS process models or reliability engine |
| Whole-facility bioloop | Symtropy #3952 and #3957 | Food/resource loop and facility boundary | New biological process model |
| No-resupply continuity | Symtropy #3254 | Disruption and continuity scenarios | Duplicated continuity solver |
| Service availability / repair evidence | Symtropy #1625 and #1773 | Repair receipts, task graphs, requalification | Duplicate repair compiler |
| Resource-to-product | Symtropy #1803 and #1840 | Mass/energy conservation and resource-to-service chain | Duplicate resource ledger |
| Mars oxygen / SOXE comparisons | PRs #8149, #8155, #8157 | Source-bounded operating points and matched-boundary comparison | Global scalar winner claim |
| Uncrewed commissioning | Symtropy #8164 / PR #8166 | Robotics-first commissioning and human-arrival evidence gate | New robot planner or ECLSS |
| Repair / local manufacturing | Symtropy #8172 / PR #8173 | Qualified route admission and post-repair service evidence | Manufacturing ontology, scheduler or factory controller |
| Orbital factory / structural acceptance | Symtropy #2161 and #4263 | Assembly lifecycle and as-built acceptance | New truss solver or orbital shipyard control |
| Cargo/economics/logistics | Symtropy #1736/#1737, #7950, #3228 | Lifecycle comparisons and end-to-end service economics | Duplicate cargo optimizer |
| Habitat BIM / visual audit | Symtropy #7790/#7820 and #8176/#8186; kitchen profile #8183/#8185 | Read-only visualization and human-space requirement links | Geometry engine, render authority or physical qualification |
| Authority and provenance | Mycelix #4020 and relevant identity/authority contracts | Identity, permissions, provenance and evidence custody | Scientific truth, calibration or physical certification |
| Cognitive operations | Symthaea bounded planning/diagnostics owners | Candidate plans, explanations, fault hypotheses | Self-authorization or direct safety authority |
| Spatial context | Sol-Atlas geography/spatial owners | Site/context projections | Canonical hardware or fluid inventory |

## Exact-head PR status snapshot

These statuses are snapshots from the exact head SHAs returned by GitHub checks at the time of review. They can change; re-query the head SHA and its check runs before promotion.

| PR | Head SHA (prefix) | Observed checks | Interpretation |
|---|---|---|---|
| #4301 ECLSS supportability | d996948b643a | Windows, Ubuntu, macOS and corpus validation completed successfully | Strongest current ECLSS software/reference baseline; still synthetic/source-bounded, not physical ECLSS qualification. PR metadata reported mergeable=false; investigate branch/base conflict before merge. |
| #8157 Mars oxygen architecture comparison | 2e415361a293 | reference and validate-corpus completed successfully | Exact-head reference/corpus pass; comparison preserves unlike system boundaries and does not claim a global winner. |
| #8155 MOXIE/SOXE operating-point control | 8db58510ab1c | reference success; validate-corpus failed | Failure log showed Rust E0597 in shared industrial_closure_reference.rs test: local duplicate array borrowed where a 'static reference was required. Treat as an integration/parent-base compile failure until re-run on a corrected exact head. |
| #8149 Mars ambient CO2/SOXE source separation | 44a7abeeb7a1 | reference success; validate-corpus failed | Same observed E0597 shared industrial_closure_reference.rs failure; not a passed corpus workflow. |
| #8166 robotics-first Mars commissioning | cd064e6c5446 | Ubuntu, Windows and two reference checks success; macOS cancelled | Partial cross-platform evidence; cancelled is not pass. |
| #8173 qualified repair/local manufacturing | 9c6037a09f02 | Windows success; Ubuntu/macOS/dedicated job queued | Incomplete; queued jobs are not pass. |
| #1736 space-economy benchmark suite | observed reference workflow failed | Rust command requested mars_oxygen_architecture_reference, but Cargo reported no such example target in that checked-out parent revision | Parent/child workflow dependency must be resolved so parent CI tests only parent-owned targets; do not treat empty combined status as green. Re-query latest head and workflow before changing. |
| #8185 reference kitchen profile | 32d71a59febf | platform and focused checks queued | No pass yet; PR declares zero selected geometry, instruments or physical runs. |
| #8186 ROOM-TWIN evidence viewer | fb3a254c9ba6 | focused check queued | Read-only software viewer; hardware capture, sealed blind truth and physical validity are not established. |

## Integration cautions

- Do not merge or promote a child PR based on an earlier base SHA. Re-fetch its head SHA, base SHA, patches and checks.
- A child branch can compile only if every referenced parent example/module exists in its exact base. Parent CI must not run child-only example targets.
- Do not infer complete platform qualification from one green OS or a cancelled matrix job.
- Do not treat issue text, code presence, draft PRs or queued workflows as demonstrated hardware capability.

## Cross-system evidence and autonomy owners

AURORA also consumes Mycelix OIRB #7000, manufacturing temporal-capacity #6993 and feasibility schema #7011, plus Symthaea SystemStateGraph #1102, durable state identity #2688 and safe active-diagnosis oracle #2043. Their scope and current exact-head limits are recorded in `AURORA_EVIDENCE_AND_AUTONOMY_BINDING_V0_1.md`.
