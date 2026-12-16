# Dated EPREL comparator snapshots and source correction

**Retrieval date:** 16 December 2026  
**Maturity:** registry/source-reference snapshot, not independent physical testing.

## Why source revision is part of the benchmark

The EU EPREL page for Fairphone FP6 states that the supplier corrected the information on **15 July 2026**. The currently displayed entry reports repairability index **4.16**. The original Fairphone June 2025 product information sheet reported **4.77**. We retain both records but use the corrected EPREL page as the current comparison baseline; the historical sheet must not silently overwrite the correction. This is a concrete reason to preserve retrieval date, exact model/SKU, source revision, correction date, and evidence class for every competitor field.

The current EPREL reference records used in this research are:

| Model | Battery cycles | Drops without defect | IP | OS update duration | Repairability |
|---|---:|---:|---|---:|---|
| Fairphone 5 (FP5) | 1,300 | 300 | IP55 | 8 years | Class A; index 4.37 |
| Fairphone Gen 6 (FP6) | 1,000 | 300 | IP55 | 8 years | Class A; current index 4.16 |

The FP5 was no longer being placed on the EU market after 9 February 2026, although remaining stock may still be sold. FP6's current EPREL record identifies its supplier correction date. These entries are supplier-submitted regulatory-registry data, not independent laboratory repetitions.

## Regulatory floor versus competitive targets

The European Commission states that applicable smartphone ecodesign requirements include at least **800 battery cycles while retaining 80% of initial capacity**, spare-parts availability and delivery timeframes, at least five years of OS upgrades after the last unit's placement on the market, and non-discriminatory access for professional repairers to software/firmware needed for replacement. EU Class A durability guidance for non-foldable smartphones cites 270 falls. The EU repairability class is a composite index; Class A begins at 4.00 and considers disassembly depth, fasteners, tools, spare parts, software update duration and repair information.

Therefore the proposed Luminous targets are intentionally above the published FP5/FP6 comparison set:
- 1,500 cycles to at least 80% rated capacity; 1,800 stretch.
- 360 standardized drops without defect; 450 stretch.
- IP68 only with explicitly declared depth/time/conditions and per-unit post-service qualification.
- EU repairability class A (index at least 4.00), with 4.50 stretch.
- Ten-year component-complete security-support strategy, not just a top-level Android promise.

The battery/drop/repairability values must only be compared under the exact applicable procedures and product configurations. The numeric targets remain hypotheses until measured.

## Source-capture rule

For every competitive result:
1. Pin manufacturer, model, SKU/GTIN, region and exact configuration.
2. Record retrieval date, source URL, source record ID, correction/supersession state and evidence class.
3. Preserve the exact field definition, unit and test method.
4. Archive the source representation and digest when rights and access permit; if not archived, mark it as live-reference-only and do not pretend to have a stable byte snapshot.
5. Retain old values as historical records; do not silently rewrite the benchmark after a source correction.
6. Distinguish a registry entry or manufacturer declaration from independent measured evidence.

## Related sources

- European Commission smartphone ecodesign and energy-label information: https://energy-efficient-products.ec.europa.eu/product-list/smartphones-and-tablets_en
- Fairphone 5 EPREL record 2378858: https://eprel.ec.europa.eu/screen/product/smartphonestablets20231669/2378858
- Fairphone 6 EPREL record 2372958: https://eprel.ec.europa.eu/screen/product/smartphonestablets20231669/2372958
- Historical Fairphone 6 product information sheet: https://www.fairphone.com/wp-content/uploads/2025/06/Energy-Label-Product-Information-Sheet-2372958_en.pdf
- European Commission repairability information in EPREL (1 December 2026): https://energy-efficient-products.ec.europa.eu/news/repairability-information-eprel-which-information-can-you-find-2026-12-01_en

## Claim ceiling

This is a dated research comparator assembled from EPREL and supplier product information. It does not independently measure battery life, drop performance, ingress, repair time or security maintenance, and it is not a certification.
