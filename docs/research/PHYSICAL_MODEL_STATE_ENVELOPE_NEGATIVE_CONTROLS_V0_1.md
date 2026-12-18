# Physical Model State Envelope v0.1 — negative-control matrix

| ID | Mutation | Expected result | Reason |
|---|---|---|---|
| PMSE-001 | record_type=documentation_profile | Reject | Profile is not executed run output |
| PMSE-002 | evidence_class=paper_reported | Reject | Literature value is not a local execution receipt |
| PMSE-003 | execution.status=queued | Reject | Queued is not completed |
| PMSE-004 | Remove source_provenance | Reject | Exact source identity missing |
| PMSE-005 | Malformed SHA-256 input digest | Reject | Input bytes not identity-bound |
| PMSE-017 | Remove artifact_digest | Reject | Exact executable bytes not identity-bound |
| PMSE-018 | Vendor-release provenance lacks publisher or release identifier | Reject | Closed-source release identity is incomplete |
| PMSE-019 | Unsupported source_provenance.kind | Reject | Source identity type must be explicit |
| PMSE-006 | Missing reference frame or time scale | Reject | Physical state cannot be interpreted unambiguously |
| PMSE-007 | Missing object-size coverage | Reject | Applicability domain unknown |
| PMSE-008 | Empty excluded-population declaration while population closure is unknown | Accept only if explicitly unknown; not a complete-population claim | Unknown must remain visible |
| PMSE-009 | Probability metric relabeled as expected count | Reject in semantic compatibility validator | Different quantities cannot be interchanged |
| PMSE-010 | Output lacks units | Reject | Quantity cannot be compared or consumed |
| PMSE-011 | Mark physical_truth_established=true | Reject | A model receipt is not physical truth |
| PMSE-012 | Mark operational use authorized | Reject | Research adapter has no operational authority |
| PMSE-013 | Input dataset digest differs from execution receipt binding | Reject | Provenance mismatch |
| PMSE-014 | Time interval extends beyond declared input validity | Reject or indeterminate | Unsupported extrapolation |
| PMSE-015 | Model profile has no executable/run receipt | Reject | Documentation-only profiles are not execution evidence |
| PMSE-016 | Synthetic input origin marked candidate_for_physical_comparison | Reject | Synthetic execution may be test-only, never empirical comparison input |

Schema-only validation catches structural controls. Cross-field temporal/range consistency, semantic unit compatibility, digest recomputation, catalogue closure and calibration admission require a separate Rust validator. The absence of that validator is recorded as not implemented, not silently treated as schema coverage.
