# External Model Result Reference v0.1 — negative-control matrix

| ID | Mutation | Expected result | Reason |
|---|---|---|---|
| EMRR-001 | Change `execution_claim` to executed | Reject | A reference is not a run receipt |
| EMRR-002 | Set `physical_truth_established=true` | Reject | External output does not prove physical truth |
| EMRR-003 | Set operational use to authorized | Reject | No operational authorization |
| EMRR-004 | Remove repository commit | Reject | Repository artifact lineage incomplete |
| EMRR-005 | Malform Git blob SHA-1 | Reject | Exact stored artifact identity missing |
| EMRR-006 | Mark repository artifact as publication claim | Reject | Reference class/type mismatch |
| EMRR-007 | Unknown retrieval status | Reject | Retrieval state must remain explicit |
| EMRR-008 | Omit input/configuration binding state | Reject | Missing config provenance must be stated, not hidden |
| EMRR-009 | Publication claim without resource DOI | Reject | Resource pointer is missing |
| EMRR-010 | Mark not-retrieved paper resource as executed | Reject | Availability statement is not resource execution |
| EMRR-011 | Omit output semantic status | Reject | Metric interpretation status must remain visible |
| EMRR-012 | Add undocumented quality score | Reject | No composite or unsupported confidence score |
| EMRR-013 | Missing output metric names | Reject | No typed result description |
| EMRR-014 | Use undocumented reference class | Reject | Only repository artifacts and publication claims are admitted |

The schema validates reference structure. It does not validate the external model, the source publication, artifact bytes, physical state, calibration or reproducibility. Git blob SHA-1 is an identifier for the stored Git object; it is not a SHA-256 execution receipt.
