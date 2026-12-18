---
title: Composite Evidence Claim Benchmarks
version: 0.1
status: proposed
date: 2026-12-18
---

# Composite Claim Graph Benchmarks v0.1

## Frozen graph classes

Positive:
- all named requirements linked to unique receipts with passing evidence policies.

Unassessed:
- one missing required link;
- one link references an unavailable receipt;
- multiple requirements where one is supported and one unassessed.

Negative:
- one linked receipt fails metric/unit/origin/coverage/time/calibration/source policy;
- one known failure plus one missing link;
- duplicate requirement identifiers;
- duplicate evidence IDs in the receipt set;
- duplicate links for one requirement;
- dangling link to an undeclared requirement.

## Acceptance targets

- 100% expected graph-level classification.
- Zero composite claims marked SUPPORTED when any required receipt is missing or fails.
- Zero duplicate or dangling graph links silently discarded.
- 100% deterministic per-requirement traces for the same claim, links and receipts.
- No composite confidence score or implicit evidence fusion.

The v0.1 code has eight graph-level unit tests. Broader property-based graph generation, multi-source statistical fusion and calibration are future benchmarks.
