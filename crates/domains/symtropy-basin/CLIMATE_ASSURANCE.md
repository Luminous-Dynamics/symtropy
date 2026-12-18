# Climate accounting assurance in symtropy-basin

## Scope

The `climate_assurance` module is a unit-safe numerical accounting primitive for candidate net-removal estimates. It is intentionally separate from the existing basin simulator's `SoilState`, `WaterState`, and other dimensionless simulation state.

The routine accepts:

- project carbon-stock change and matched counterfactual carbon-stock change, both in metric tonnes of carbon (tC);
- incremental direct non-CO2 project GHG emissions (including methane and nitrous oxide where applicable), lifecycle emissions, leakage emissions, and displacement emissions, each in metric tonnes of carbon-dioxide equivalent (tCO2e);
- standard uncertainties for all six inputs; and
- an explicit 6x6 correlation matrix.

It computes:

\[
\Delta C_{\mathrm{additional}} = \Delta C_{\mathrm{project}} - \Delta C_{\mathrm{counterfactual}}
\]

\[
R_{\mathrm{candidate}} =
\frac{44}{12}\Delta C_{\mathrm{additional}}
- E_{\mathrm{site\ non-CO2}}
- E_{\mathrm{lifecycle}}
- E_{\mathrm{leakage}}
- E_{\mathrm{displacement}}
\]

The propagated variance is evaluated as \(a^T \Sigma a\), where the covariance matrix is derived from the six supplied standard uncertainties and correlations. The correlation matrix is checked for finiteness, symmetry, unit diagonal, bounded entries, and positive semidefiniteness. All tCO2e terms must use the same declared GWP assessment and time horizon; the caller is responsible for ensuring and recording that metadata because this numerical primitive does not infer or validate GWP conventions.

## Important accounting contract

All stock changes must use the same spatial boundary, carbon pools, depth convention, time window, and measurement basis. All four emission terms must be incremental to the same counterfactual and must not double-count one another.

The project-versus-counterfactual subtraction is explicit. The module does not infer additionality or decide whether the counterfactual is credible.

The independence matrix is available only as an explicit constructor. It is not silently substituted when covariance data are absent.

## What this module does not establish

A positive point estimate is returned as a **candidate** result only. It is not a verified removal, credit, certification, or probability-qualified lower bound.

The module does not:

- authenticate measurements, sensors, laboratories, or reviewers;
- establish additionality, causal attribution, leakage completeness, or displacement completeness;
- determine permanence, reversal liability, or monitoring duration;
- determine whether soil-carbon sampling is representative or use an appropriate equivalent-soil-mass method;
- determine whether lifecycle boundaries are complete;
- establish that a normal approximation is appropriate for the propagated uncertainty; or
- replace independent verification or applicable standards.

A downstream MRV system must bind the calculation to immutable evidence manifests, protocol versions, spatial and temporal boundaries, calibration records, and an independent review/attestation process.

## Tests

Run:

```bash
cargo test --locked -p symtropy-basin
```

The unit tests cover the carbon-to-CO2 conversion, project-minus-counterfactual accounting, separate direct non-CO2 GHG deductions, candidate sign, independent uncertainty propagation, correlated error cancellation, invalid/non-PSD correlation matrices, and non-finite or negative inputs. A compile-fail doctest also verifies that `TonnesCarbon` cannot be assigned to `TonnesCo2e`.

## Intended architecture

- `symtropy-basin` owns basin/landscape domain models and this numerical assurance primitive.
- `symtropy-basin`'s existing simulated state variables remain explicitly distinct from measured environmental data.
- A future ingestion layer should preserve measurement provenance, calibration, licensing, units, spatial support, and temporal support.
- Mycelix can later provide authenticated provenance and attestations; this crate must not pretend to implement that trust layer.
- Symtropy simulation outputs remain simulated evidence, not field observations.
