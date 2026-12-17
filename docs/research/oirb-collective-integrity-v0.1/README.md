# OIRB Collective Integrity — Symtropy Research Track v0.1

**Status:** Research specification and deterministic experiment design. No production simulator implementation is included in this change.

## Why Symtropy

Symtropy already provides deterministic physics replay primitives: ordered command frames and bitwise world snapshots. Those primitives are appropriate when an experiment includes embodied or physical dynamics.

OIRB's collective-cognition experiments need a different substrate: a deterministic discrete-event communication and evidence-propagation simulator. The physics replay API should not be stretched into an agent-network simulator.

## Research question

How do communication topology, source-lineage awareness, privacy/authority constraints and selective correction interact to affect collective discovery, false corroboration, diversity, recovery and information leakage?

The target is not maximal consensus. It is useful coordination with retained independent evidence and accountable disagreement.

## Files

- [v0.2 benchmark assurance and run-receipt validator](../oirb-collective-integrity-v0.2/README.md)

- [Specification](SPEC.md)
- [Scenario catalogue](SCENARIOS.jsonl)
- [Scenario schema](scenario.schema.json)

## Proposed module boundary

A future separate crate, tentatively `symtropy-epistemic-net`, should contain:
- deterministic logical-time event scheduler;
- topology and link model;
- agent knowledge-state model;
- typed message and permission envelope;
- origin/derivation dependency references;
- deterministic fault/adversary injection;
- trace and replay receipt;
- benchmark metric aggregation.

It should not depend on `symtropy-physics`. Embodied experiments may couple a network simulation to a separate physical simulation through explicit event bridges.

## Qualification

This is a design specification and fixture catalogue. It does not claim empirical results about people, deployed AI agents, or real-world networks. A future implementation must be validated against independent expected outcomes, pre-registered seeds, held-out topologies and external agent-harness traces.
