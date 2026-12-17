# AURORA GitHub Review Snapshot — 2026-12-17

Targeted exact-head review; not a complete repository audit. Queued, skipped, cancelled, missing and pending checks are not passes. Green software/reference workflows are not physical qualification.

## Main repository heads observed

- Symtropy main: `c7db32206eaab58ed2d1ae3c402323e63c343595`.
- Mycelix main: `8bdc771d621704444f41a5c910ca738ed1fe10e1`.
- Symthaea main: `aeca088ea69ec4daf3fe372ba275c09cbcc33d89`.
- Spark Engine main: `d5fc8f339473d1875bb523120947be972119aeef`.

## Symtropy exact-head review

| PR | Exact head | Base | Observed checks / status | AURORA interpretation |
|---|---|---|---|---|
| #4301 ECLSS supportability | `d996948b643a7a5d1e77f2a680c29c2641f59ef0` | main `30cdd574...` | Windows, Ubuntu, macOS and `validate-corpus` success; mergeable=true; draft | Primary ECLSS supportability reference. 142 selected source-bounded component rows, 41 crew R&R task estimates, 30 synthetic cases and 13 maintenance-admissibility cases are not raw full MADS history or qualified AURORA ECLSS. |
| #1736 space-economy reference suite | `865076e9cf48d50e2414042e262b4f97bfb4edc0` | main `c7db3220...` | mergeable=true; platform tests, corpus and three reference jobs queued | Current main merged via two-parent commit; overlapping workflow/main.rs paths retain stricter branch validators. Exact-head checks are not green. |
| #8157 Mars oxygen comparison | `2e415361a293af5ccb2dd4c0273aeabf58f0cf38` | feature base `bae51a30...` | reference and validate-corpus success; mergeable=false | Exact-head synthetic/reference evidence, but stale/dirty stack dependency needs reconciliation. Not a global technology winner. |
| #8155 MOXIE/SOXE operating points | `63c6c56cc2673acf579c11499a5cacda35707c48` | parent `865076e9...` | reference and validate-corpus queued; mergeable=true | Shared E0597 fixture correction and current main included. New exact-head results pending. |
| #8149 source-separated Mars CO2/SOXE | `08a044ea80a98cf9bb8c339e256e9544aafa43df` | parent `865076e9...` | reference and validate-corpus queued; mergeable=true | Shared E0597 fixture correction and current main included. New exact-head results pending. |
| #8166 robotics-first commissioning | `cd064e6c5446ca2976fcbfb222270179d54e5ff2` | main `16e823ac...` | Ubuntu and Windows success; macOS cancelled; human-arrival reference and reference-contract success; mergeable=true | Partial platform evidence; cancelled macOS is not pass. |
| #8173 repair/local manufacturing | `4d5fddfb6aba2956222608bd72848357aa8e35d5` | main `16e823ac...` | Prior head `9c6037a0...` failed at `cargo fmt --check` only; formatting-only correction pushed; four new exact-head checks queued | Compose repair/qualification route only after new exact-head results pass. |
| #8190 AURORA integration | `4adcea5a7cbf48157dcb5a593121a13b69bc5bea` | main `c7db3220...` | mergeable=true; draft; Ubuntu, Windows, macOS and focused validate queued | Mission registry, requirements, M0 acceptance, owner map, ECLSS binding/SOTA protocol and cross-system evidence/autonomy binding included. |

### Shared Rust lifetime correction

The duplicate-capability fixture in `tools/space-economy-bench/examples/industrial_closure_reference.rs` borrowed a function-local array where `Portfolio.capabilities` requires a `'static` slice (E0597). The parent now uses `static DUPLICATE_CAPABILITIES`. The correction is in #1736 and both #8155/#8149 child branches via explicit two-parent merges. New exact-head child checks are queued and remain the acceptance gate.

## Mycelix exact-head review

| PR | Exact head | Status | AURORA use and limit |
|---|---|---|---|
| #7000 OIRB evidence independence | `0c2b23ccaa119ec174b3e6d7a27a0fea119a00fa` | mergeable=true; changes and format queued; 25 Rust tests authored, not claimed executed | Claim digest, canonical origins and independence bounds. Production cryptographic OriginVerifier and Knowledge hApp `get_truth` integration remain unimplemented. |
| #6993 temporal manufacturing capacity | `a704c6fe9a0dda05bb374b6fe618ab4b947f1430` | D6S qualification failed; other listed jobs skipped; draft | Snapshot arithmetic only; no authenticated reservation or distributed lock. 20 tests authored but not run. |
| #7011 evidence-bearing manufacturing feasibility | `f332b52db36dede05d60bb79d06fc83e74cf596e` | D6S qualification failed; other jobs skipped; draft | Seven-dimension fail-closed schema, not wired into `run_mrp`; 20 tests authored but not run. |
| #7005 scoped manufacturing CI | `f89c964d699af24883de67226f9765d33e3f037c` | all returned jobs skipped | Does not yet establish that the D6S workflow path fix passed. |

## Symthaea exact-head review

| PR | Exact head | Status | AURORA use and limit |
|---|---|---|---|
| #1102 evidence-bound SystemStateGraph | `7242195e5dbb708f4a4528bab27e5bd3d7c76a43` | many checks skipped/cancelled; mergeable=false | Typed observations, currentness, provenance and dependency traversal; not physical truth or execution authority. |
| #2688 durable state identity | `b3ce8313947a05b941baad1b8c39f2788cffc956` | checks skipped/cancelled; mergeable=true | Environment-qualified references and revision coordinates; not content commitment or physical truth. |
| #2043 safe active diagnosis | `ffb445eb0fd4dea043435aafaee3745abfdaa55e` | checks skipped/cancelled; mergeable=false | Symbolic worst-case safe-probe planner; not a POMDP or hardware controller. |

## AURORA non-duplication rules

- Symtropy owns ECLSS, repair, orbital servicing, fluid/thermofluid and physical model domains.
- Mycelix owns identity, authority and evidence provenance/independence; an evidence receipt is not sensor calibration or physical truth.
- Symthaea can propose bounded plans and diagnostics; it cannot self-authorize physical action.
- Sol-Atlas owns spatial representation; a visualization is not engineering acceptance.
- Spark remains experimental energy research; no operational propulsion credit is assigned.
- AURORA owns mission profiles, mission requirements, dependency composition, interface/verification crosswalk and mission-level evidence aggregation only.

## Revalidation rules

1. Re-fetch every PR head SHA, base SHA, patches and check runs before promotion.
2. Child branches must include the exact parent dependency SHA used by their tests.
3. Queued, skipped, cancelled, missing and failed checks are not passes.
4. A draft PR is not an accepted design.
5. A green software/reference workflow does not establish physical, orbital, human-rating or mission feasibility.
