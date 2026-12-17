# Symtropy Space-Time Foundations v0.11.0

- Adds CR-019 matched-Kendall Gaussian, Student-t(3), Clayton-90, Gumbel-90 and Frank-90 conformal-volume controls.
- 16 paired causets per target/family, N=512, 288 causets total and 1,440 interval-band summaries.
- Uses common latent uniforms within target/replicate, causet-level bootstrap contrasts and explicit same-/opposite-tail coefficients.
- In the d=4 global-order target, Frank and Student-t controls show the largest local MM/midpoint shifts from Gaussian; Gumbel is moderate; Clayton is not clearly separated in this sample.
- All five CSV outputs and the 288-row manifest independently replayed byte-identically.
- Full Python suite: 65/65 tests; byte-compilation passes.
- RFC 0011 proposes Reid reproduction, expanded copula families, boundary/completeness analysis, order-plus-volume identifiability, and independent software parity.
- No PyCauset matched-matrix result, Rust validation or physical-spacetime claim is made.
