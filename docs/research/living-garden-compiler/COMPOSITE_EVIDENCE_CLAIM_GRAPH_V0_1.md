---
title: Composite Evidence Claim Graph
version: 0.1
status: prototype-contract
date: 2026-12-18
---

# Composite Evidence Claim Graph v0.1

## Purpose

Real landscape claims depend on multiple different measurements. A water-efficiency statement, for example, may require measured edible harvest and metered irrigation volume over a matching interval. A pollinator-service statement may require a qualified transect, observation effort, site/season context and species observations.

The claim graph makes those dependencies explicit. Every named requirement links to one evidence receipt. The receipt is independently qualified against its metric, unit, source, coverage, time, samples, calibration and uncertainty policy.

## Decision semantics

- SUPPORTED: every required evidence link exists and every receipt satisfies its policy.
- NOT_SUPPORTED: at least one linked receipt contradicts its policy or has known insufficient evidence.
- UNASSESSED: a required link or receipt is missing and no known requirement has failed.
- NOT_SUPPORTED dominates UNASSESSED when both occur.
- Duplicate requirement IDs, duplicate receipt IDs, multiple links for one requirement and links to undeclared requirements are malformed claim graphs and return errors.

There is no composite confidence score. The result preserves a per-requirement assessment and reason list.

## Explicit v0.1 limitation

One receipt per requirement is supported. This is intentionally not a sensor-fusion algorithm. A future multi-receipt requirement needs explicit rules for:
- spatial coverage union and overlap;
- time alignment and missing-not-at-random observations;
- sensor correlation and common-mode failures;
- aggregation statistic and measurement model;
- uncertainty propagation and interval coverage;
- conflicting data and source precedence.

Until those semantics are specified and benchmarked, the evaluator abstains rather than pretending multiple receipts are independent or additive.

## Example: water productivity claim

A claim requirement can request:
- edible harvest mass in kg, measured at harvest, site frame and season interval, with crop and harvest-part provenance;
- supplemental irrigation in L, from a metered zone, with the same time interval and declared growing-area boundary.

Both receipts must pass their individual policies. The calculation of L/kg belongs to a derived metric stage whose formula, source receipt IDs, units and uncertainty propagation must themselves be recorded. The composite graph only verifies that the declared source requirements are supported.

## Test contract

The tests verify:
- all requirements linked to supported receipts produce SUPPORTED;
- missing link or missing receipt yields UNASSESSED;
- a failed receipt dominates another missing receipt;
- duplicate receipt, duplicate requirement, duplicate link and dangling requirement are rejected.
