# Cislunar CR3BP angles-only observability reconstruction

This benchmark is a paper-parameter reconstruction of the Earth–Moon CR3BP experiments in López, Kulik & McMahon, *Observability Considerations for Cislunar Angles-Only Relative Navigation*:

https://hanspeterschaub.info/Papers/Lopez2026.pdf

It uses the paper's published mass parameter, canonical units, two initial observer states, target-minus-observer relative states, orbit periods, Jacobi constants, measurement cadence, angular noise and sliding-window settings.

**Reconstruction boundary:** this is not exact replay of the JPL periodic-orbit database or hidden author software. The state conditions are copied from the paper's Table 2/3 and the target initial state is formed as observer + published relative state. The benchmark must retain this distinction.

## What is tested

- CR3BP state equations in normalized rotating-frame coordinates.
- Analytic 6×6 variational Jacobian and integrated state-transition matrix (STM).
- RK4 fixed-step propagation with 20 substeps per measurement interval.
- Independent state/STM challenger using SciPy DOP853 and NumPy/LAPACK.
- Jacobi-constant preservation and period closure for both observer and target.
- Windowed azimuth/elevation sensitivity to the six-dimensional initial relative state, measured in the instantaneous observer Moon-centred inertial RTN frame (R radial from Moon to observer, N osculating orbital-plane normal, T completing the right-handed triad).
- RTN frame construction transforms the rotating-frame observer velocity to Moon-centred inertial velocity using the Earth-Moon rotation rate before forming angular momentum.
- Position/velocity state metric based on the mean relative geometry rate.
- Direct one-sided Jacobi SVD of the whitened sensitivity matrix; the Gramian is never eigendecomposed.

**Crucial window semantics:** the STM is reset to identity at every sliding-window reference epoch. For a reference epoch at sample index *k*, the window contains measurements at *k+1, …, k+W* (the next W measurements), not the measurement at *k* that already informed the current belief. The receipt records the reference epoch and the first/last included measurement indices separately. Carrying one STM from orbit epoch zero through the whole orbit would answer a different question and inflate the later-window sensitivities.

The numerical-rank threshold is the standard relative SVD threshold `max(m,n) · eps · sigma_max`, with the fixture multiplier explicitly set to 1.0. This avoids an extra ad hoc rank multiplier. The rank is a numerical classification under this declared tolerance, not a mission observability threshold.

## Paper-parameter controls

| Family | Period (TU) | Jacobi constant | W=3 rank-deficient windows | W=4 | W=5 |
|---|---:|---:|---:|---:|---:|
| Northern butterfly | 5.173114 | 3.0501307061 | 0 / 100 | 0 / 100 | 0 / 100 |
| Distant retrograde orbit | 1.054876 | 3.0501085628 | 100 / 100 | 0 / 100 | 0 / 100 |

The near-planar DRO W=3 result is a deliberately difficult negative control. The same geometry becomes numerically full rank at W=4/5, but still has very weak singular directions. Full rank must never be presented as adequate estimation accuracy or mission-relevant observability.

The reported rank transition is the primary reproduction gate. Singular-value envelopes are compared separately and are not required to match the paper exactly until source-orbit phase, initial-condition rounding and sample-index conventions are reconciled against the JPL periodic-orbit product.

## Run

From the repository root:

```sh
cargo fmt --manifest-path tools/space-cislunar-cr3bp-observability/Cargo.toml -- --check
cargo test --manifest-path tools/space-cislunar-cr3bp-observability/Cargo.toml
cargo clippy --manifest-path tools/space-cislunar-cr3bp-observability/Cargo.toml --all-targets -- -D warnings
cargo run --quiet --manifest-path tools/space-cislunar-cr3bp-observability/Cargo.toml -- \
  --fixture research/spacecraft/cislunar-cr3bp-observability-known-answer-v0.1.json \
  --output /tmp/cr3bp-rust.json
python -m pip install numpy==2.2.6 scipy==1.15.3
python3 scripts/space-cislunar-cr3bp-observability-challenger.py \
  --fixture research/spacecraft/cislunar-cr3bp-observability-known-answer-v0.1.json \
  --output /tmp/cr3bp-python.json
python3 scripts/space-cislunar-cr3bp-parity.py --rust /tmp/cr3bp-rust.json --python /tmp/cr3bp-python.json
```

The two implementations deliberately use different numerical methods: fixed-step RK4 plus one-sided Jacobi SVD in Rust, and adaptive DOP853 plus LAPACK SVD in Python. The parity checker uses tolerances, exact window-rank classifications and a special order-of-magnitude comparison for the intentionally deficient DRO W=3 weakest mode.

## Scope and limits

This verifies a published-initial-condition CR3BP reconstruction and its numerical observability calculation. It does not establish flight-valid orbital dynamics, ephemeris accuracy, operational sensor coverage, calibration, a real filter's estimation performance, mixture-filter superiority, or action safety. #4217 retains ownership of production astrodynamics substrate evaluation; #8313 retains ownership of SP-EOG/HOG and belief-conditioned branch-management research.

## Cross-platform validation

The standalone Rust crate is also conditionally included in the repository's ordinary
CI matrix for formatting, strict Clippy and unit tests on Linux, macOS and Windows.
The Linux CI leg additionally runs the pinned SciPy DOP853 / NumPy-LAPACK challenger
and tolerance-based receipt comparison. The dedicated workflow remains the
benchmark-specific entry point when GitHub registers its job.
