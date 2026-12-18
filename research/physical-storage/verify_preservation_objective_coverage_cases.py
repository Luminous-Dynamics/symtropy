#!/usr/bin/env python3
"""Independent reference oracle for preservation objective coverage v0.1."""
import json
import sys
from pathlib import Path


def combine(statuses):
    if "fail" in statuses:
        return "fail"
    if statuses and all(item == "not_evaluated" for item in statuses):
        return "not_evaluated"
    if statuses and all(item == "pass" for item in statuses):
        return "pass"
    return "incomplete"


def eval_path(path, obligation, dependencies, observations, allow_noncritical):
    statuses, blockers, unknowns = [], [], []
    for dep_id in path["dependency_ids"]:
        dep = dependencies[dep_id]
        if not allow_noncritical and dep["effect"] in ("optional", "redundant_or_fallback"):
            statuses.append("incomplete")
            unknowns.append(dep_id)
            continue
        if dep["currentness"] == "revoked":
            statuses.append(obligation["on_loss"])
            blockers.append(dep_id)
            continue
        if dep["currentness"] in ("stale", "unknown"):
            statuses.append("incomplete")
            unknowns.append(dep_id)
            continue
        observation = observations.get(dep_id)
        if observation is None:
            statuses.append("incomplete")
            unknowns.append(dep_id)
        elif observation["state"] == "available":
            statuses.append("pass")
        elif observation["state"] == "lost":
            statuses.append(obligation["on_loss"])
            blockers.append(dep_id)
        else:
            statuses.append("incomplete")
            unknowns.append(dep_id)
    return combine(statuses), sorted(set(blockers)), sorted(set(unknowns))


def eval_obligation(obligation, dependencies, dep_observations, obligation_observations):
    blockers, unknowns, viable = set(), set(), []
    if obligation["path_mode"] == "all_required":
        path = obligation["paths"][0]
        path_status, bad, unknown = eval_path(path, obligation, dependencies, dep_observations, False)
        path_statuses = [path_status]
        blockers.update(bad)
        unknowns.update(unknown)
        if path_status == "pass":
            viable.append(path["id"])
    else:
        assessment = obligation["alternatives"]
        if assessment["status"] != "pass":
            path_statuses = [assessment["status"]]
            if assessment["status"] == "incomplete":
                unknowns.add(assessment["assessment_id"])
        else:
            path_statuses = []
            for path in obligation["paths"]:
                if path["qualification"] == "disqualified":
                    continue
                if path["qualification"] == "unknown":
                    path_statuses.append("incomplete")
                    unknowns.add(path["id"])
                    continue
                path_status, bad, unknown = eval_path(
                    path, obligation, dependencies, dep_observations, True
                )
                path_statuses.append(path_status)
                blockers.update(bad)
                unknowns.update(unknown)
                if path_status == "pass":
                    viable.append(path["id"])
            if viable:
                path_statuses = ["pass"]
            elif "incomplete" in path_statuses:
                # A remaining unresolved route prevents ruling out the OR-set.
                path_statuses = ["incomplete"]

    path_status = combine(path_statuses)
    if obligation["dependency_completeness"] != "complete":
        unknowns.add("property-dependency-closure")
        if path_status == "pass":
            path_status = "incomplete"
            viable = []

    observation = obligation_observations.get(obligation["id"])
    observation_status = observation["status"] if observation else "incomplete"
    if observation_status == "not_evaluated":
        final_status = "not_evaluated"
    else:
        final_status = combine([
            path_status, obligation["method_status"], observation_status
        ])
    return final_status, sorted(blockers), sorted(unknowns), sorted(set(viable))


def evaluate(case):
    request = case["input"]
    projection = request["owner_projection"]
    if projection["owner_id"] != "mycelix.lex-net-030":
        return [], "WrongOwner"
    if projection["adapter_contract_id"] != "mycelix.assure-dependency-projection-001/v0.1-proposed":
        return [], "WrongAdapter"
    if (
        projection["profile_id"] != request["profile_id"]
        or projection["profile_sha256"] != request["profile_sha256"]
        or projection["object_id"] != request["object_id"]
        or projection["object_sha256"] != request["object_sha256"]
    ):
        return [], "BindingMismatch"

    dependencies = {}
    canonical = set()
    for dependency in request["dependencies"]:
        if dependency["id"] in dependencies:
            return [], "DuplicateDependencyId"
        key = (dependency["dimension"], dependency["identity_sha256"])
        if key in canonical:
            return [], "DuplicateCanonicalIdentity"
        canonical.add(key)
        dependencies[dependency["id"]] = dependency

    all_obligation_ids = set()
    for prop in request["properties"]:
        required = set(prop["required_domains"])
        found = set()
        for obligation in prop["obligations"]:
            if obligation["id"] in all_obligation_ids:
                return [], "DuplicateObligation"
            all_obligation_ids.add(obligation["id"])
            found.add(obligation["claim_domain"])
            if obligation["path_mode"] == "all_required":
                if len(obligation["paths"]) != 1 or obligation["alternatives"] is not None:
                    return [], "InvalidPath"
            elif len(obligation["paths"]) < 2 or obligation["alternatives"] is None:
                return [], "InvalidPath"
            for path in obligation["paths"]:
                for dependency_id in path["dependency_ids"]:
                    if dependency_id not in dependencies:
                        return [], "UnknownDependency"
        if required != found:
            return [], "MissingClaimDomain"

    scenario = request["scenario"]
    if scenario["state"] == "not_evaluated":
        if scenario["dependencies"] or scenario["obligations"]:
            return [], "ObservationsOnUnrunScenario"
        return [
            (prop["id"], domain, "not_evaluated")
            for prop in request["properties"]
            for domain in prop["required_domains"]
        ], None

    dep_observations = {}
    for observation in scenario["dependencies"]:
        dep_id = observation["dependency_id"]
        if dep_id in dep_observations:
            return [], "DuplicateDependencyObservation"
        if dep_id not in dependencies:
            return [], "UnknownScenarioDependency"
        dep_observations[dep_id] = observation

    obligation_observations = {}
    for observation in scenario["obligations"]:
        obligation_id = observation["obligation_id"]
        if obligation_id in obligation_observations:
            return [], "DuplicateObligationObservation"
        if obligation_id not in all_obligation_ids:
            return [], "UnknownScenarioObligation"
        obligation_observations[obligation_id] = observation

    claims = []
    for prop in request["properties"]:
        for domain in prop["required_domains"]:
            relevant = [
                obligation for obligation in prop["obligations"]
                if obligation["claim_domain"] == domain
            ]
            statuses = [
                eval_obligation(
                    obligation, dependencies, dep_observations, obligation_observations
                )[0]
                for obligation in relevant
            ]
            claims.append((prop["id"], domain, combine(statuses)))
    return claims, None


def main():
    fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    case_ids = set()
    for case in fixture["cases"]:
        assert case["case_id"] not in case_ids, f"duplicate case: {case['case_id']}"
        case_ids.add(case["case_id"])
        actual, error = evaluate(case)
        expected = case["expected"]
        if error != expected["contract_error"]:
            raise SystemExit(
                f"FAIL {case['case_id']}: error={error!r}, expected={expected['contract_error']!r}"
            )
        expected_claims = sorted(
            (item["property_id"], item["domain"], item["status"])
            for item in expected["claims"]
        )
        if sorted(actual) != expected_claims:
            raise SystemExit(
                f"FAIL {case['case_id']}: actual={sorted(actual)!r}, expected={expected_claims!r}"
            )
    print(f"PASS independent objective-coverage oracle: {len(case_ids)} cases")


if __name__ == "__main__":
    main()
