# Explicit vertical transformation gate v0.1

## Purpose

The raw importer preserves the original signed ordinate and cannot produce a height-up coordinate. This is deliberate: the NOAA Africa metadata declares EPSG:5715 (MSL depth, axis down), while the generic field dictionary describes sea_level_elev_m as height above MSL and the ASCII file lacks the separate sea_level_elev_sign field.

## Typed contract

The Rust crate exposes:

- AxisDirection: Up, Down or Unresolved.
- ResolutionBasis: source-specific documentation, originator written clarification, or generic CRS metadata only.
- VerticalResolutionEvidence: authority, source URI and SHA-256 of the source-specific evidence.
- resolve_vertical_to_height_up: explicit conversion API returning a new ResolvedHeight with lineage.

The conversion function rejects unresolved axes, a generic CRS label alone, empty authority, non-HTTPS source URI, malformed digest and non-finite raw values.

## Important limitation

This is a fail-closed workflow/type boundary, not an authentication system. It validates that a caller supplies a well-formed evidence envelope; it does not cryptographically prove the authority of the source document, authenticate a person, or resolve the current NOAA conflict itself. Do not call the conversion API for this dataset until source-specific semantics have been independently reviewed and resolved.

## Paradigm shift

Keep raw observations immutable and transformations explicit, versioned and evidence-backed. A parser must not make scientific assumptions on behalf of a downstream model.