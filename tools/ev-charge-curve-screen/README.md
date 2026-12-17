# Global EV charge-curve screen v0.1

This isolated Rust crate implements the first executable slice of EV-CHARGE-CURVE-001 (#2116). It is jurisdiction-neutral: it takes physical AC/DC/battery boundaries and evidence-labelled SOC acceptance curves, not a national tariff, connector brand or regulatory assumption. Regional adapters use the separate contract in `schemas/ev-market-profile-v0.1.schema.json`; the South Africa draft profile demonstrates unresolved fields without blocking the reusable engineering core.

## Model boundary

- SOC is basis points on effective pack capacity after the supplied SOH and temperature-capacity factors.
- The piecewise-constant curve declares maximum DC power accepted at the battery pack terminals before temperature acceptance derating.
- Four physical energy boundaries remain distinct: EVSE AC input → connector DC output → pack-terminal DC input → electrochemically stored battery energy.
- Three conversion efficiencies are separate: AC-to-connector, connector-to-pack-terminal and pack-terminal-to-stored-energy.
- The usable stored-energy rate in each SOC band is bounded by the pack-terminal acceptance curve, connector DC ceiling, EVSE AC-input ceiling and site AC-input cap. The algorithm converts those limits across each boundary with conservative integer rounding.
- Each band reports pack-terminal and stored-energy power, all active physical bottlenecks, duration, energy at every boundary and losses at all three conversion stages.
- Per-band stored energy is computed from absolute SOC boundary energies in integer mWh, so adjacent bands sum exactly to the requested SOC transition. Pack-terminal, connector and EVSE energy are then derived stage-by-stage. Charging duration is rounded upward to milliseconds; this is a conservative time bound and does not silently raise the requested final SOC.
- Curves must be ordered, contiguous and cover the full [0, 100%] SOC domain even for a partial charge.
- Battery capacity/SOH, the SOC acceptance curve, temperature/derating factors and charging equipment each bind to a distinct evidence record. Evidence IDs are resolved, duplicates rejected, and report records sorted by ID for deterministic output.

## Run

```bash
cargo fmt --manifest-path tools/ev-charge-curve-screen/Cargo.toml -- --check
cargo test --manifest-path tools/ev-charge-curve-screen/Cargo.toml --locked --all-targets
cargo clippy --manifest-path tools/ev-charge-curve-screen/Cargo.toml --locked --all-targets -- -D warnings
```

## Measurement contract

`schemas/ev-charge-curve-measurement-run-v0.1.schema.json` and
`docs/research/EV_GLOBAL_CHARGE_CURVE_MEASUREMENT_PROTOCOL_V0_1.md`
define a separate, global test-run record. It preserves calibrated meter
records and time-series samples for EVSE AC input, connector DC output and
pack-terminal DC input, while SOC/capacity-derived stored-energy change and
its uncertainty remain separate. The schema fixture is synthetic. The protocol
is a research proposal that can map to adopted market/standard procedures;
it does not claim UNECE, SAE, IEC or ISO compliance.

## Limitations

Static temperature capacity and acceptance factors are used in v0.1. It is not an electrochemical model, dynamic thermal simulation, ageing estimator, battery-management-system implementation, charger controller, safety certification or measured performance record. Shared charger power allocation, voltage/current curves, dynamic thermal state, pack voltage windows, preconditioning, repeated-session thermal carry-over and input/output cryptographic receipts remain future work.

The bundled fixture is entirely synthetic. A passing software test does not validate a manufacturer curve or a physical battery.
