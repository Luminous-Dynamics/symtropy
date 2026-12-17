# Sparse multimodal hypothesis storage budget — 0.1

## Purpose

Estimate the storage consequences of preserving additional motion hypotheses only for ambiguous pixels. The primary G-buffer path already stores the dominant surface; this experiment counts *extra* hypotheses beyond that primary record.

## Layout model

- One hypothesis record: 56 bytes (u64 surface identity, f64 prior, 2D residual mean, symmetric 2D covariance).
- One active-pixel index: 4 bytes.
- Active-pixel bitmap: 1 bit per output pixel.
- Dense baseline: allocate K extra hypothesis records at every pixel.
- Sparse proposal: bitmap plus a 32-bit pixel index and K extra records only for active/ambiguous pixels.

This is a reference-layout accounting model, not a GPU allocation lower bound. The 56-byte record reflects the current CPU f64 model; a WGSL/GPU record may be packed differently. The estimate excludes tile-local offsets, alignment/padding, atomic append counters, scan scratch, history buffers, mode fitting, synchronization and allocator fragmentation.

## Selected estimates

| Resolution | Ambiguous pixels | Extra modes / active pixel | Dense extra storage | Sparse estimate | Reduction |
|---|---:|---:|---:|---:|---:|
| 1080p | 5% | 1 | 110.74 MiB | 6.18 MiB | 94.42% |
| 1080p | 10% | 2 | 221.48 MiB | 23.19 MiB | 89.53% |
| 1440p | 5% | 1 | 196.88 MiB | 10.99 MiB | 94.42% |
| 1440p | 10% | 2 | 393.75 MiB | 41.22 MiB | 89.53% |
| 4K | 5% | 2 | 885.94 MiB | 46.87 MiB | 94.71% |
| 4K | 10% | 2 | 885.94 MiB | 92.75 MiB | 89.53% |

The complete 36-row GCC/Clang-parity CSV is checked in alongside the C++ calculator.

## Design consequence

The GPU path should not allocate one std::vector-like header or one fixed maximum candidate array per pixel. The first implementation should test:

1. Existing primary surface path remains unchanged.
2. A compact ambiguity bitmap identifies pixels requiring extra hypotheses.
3. Tile-local append/compact buffers store extra modes only for active pixels.
4. Each hypothesis stores a stable contributor identity and canonical anchor; candidates with different identities are never averaged into one mode.
5. Overflow beyond the configured capacity of 16 hypotheses is explicit and uses a conservative fallback.
6. A later pass compacts into contiguous per-tile ranges for cache-friendly scoring.

## Proposed storage targets (not achieved)

- At 1080p, 10% ambiguous pixels and two extra modes: <=24 MiB metadata and scratch target.
- At 1440p, same ambiguity/mode count: <=48 MiB target.
- At 4K, same ambiguity/mode count: <=96 MiB target.
- No silent candidate drop; overflow and fallback counts must be zero on the qualified in-budget scenes.
- Measure bytes transferred per frame and p95/p99 append/compact/score times.

## Qualification gap

The calculator establishes only the raw reference-layout estimate. The renderer experiment must measure actual GPU allocation, tile append/compaction overhead, VRAM residency, bandwidth and frame-time tails. The sparse representation is useful only if ambiguity detection and candidate generation are cheaper than the temporal error it prevents.
