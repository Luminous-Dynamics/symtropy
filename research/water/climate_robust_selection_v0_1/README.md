# Climate-robust treatment-train selection — v0.1

Preregistration and machine-readable benchmark manifest for Symtropy #8239 under parent #4958.

This first PR is documentation/contract only. The local T0 Python reference oracle and synthetic tests are available as a separately linked research artifact; they are not yet ported into the repository or claimed as CI-qualified.

Quality authority remains Mycelix #6100. Water/material/energy/residual closure remains Symtropy #2152. No release/potability or physical qualification authority is created.

The T0 contract requires full scenario coverage, exact source/climate/use/jurisdiction/configuration binding, conservative bounds, hard service/resource/operability limits, one-currency comparison, evidence-class compatibility and a separate quality gate.

Standards and jurisdiction status is tracked in `STANDARDS_AND_JURISDICTION_WATCH.csv`. The SANS 241 edition is deliberately left unresolved until the authoritative licensed SABS catalogue and effective status are confirmed; no numeric limits are frozen in this preregistration.

The existing Symtropy #4978 / draft PR #4962 `tools/water-service-t0` crate owns the shared 23-case Rust water-service evaluator. The Python selector in the separate research package is a selection-semantics reference only; production selection should compose with that Rust package rather than create another general-purpose T0 evaluator. The T0 service-volume field is an engineering lower bound, not a measured or quality-qualified product-water amount.
