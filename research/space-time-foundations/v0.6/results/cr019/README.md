# CR-019 result bundle

The PR review slice carries summary tables, diagnostics, paired contrasts and a compact receipt. Complete per-causet interval details and the 288-row split manifest remain in the local v0.11.0 archive.

- cr019_dimension_summary.csv.gz: median/mean/SD of local MM and midpoint estimates.
- cr019_sampling_diagnostics.csv.gz: theoretical target and observed relation fractions, Kendall tau and copula/tail parameters.
- cr019_paired_contrasts.csv.gz: family-minus-Gaussian paired bootstrap contrasts with causet as the sampling unit.
- cr019_receipt.json: method, claim boundaries, source hash, and digests of every CSV output.
- cr019_split_manifest.csv.gz: available only in the full local package.

All examples are positive 1+1D conformal-volume controls, not non-manifoldlike negative posets. See CR019_ARCHIMEDEAN_COPULA_FAMILY_BATTERY.md.
