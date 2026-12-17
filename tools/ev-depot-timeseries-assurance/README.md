# EV Depot Time-Series Assurance v0.1

This crate composes the balanced radial AC screen in
`tools/ev-depot-ac-screen` with interval-resolved EV charging sessions and
vehicle departure-energy contracts. It is the first executable slice of
[#8130](https://github.com/Luminous-Dynamics/symtropy/issues/8130), under
[#2139](https://github.com/Luminous-Dynamics/symtropy/issues/2139).

## What it checks

- Every interval in a contiguous, explicitly bounded schedule is evaluated.
- Each interval has a feeder snapshot with the same declared topology and
  equipment identity; only background P/Q injections may vary.
- Sessions align exactly to interval boundaries. No interpolation or hidden
  timestep rounding is used.
- Site-side active power cannot exceed the EVSE AC-input ceiling.
- DC connector power is calculated through a distinct AC-to-DC efficiency and cannot exceed either the connector ceiling or vehicle DC acceptance ceiling.
- v0.1 permits one active session per EVSE, connector and vehicle. This is
  deliberately conservative until shared-output charger power allocation is
  modelled.
- The energy ledger keeps three boundaries distinct: EVSE AC input, DC power at
  the connector, and energy stored in the battery. Each conversion stage has its
  own efficiency basis points; all energy uses integer watts and seconds, with
  downward rounding after aggregation.
- Reports separately reconcile EVSE conversion loss (AC input to DC connector)
  and battery-side loss (DC connector to stored energy). The feeder sees the AC
  input power and AC-side power factor, not connector-side DC power.
- v0.1 permits one mission contract per vehicle per schedule. Sequential missions
  require an explicit SOC carry-over and route-energy transition model, so they
  are rejected rather than evaluated as independent battery ledgers.
- Every mission is checked at its departure boundary. A departure energy miss,
  over-capacity result, site import/export overrun, site apparent-power ceiling,
  feeder violation or reserve-margin breach blocks PASS. Zero export is the
  default policy; a nonzero export ceiling is only an analytical input, not
  V2G authority.
- The source-bus audit reports signed active import/export and apparent power.
  Separate active-power and kVA limits are enforced at the point of connection.
- The full interval report retains per-bus voltage and per-branch loading
  results from the balanced feeder screen.

## Run

```bash
cargo fmt --manifest-path tools/ev-depot-timeseries-assurance/Cargo.toml -- --check
cargo test --manifest-path tools/ev-depot-timeseries-assurance/Cargo.toml --locked --all-targets
cargo clippy --manifest-path tools/ev-depot-timeseries-assurance/Cargo.toml --locked --all-targets -- -D warnings
```

## Dispositions

- `Pass`: all intervals converged, all network and caller-supplied reserve
  constraints passed, and every mission had sufficient departure energy
  without exceeding battery capacity.
- `Fail`: at least one hard constraint or mission service contract failed.
- `Indeterminate`: no known hard failure was found, but at least one interval
  did not converge.

Malformed schedules return a typed error and cannot produce a PASS report.

## Known limits

This is a deterministic schedule evaluator, not an optimizer or controller.
It does not yet implement schedule repair/recourse, stochastic arrivals,
battery electrochemistry or dynamic temperature, state-of-health curves,
unbalanced phases, neutral current, transformer controls, AC-OPF, protection,
harmonics, NRS compliance, utility interconnection approval, V2G authority or
live charger actuation. The network model is only as good as its admitted
feeder data and the balanced solver's scope.

Input and output cryptographic receipts, JSON serialization/schema, shared
multi-output EVSE allocation, interval-specific varying equipment limits,
phase-aware feeder integration and independent time-series cross-engine parity
remain subsequent work. No physical depot, charger or fleet validation is
claimed. The bundled tests use a synthetic two-bus feeder and synthetic
charging data only.
