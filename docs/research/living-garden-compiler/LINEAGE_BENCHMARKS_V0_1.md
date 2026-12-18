---
title: Evidence Lineage Benchmarks
version: 0.1
status: proposed-targets
date: 2026-12-18
---

# Evidence Lineage Benchmarks v0.1

These are acceptance targets, not achieved results. The implementation currently has unit tests for supported roots, complete derived chains, absent lineage, missing parents, failed and unverified ancestors, metric/unit mismatch, malformed method digest, duplicate inputs, unexpected root derivations, claim integration, cycles and excessive depth. A successful CI run on the exact new commit is still required.

## Benchmark dimensions

| Dimension | Test design | Target |
|---|---|---:|
| False-supported rate | Adversarial invalid or incomplete derivation graphs | 0 / 10,000 |
| Valid-chain acceptance | Complete, well-formed DAGs with valid input policies | 100% |
| Cycle detection | Self-cycles and multi-node cycles, including permuted order | 100% |
| Dangling parent behavior | Missing parent receipt | 100% UNASSESSED |
| Known-invalid parent behavior | Metric/unit/origin/integrity/policy failures | 100% NOT_SUPPORTED |
| Missing-data behavior | Missing timestamp, agent, method, version, digest, source or uncertainty when required | 100% UNASSESSED |
| Determinism | Permute receipt and derivation ordering | 100% same states/reasons |
| Duplicate detection | Duplicate IDs, links and input references | 100% rejected |
| Depth safety | Dependency depth 256 vs 257 | 256 accepted when otherwise valid; 257 explicitly rejected |
| Runtime | 10,000 nodes / 30,000 edges on a recorded CI runner | p95 under 100 ms (provisional) |
| Memory | Same graph, measured resident memory | Record baseline first; set a budget after measurement |

## Required adversarial corpus

Generate deterministic graphs with:
- chains, trees, diamonds and broad fan-in/fan-out;
- shared parents and repeated ancestor reuse;
- isolated valid and invalid components;
- missing parent IDs and missing derivation records;
- unverified and failed source-integrity states at every depth;
- malformed method/software/parameter digests;
- mismatched metric, unit and allowed origin in parent policies;
- invalid completeness, time-window, spatial coverage and calibration requirements;
- cycles of length one through at least ten;
- duplicate receipts, duplicate output derivations and duplicate parent links;
- permutations of input ordering;
- deep chains at and beyond the recursion bound.

Use a separately implemented reference evaluator to label graph structure and state propagation. The Rust implementation must not generate its own expected results. Freeze minimized counterexamples as regression fixtures with their generator seed and exact fixture digest.

## Reporting rules

- Report false SUPPORTED separately from false UNASSESSED; they have different risk.
- Never report one aggregate accuracy score that allows a false-supported result to be hidden by many easy true cases.
- Report counts by failure class, graph shape, depth, and missing/invalid evidence category.
- Report test commit SHA, Rust toolchain, machine/runner class, corpus seed, node/edge counts and fixture hash.
- Runtime is not a correctness substitute. The false-supported gate is a release blocker.
- A green synthetic graph benchmark does not validate the physical measurements, scientific formula, or agent identity.

## Comparative baselines

Compare LGC against:
1. an untyped provenance DAG that checks only parent IDs;
2. a typed but non-recursive evidence-link checker;
3. the LGC graph evaluator with recursive ancestor qualification;
4. a PROV-DM/PROV-O-shaped reference implementation.

The decisive differentiator is not whether LGC can draw a lineage graph. It is whether the system can refuse to support a derived ecological or resource claim when an ancestor is missing, integrity-failed, semantically mismatched or itself unsupported.

## Next scientific benchmark: derivation correctness

Graph validity does not establish formula correctness. For a formula such as litres per kilogram, the next test layer must independently recompute the derived metric from frozen parent receipts and verify:
- dimensional consistency;
- exact time and spatial boundary match;
- numerator/denominator definitions;
- propagation of uncertainty and covariance assumptions;
- treatment of zero or near-zero denominators;
- rounding and unit conversion;
- output artifact digest binding.

A future derived-claim may be SUPPORTED only after both the provenance graph and method-specific calculation contract pass.
