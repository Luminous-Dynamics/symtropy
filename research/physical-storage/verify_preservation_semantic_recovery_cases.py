#!/usr/bin/env python3
"""Independent semantic oracle for the frozen v0.1 JSON corpus.

This is a qualification/development oracle only. It is not a production runtime
dependency and does not authenticate any submitted digest or assessment.
"""
import json
import sys
from pathlib import Path


def equal_value(expected, actual, comparator, max_delta):
    if actual is None:
        return None
    if comparator == "integer_absolute_tolerance":
        if set(expected) != {"integer"} or set(actual) != {"integer"}:
            return False
        return abs(expected["integer"] - actual["integer"]) <= max_delta
    if set(expected) != set(actual):
        return False
    if comparator == "sha256":
        return expected["sha256"].lower() == actual["sha256"].lower()
    return expected == actual


def evaluate(case):
    profile = case["profile"]
    trial = case["trial"]
    readers = trial["readers"]
    assessment = profile["independence_assessment"]

    if (
        len({r["implementation_id"] for r in readers}) != len(readers)
        or len({r["build_sha256"] for r in readers}) != len(readers)
    ):
        return "fail", observed_shared(readers)

    shared = observed_shared(readers)
    independence = assessment["status"]
    if len(readers) < 2 or shared != sorted(assessment["assessed_shared_dependency_ids"]):
        if independence != "fail":
            independence = "incomplete"

    if all(r["evidence_status"] == "not_evaluated" for r in readers) and independence == "not_evaluated":
        return "not_evaluated", shared

    property_statuses = []
    for prop in profile["essential_properties"]:
        per_reader = []
        values = []
        for reader in readers:
            if reader["evidence_status"] == "fail":
                per_reader.append("fail")
                continue
            if reader["evidence_status"] != "pass":
                per_reader.append(reader["evidence_status"])
                continue
            observation = next(
                (o for o in reader["observations"] if o["property_id"] == prop["property_id"]),
                None,
            )
            if observation is None:
                per_reader.append("incomplete")
                continue
            if observation["status"] != "pass":
                per_reader.append(observation["status"])
                continue
            actual = observation["value"]
            if actual is None:
                per_reader.append("incomplete")
                continue
            matches = equal_value(
                prop["expected"], actual, prop["comparator"], prop["max_delta"]
            )
            per_reader.append("pass" if matches else "fail")
            if matches:
                values.append(actual)

        agreement = "pass"
        if len(values) < 2:
            agreement = "incomplete"
        elif prop["comparator"] == "integer_absolute_tolerance":
            if any(abs(values[0]["integer"] - item["integer"]) > prop["max_delta"] for item in values[1:]):
                agreement = "fail"
        elif any(item != values[0] for item in values[1:]):
            agreement = "fail"

        if agreement == "fail" or "fail" in per_reader:
            property_statuses.append("fail")
        elif all(status == "not_evaluated" for status in per_reader):
            property_statuses.append("not_evaluated")
        elif agreement != "pass" or any(status != "pass" for status in per_reader):
            property_statuses.append("incomplete")
        else:
            property_statuses.append("pass")

    reader_statuses = [reader["evidence_status"] for reader in readers]
    if independence == "fail" or "fail" in property_statuses or "fail" in reader_statuses:
        result = "fail"
    elif (
        independence != "pass"
        or any(status != "pass" for status in property_statuses)
        or any(status != "pass" for status in reader_statuses)
        or len(readers) < 2
    ):
        result = "incomplete"
    else:
        result = "pass"
    return result, shared


def observed_shared(readers):
    shared = set()
    for index, left in enumerate(readers):
        for right in readers[index + 1:]:
            shared.update(set(left["dependency_ids"]) & set(right["dependency_ids"]))
    return sorted(shared)


def main():
    path = Path(sys.argv[1])
    fixture = json.loads(path.read_text(encoding="utf-8"))
    case_ids = set()
    for case in fixture["cases"]:
        assert case["case_id"] not in case_ids, f"duplicate case: {case['case_id']}"
        case_ids.add(case["case_id"])
        actual, shared = evaluate(case)
        expected = case["expected"]
        if actual != expected["disposition"] or shared != expected["observed_shared_dependency_ids"]:
            raise SystemExit(
                f"FAIL {case['case_id']}: got {actual}/{shared}, "
                f"expected {expected['disposition']}/{expected['observed_shared_dependency_ids']}"
            )
    print(f"PASS independent semantic oracle: {len(case_ids)} cases")


if __name__ == "__main__":
    main()
