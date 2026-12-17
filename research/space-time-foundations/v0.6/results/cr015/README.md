# CR-015 result bundle (compressed CSVs)

CSV outputs are stored as gzip-compressed files to keep the repository lightweight. Decompress with: gzip -dk *.csv.gz

- cr015_adversarial_metrics.csv.gz: aggregate feature-set coverage and negative compatibility.
- cr015_adversarial_cardinality_metrics.csv.gz: N=128 and N=256 breakdown.
- cr015_adversarial_strata.csv.gz: per-dimension, cardinality and family breakdown.
- cr015_split_manifest.csv.gz: seed and split manifest.
- cr015_paper_summary.csv.gz: analytic and simulated path-spectrum aggregate curves.
- cr015_path_spectrum_mimic.csv.gz: exact histogram-mimic observables.
- cr015_receipt.json.gz: method, limitations, source hash and output digests.

The complete per-instance detail CSV is preserved in the local v0.8.0 release but omitted from this GitHub review slice. The local archive carries the full uncompressed source and a complete SHA-256 manifest. The challenge families are known; only instance seeds are held out.
