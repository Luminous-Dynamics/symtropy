# QCD-topological dark-energy closure oracle v0.1

A dependency-free Rust reference that implements the **published phenomenological FLRW equations** for the QCD-topological dark-energy model and checks their algebraic and conservation-law closure.

It does **not** derive the proposed QCD vacuum response, solve QCD, fit cosmological data, or establish that dark energy is caused by the strong interaction.

## What is implemented

For a flat homogeneous background, define

    beta(z) = A_q / (1 + exp((z-z_q)/Delta_zq))
    A_q = 1 + exp((-1-z_q)/Delta_zq)

so that beta(-1)=1 and beta(z) tends to zero at early times. With

    E_std(z)^2 = Omega_m (1+z)^3 + Omega_r (1+z)^4
    q = H_bar/H_0 = (1-Omega_m-Omega_r)/beta(0)

the positive solution of the modified first Friedmann equation is

    E(z) = q beta(z)/2 + sqrt((q beta(z)/2)^2 + E_std(z)^2)
    H(z) = H_0 E(z)

This is the model's stated equation

    H^2 = (8 pi G / 3) rho_t + H_bar H beta(z).

The oracle differentiates E analytically, derives the effective pressure from the second Friedmann equation, computes the effective equation of state, and checks

    d rho_DE / dz = 3 (rho_DE + p_DE)/(1+z).

It also reports the adiabatic diagnostic used by the proposal,

    |dot(H)| / (H_bar H),

rather than silently assuming it is small. The proposal requires this ratio to be much less than one for the unsuppressed linear-H expression to apply.

## Executed fiducial fixture

The parameter choice H0=67.75 km s^-1 Mpc^-1, Omega_m=0.30, Omega_r=9e-5, z_q=1, Delta_zq=1 mirrors the illustrative background parameters used in the cosmology paper's figure discussion; it is **not** a posterior best fit.

For this fixture, the oracle obtains:

- beta(0) = 0.8299965984;
- H_bar/H0 = 0.8432685162;
- H_bar = 57.13144 km s^-1 Mpc^-1;
- present w_DE = -0.90706;
- present adiabatic ratio |dot(H)|/(H_bar H) = 0.64956.

The last value is not "much less than one": it makes the paper's own statement that the adiabatic condition is only marginally satisfied today quantitatively visible for this fiducial parameter point. The ratio grows at earlier redshift and falls toward zero in the de Sitter future.

Dimensional matching of this fitted H_bar to

    H_bar = c_H Lambda_QCD^3 / (3 Mbar_Pl^2)

gives c_H approximately 0.02168 for Lambda_QCD=100 MeV and c_H approximately 0.00441 for 170 MeV. These are **inferred coefficients**, not first-principles predictions. The comparison is highly scale-sensitive because of the cubic power of Lambda_QCD.

## Test contract

The Rust tests cover:

- switch normalization at the de Sitter boundary and monotonic early-time suppression;
- present-day H(0)=H0 closure;
- recovery of H -> H_bar and w_DE -> -1 in the de Sitter limit;
- analytic dH/dz against independent finite differences;
- the modified first Friedmann equation over a redshift grid;
- effective dark-energy continuity using the second Friedmann equation;
- explicit reporting of the adiabatic ratio;
- sensitivity of inferred c_H to the chosen QCD scale;
- fail-closed validation of invalid parameters and redshifts.

## Geometry-agnostic 2D U(1) topological-charge control

The separate topology module builds a periodic triangulated 2-torus and a smooth unit-flux compact U(1) link configuration. It computes the first Chern number directly from principal plaquette holonomies:

    Q = sum_faces Arg(U_face) / (2 pi)

The fixture has Q=1. Tests verify:
- integer charge quantization on a closed oriented complex;
- invariance under arbitrary finite vertex gauge phases;
- sign reversal under global orientation reversal;
- zero charge for the trivial connection;
- fail-closed rejection of open or inconsistently oriented complexes.

This uses only orientation, incidence and U(1) link phases. It does not require a metric, coordinates in the charge definition, or a spacetime interpretation. It is a finite 2D topological gauge control, not a 4D SU(3) topological susceptibility or a QCD vacuum-energy calculation.

## Critical boundaries

This code starts **after** the central QCD hypothesis has been assumed. In particular, it takes the phenomenological term rho_DE ~ c_H Lambda_QCD^3 H and the switch beta(z) as inputs. It cannot validate the central claim that a topological QCD vacuum contribution on a realistic cosmological geometry is linear in H.

The following remain unimplemented and unproven:

- a first-principles four-dimensional QCD calculation on de Sitter S^4 or an FLRW background;
- a derivation of the linear-H term rather than a conventional H^2 curvature response;
- a first-principles derivation of the two-parameter switch beta(z);
- a resolution of the Minkowski-vacuum subtraction / gravitational-renormalisation question;
- perturbation, growth, lensing, CMB, BAO and supernova likelihoods;
- comparison of posterior predictive performance on held-out observables;
- a non-spacetime-first or relational derivation of the cosmological response.

## Prior art and source papers

- Van Waerbeke & Zhitnitsky, *DESI results and dark energy from QCD topological sectors*, Phys. Rev. D 114, 103509 (2026), [arXiv:2506.14182](https://arxiv.org/abs/2506.14182), [DOI: 10.1103/16mj-vjg9](https://doi.org/10.1103/16mj-vjg9).
- Lee, van de Bruck, Di Valentino, Van Waerbeke & Zhitnitsky, *Evolving Dark Energy Is Vacuum Energy After All*, ApJ 1012, 172 (2026), [arXiv:2606.20036](https://arxiv.org/abs/2606.20036), [DOI: 10.3847/1538-4357/aeb9cc](https://doi.org/10.3847/1538-4357/aeb9cc).
- The authors' [QCD cosmology Q&A](https://www.qcd-cosmology.org/q-and-a/) explicitly describes the four-dimensional FLRW calculation as an open first-principles challenge and notes that the reason the Minkowski vacuum contribution does not gravitate remains open.

## Run

    cargo +1.96.0 fmt --manifest-path research/qcd-de-closure-v0.1/Cargo.toml -- --check
    cargo +1.96.0 test --locked --manifest-path research/qcd-de-closure-v0.1/Cargo.toml
    cargo +1.96.0 clippy --locked --manifest-path research/qcd-de-closure-v0.1/Cargo.toml --all-targets -- -D warnings
