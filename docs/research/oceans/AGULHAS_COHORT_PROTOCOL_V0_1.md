# Agulhas observation cohort v0.1

This document defines a machine-readable contract, not a populated scientific
dataset. The accompanying schema and empty template contain no claims that
candidate observations have been downloaded, licensed, quality-controlled, or
shown to be independent.

## Evidence classes

- Direct observation: instrument/product measurement with a declared support
  and quality-control state.
- Derived observation: an estimate computed from observations through a
  documented method (for example, eSQG vertical-velocity reconstruction from
  SWOT SSH). It is not a direct measurement.
- Model analysis: a model state constrained by observations.
- Reanalysis: a retrospective model/data-assimilation product.
- Operational forecast: a forecast product with initialization and forcing
  ancestry.
- Synthetic fixture: generated test data only.

## Independence is a property to establish, not a default

A candidate blind holdout must be screened for training, tuning, assimilation,
benchmark-selection and shared-product dependencies. Unknown ancestry remains
unknown. Operational products are valuable diagnostics but are not relabeled
as blind truth because they are current or high resolution.

Drifter tracks must be grouped by deployment/trajectory/event before splitting.
Splitting trajectory segments independently can leak the same physical
realization across train and test.

## Observation operators

Each comparison must record spatial footprint, temporal sampling or averaging,
vertical support, variable definition, unit conversion, preprocessing, and
representativeness treatment. Grid spacing is not automatically effective
resolution. A profile, swath, point sample, grid-cell mean, and time average are
different observation operators.

## Derived Agulhas vertical velocity

A recent study reconstructed vertical velocity down to 1,000 m from SWOT SSH
using an effective surface quasi-geostrophic framework. Its reported correlation
against INALT60 is a paper result and not an independent Symtropy validation.
The manifest requires derivation method, assumptions, parameters, sensitivity
cases, and lineage. The eSQG reconstruction must be evaluated as a derived
quantity and not treated as direct satellite observation.

Reference:
https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2025GL120831

## Candidate data sources (availability/lineage pending)

- MIMS / SADCO: South African marine observations; inspect actual records,
  QC, licence, coverage, and provenance rather than relying on archive totals.
- Argo: preserve real-time versus delayed-mode QC status and GDAC snapshot.
- SWOT / AVISO: record product level, release/version, swath and filtering
  support, and processing lineage.
- Satellite SST and conventional altimetry: record product family, resolution,
  temporal support, and retrieval version.
- Drifters, moorings, ADCP and gliders: retain platform, deployment and
  trajectory identifiers.
- Copernicus / NOAA: classify operational analyses, reanalyses and forecasts
  separately and document assimilation/forcing ancestry.

No data should be redistributed until licence and access conditions are checked.
