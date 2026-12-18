# Aperture Interface Profile (AIP) v0.1 — proposal

**Status:** internal proposal; not an adopted standard and not yet dimensionally frozen.

## Purpose

Define a stable family of mechanical and evidence interfaces so screen cassettes, host adapters, seals, and future modules can be independently serviced and tested.

## Interface layers

1. Host datum interface — identifies the surveyed host geometry and attachment exclusions.
2. Adapter interface — transfers load to approved host attachment points.
3. Carrier interface — supports the removable cassette.
4. Cassette interface — retains mesh with a positive mechanical mechanism.
5. Seal interface — replaceable compression element with documented material and compression range.
6. Service interface — defined tool access, release sequence, and replacement procedure.
7. Evidence interface — configuration ID, revision, compatible-host IDs, installation record, test evidence and service history.

## Mandatory design constraints

- No drill, fastener, clamp or seal may obstruct host drainage or interfere with locks, hinges, restrictors, or emergency egress.
- Magnetic attraction may aid alignment but cannot be the sole retention method.
- Every retained part must have an identified load path and failure mode.
- Tolerances must be expressed as a stack, with uncertainty and adjustment range.
- Compatibility is configuration-specific; “fits all windows” is prohibited.
- Mesh aperture, thread geometry, material, optical open area and pressure-flow data must be recorded independently.
- Replacement must not require removal of unrelated glazing or security hardware.

## Dimensional status

No universal dimensions are frozen in this proposal. C-01 corner coupon, S-01 screen-panel candidate and H-01 surveyed household demonstrator are separate specimens. A small design coupon is not automatically a valid specimen for a standardized screen-engagement test.

## Conformance levels

- AIP-DESIGN: interface drawings and tolerance analysis reviewed.
- AIP-BENCH: physical retention, service and airflow bench tests pass.
- AIP-INSTALLED: host archetype and installation procedure qualified.
- AIP-FIELD: defined installed configurations monitored under field conditions.

Conformance levels must not be self-awarded from simulation alone.