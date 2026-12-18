from __future__ import annotations

from core import *  # shared contract primitives


def metric_compare(
    metric_id: str, left: dict[str, Any], right: dict[str, Any],
    left_id: str, right_id: str, requested_scope: str | None,
    evidence_errors: list[str], evidence_unsupported: list[str],
) -> dict[str, Any]:
    if metric_id not in METRICS:
        raise ComparatorError(f"unsupported metric name: {metric_id}")
    spec = METRICS[metric_id]
    scope = requested_scope or spec["default_scope"]
    invariants: list[dict[str, Any]] = []
    reasons: list[str] = []
    causal_delta: list[dict[str, Any]] = []
    unsupported = list(evidence_unsupported)
    invalid = list(evidence_errors)

    for side, manifest in (("left", left), ("right", right)):
        status = manifest.get("execution", {}).get("status")
        code = manifest.get("execution", {}).get("exit_code")
        if status != "complete" or code != 0:
            invalid.append(f"{side} run is not a clean complete execution (status={status!r}, exit_code={code!r})")

    allowed_scopes = {
        "task-success": {"same_process", "same_build_cross_process", "same_platform"},
        "render-context": {"same_build_cross_process", "same_platform"},
        "action-utility": {"same_process", "same_build_cross_process", "same_platform"},
        "physical-fidelity": {"matched_physical_reference"},
        "replay-equivalence": {"same_build_cross_process", "same_platform"},
    }
    if scope not in allowed_scopes[metric_id]:
        unsupported.append(f"v0.1 comparator does not qualify scope {scope!r} for metric {metric_id!r}")

    for path in spec["fields"]:
        status = add_invariant(invariants, left, right, path, left_id, right_id)
        if status == "mismatch":
            reasons.append(f"Mismatch: {path}")
        elif status == "unknown":
            unsupported.append(f"Required field is unknown: {path}")

    # Initial-state identity is not promoted to a qualified checkpoint by its digest alone.
    for side, manifest in (("left", left), ("right", right)):
        state_status = manifest.get("initial_state", {}).get("qualification_status")
        if state_status != "qualified":
            unsupported.append(f"{side} initial-state qualification is {state_status!r}, not qualified")

    # Randomness is compared as a coupling contract, never inferred from a shared scalar seed.
    lrand, rrand = left.get("randomness", {}), right.get("randomness", {})
    if (lrand.get("mode"), lrand.get("namespace")) != (rrand.get("mode"), rrand.get("namespace")):
        reasons.append("Randomness mode or namespace differs")
    elif lrand.get("mode") == "none":
        if lrand.get("coupling_status") != "not_paired" or rrand.get("coupling_status") != "not_paired":
            unsupported.append("A no-randomness run has a contradictory coupling declaration")
    elif metric_id in ("task-success", "action-utility"):
        if lrand.get("mode") == "sequential_stream":
            unsupported.append(
                "Sequential PRNG streams cannot establish branch-stable shared-exogenous draws, "
                "even when a shared seed or coupling label is declared"
            )
        elif not (
            lrand.get("coupling_status") == rrand.get("coupling_status") == "qualified_shared"
            and reference_hash(lrand.get("coupling_profile_ref"))
            == reference_hash(rrand.get("coupling_profile_ref"))
        ):
            unsupported.append("Intervention pair lacks a matched, qualified shared-exogenous coupling profile")
        else:
            causal_delta.append({
                "category": "qualified_shared_exogenous",
                "description": "Shared exogenous draws are declared under the same qualified coupling profile; variance reduction is not inferred.",
                "evidence_ref": lrand.get("coupling_profile_ref"),
            })
    elif metric_id == "replay-equivalence":
        if lrand.get("coupling_status") != rrand.get("coupling_status"):
            reasons.append("Randomness coupling declarations differ")
        elif lrand.get("mode") == "sequential_stream":
            unsupported.append("Sequential PRNG replay is not qualified by matching namespace alone")
        elif lrand.get("coupling_status") == "qualified_shared" and reference_hash(lrand.get("coupling_profile_ref")) != reference_hash(rrand.get("coupling_profile_ref")):
            reasons.append("Randomness coupling profile digests differ")

    lintervention, rintervention = left.get("intervention", {}), right.get("intervention", {})
    lint = (
        lintervention.get("kind"), lintervention.get("changed_input_digest"),
        reference_hash(lintervention.get("declaration_ref")),
        reference_hash(lintervention.get("causal_contract_ref")),
        reference_hash(lintervention.get("action_space_ref")),
    )
    rint = (
        rintervention.get("kind"), rintervention.get("changed_input_digest"),
        reference_hash(rintervention.get("declaration_ref")),
        reference_hash(rintervention.get("causal_contract_ref")),
        reference_hash(rintervention.get("action_space_ref")),
    )
    for side, intervention in (("left", lintervention), ("right", rintervention)):
        if intervention.get("kind") != "none" and not intervention.get("causal_contract_ref"):
            unsupported.append(f"{side} intervention has no source-owned causal contract reference")

    if lintervention.get("kind") != "none" and rintervention.get("kind") != "none" and lint[3] != rint[3]:
        reasons.append("Source-owned causal-contract digests differ")

    if lint != rint:
        causal_delta.append({
            "category": "declared_intervention",
            "description": "The intervention declarations or changed-input digests differ; downstream causal validity is not established here.",
            "evidence_ref": lintervention.get("declaration_ref") or rintervention.get("declaration_ref"),
        })
    elif lint[0] != "none":
        causal_delta.append({
            "category": "unknown",
            "description": "Both runs declare the same intervention; this comparator does not infer any causal descendants.",
            "evidence_ref": lintervention.get("declaration_ref"),
        })

    if metric_id == "action-utility":
        for side, manifest in (("left", left), ("right", right)):
            privileges = set(manifest.get("policy", {}).get("candidate_input_privileges", []))
            leaked = sorted(privileges & FORBIDDEN_POLICY_PRIVILEGES)
            if leaked:
                unsupported.append(f"{side} policy declares evaluator/privileged inputs: {', '.join(leaked)}")
        if lintervention.get("kind") != "action" or rintervention.get("kind") != "action":
            unsupported.append("Action-utility requires an explicit action declaration in both candidate branches")
        elif lintervention.get("changed_input_digest") == rintervention.get("changed_input_digest"):
            unsupported.append("Action-utility requires distinct candidate-action input digests")
        if not lintervention.get("action_space_ref") or not rintervention.get("action_space_ref"):
            unsupported.append("Action-utility requires a candidate-visible action-space schema reference in both branches")
        elif reference_hash(lintervention.get("action_space_ref")) != reference_hash(rintervention.get("action_space_ref")):
            reasons.append("Candidate action-space schema digests differ")

    if metric_id == "action-utility":
        for side, manifest in (("left", left), ("right", right)):
            predictions = find_refs(manifest, kind="action_prediction")
            if not predictions:
                unsupported.append(f"{side} run has no candidate-visible action_prediction artifact")
            elif any(ref.get("visibility") != "candidate_visible" for ref in predictions):
                unsupported.append(f"{side} action_prediction artifacts must remain candidate-visible")

    if metric_id in ("task-success", "action-utility"):
        for side, manifest in (("left", left), ("right", right)):
            reports = find_refs(manifest, kind="evaluation_report")
            if not reports:
                unsupported.append(f"{side} run has no evaluation_report artifact for this metric")
            elif any(ref.get("visibility") not in ("evaluator_only", "owner_internal") for ref in reports):
                unsupported.append(
                    f"{side} evaluation_report is candidate-visible/public; metric outcomes must remain evaluator/owner-internal"
                )

    if metric_id == "physical-fidelity":
        for side, manifest in (("left", left), ("right", right)):
            if not find_refs(manifest, kind="simulation_output"):
                unsupported.append(f"{side} run has no simulation_output artifact to compare with physical measurement")

    if metric_id == "render-context":
        for side, manifest in (("left", left), ("right", right)):
            captures = [
                ref for ref in find_refs(manifest, kind="render_capture")
                if str(ref.get("media_type", "")).startswith("image/")
                and ref.get("visibility") == "candidate_visible"
            ]
            if not captures:
                unsupported.append(f"{side} manifest has no candidate-visible image/* render_capture evidence reference")

    if metric_id == "physical-fidelity":
        measurement_sets: list[set[str]] = []
        for side, manifest in (("left", left), ("right", right)):
            fidelity = manifest.get("fidelity", {})
            if fidelity.get("status") != "qualified":
                unsupported.append(f"{side} fidelity status is {fidelity.get('status')!r}, not qualified")
            measurements = find_refs(manifest, kind="measurement")
            if not measurements:
                unsupported.append(f"{side} run has no source-owned measurement artifact")
            if any(ref.get("visibility") not in ("evaluator_only", "owner_internal") for ref in measurements):
                unsupported.append(f"{side} physical measurement is not confined to evaluator/owner access; held-out physical truth must remain evaluator-only/owner-internal")
            measurement_sets.append({str(ref.get("sha256")) for ref in measurements})
            for field in ("build.engine.name", "build.engine.version", "build.physics.name", "build.physics.version", "build.physics.settings_digest"):
                present, _ = get_path(manifest, field)
                invariants.append({
                    "path": field,
                    "status": "not_applicable",
                    "reason": "Engine/physics identity is the system under test in a cross-engine physical-fidelity comparison, not a matched invariant.",
                    "left_ref": f"{left_id}#/{field.replace('.', '/')}",
                    "right_ref": f"{right_id}#/{field.replace('.', '/')}",
                })
        if len(measurement_sets) == 2 and measurement_sets[0] != measurement_sets[1]:
            reasons.append("Source physical-measurement artifact digest sets differ")
        if scope != "matched_physical_reference":
            unsupported.append("Physical-fidelity metric requires matched_physical_reference scope")

    if metric_id == "replay-equivalence":
        trace_sets: list[set[str]] = []
        for side, manifest in (("left", left), ("right", right)):
            if manifest.get("initial_state", {}).get("qualification_status") != "qualified":
                unsupported.append(f"{side} replay initial state is not qualified")
            traces = find_refs(manifest, kind="execution_trace")
            if not traces:
                unsupported.append(f"{side} run has no execution_trace artifact")
            if any(ref.get("visibility") not in ("evaluator_only", "owner_internal") for ref in traces):
                unsupported.append(f"{side} execution trace is not confined to evaluator/owner access")
            trace_sets.append({str(ref.get("sha256")) for ref in traces})
        if len(trace_sets) == 2 and trace_sets[0] != trace_sets[1]:
            reasons.append("Execution-trace artifact digest sets differ")
        if lint != rint:
            reasons.append("Replay equivalence requires identical intervention declarations")
        if lrand.get("mode") in ("event_addressed", "externally_recorded", "mixed"):
            if lrand.get("coupling_status") not in ("qualified_shared", "branch_local"):
                unsupported.append("Replay requires qualified shared or branch-local recorded randomness")
            ldraw_ref = lrand.get("draw_ledger_ref")
            rdraw_ref = rrand.get("draw_ledger_ref")
            ldraw = reference_hash(ldraw_ref)
            rdraw = reference_hash(rdraw_ref)
            if not ldraw or not rdraw:
                unsupported.append("Replay equivalence requires a draw-ledger receipt for recorded randomness")
            elif any(
                ref.get("visibility") not in ("evaluator_only", "owner_internal")
                for ref in (ldraw_ref, rdraw_ref)
            ):
                unsupported.append("Replay draw ledgers must remain evaluator/owner-internal")
            elif ldraw != rdraw:
                reasons.append("Random draw-ledger digests differ")

    # Evidence integrity and invalid execution outrank all other dispositions.
    if invalid:
        disposition = "INVALID"
        reasons.extend(invalid)
    elif unsupported:
        disposition = "UNSUPPORTED"
        reasons.extend(unsupported)
    elif reasons:
        disposition = "NON_COMPARABLE"
    else:
        disposition = "COMPARABLE"
        reasons.append("All v0.1 invariants required by this metric matched and local evidence bytes verified.")

    return {
        "metric_id": metric_id,
        "disposition": disposition,
        "scope": scope,
        "invariants": invariants,
        "causal_delta": causal_delta or [{
            "category": "unknown",
            "description": "No causal delta was established by this metric comparison.",
            "evidence_ref": None,
        }],
        "reasons": reasons,
        "claim_ceiling": spec["claim_ceiling"],
    }
