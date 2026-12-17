# Global EV charge-curve screen v0.1

This isolated Rust crate implements the first executable slice of EV-CHARGE-CURVE-001 (#2116). It is jurisdiction-neutral: it takes physical AC/DC/battery boundaries and evidence-labelled SOC acceptance curves, not a national tariff, connector brand or regulatory assumption. Regional adapters use the separate contract in `schemas/ev-market-profile-v0.1.schema.json`; the South Africa draft profile demonstrates unresolved fields without blocking the reusable engineering core.

## Model boundary

- SOC is basis points on effective pack capacity after the supplied SOH and temperature-capacity factors.
- The piecewise-constant curve declares maximum battery-terminal accepted power before temperature acceptance derating.
- EVSE AC-input power, DC connector-output power and stored battery energy are distinct boundaries.
- The usable battery-side power in each SOC band is the minimum allowed by battery acceptance, connector DC output, EVSE AC input and site input cap.
- Each band reports every binding limit, duration, and battery/connector/EVSE energy.
- Per-band energy is computed from absolute SOC boundary energies in integer mWh, so adjacent bands sum exactly to the requested SOC transition. Charging duration is rounded upward to milliseconds; this is a conservative time bound and does not silently raise the requested final SOC.
- Curves must be ordered, contiguous and cover the full [0, 100%] SOC domain even for a partial charge.
- Battery capacity/SOH, the SOC acceptance curve, temperature/derating factors and charging equipment each bind to a distinct evidence record. Evidence IDs are resolved, duplicates rejected, and report records sorted by ID for deterministic output.

## Run

```bash
cargo fmt --manifest-path tools/ev-charge-curve-screen/Cargo.toml -- --check
cargo test --manifest-path tools/ev-charge-curve-screen/Cargo.toml --locked --all-targets
cargo clippy --manifest-path tools/ev-charge-curve-screen/Cargo.toml --locked --all-targets -- -D warnings
```

## Limitations

Static temperature capacity and acceptance factors are used in v0.1. It is not an electrochemical model, dynamic thermal simulation, ageing estimator, battery-management-system implementation, charger controller, safety certification or measured performance record. Shared charger power allocation, voltage/current curves, dynamic thermal state, pack voltage windows, preconditioning, repeated-session thermal carry-over and input/output cryptographic receipts remain future work.

The bundled fixture is entirely synthetic. A passing software test does not validate a manufacturer curve or a physical battery.
