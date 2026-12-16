# FAS-002 canonical transition envelope model

A dependency-free Rust implementation of the **encoding/decoding boundary only**
for the 17-field FAS transition-envelope v1 profile.

## Status

**Research model.** It implements restricted deterministic-CBOR serialization
and strict parsing with fixed test vectors. It passed rustfmt, strict Clippy and
11/11 unit tests in [CI run #49755508522](https://github.com/Luminous-Dynamics/symtropy/actions/runs/49755508522). It does not implement SHA-256
certificate digests, Ed25519, COSE, membership manifests, quorum verification,
BFT consensus, replay storage or production state-transition verification.

Do not treat canonical bytes as an authenticated or certified transition.

## Run

```sh
cargo fmt -- --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

This crate has an independent Cargo workspace, no third-party dependencies and
is outside the production workspace.

## Wire profile

The payload is exactly a 17-item definite-length CBOR array using:
- unsigned integers with shortest/preferred encoding;
- fixed-length byte strings;
- no floats, text fields, maps, tags or indefinite-length items;
- fixed positional field order from `CERTIFICATE_FORMAT.md`.

The decoder rejects non-canonical integers, wrong major types/lengths, unknown
schema, wrong message discriminator, out-of-range shard IDs, tick rollback and
trailing data. It also re-encodes the decoded envelope and requires exact byte
equality.

## Test vector

The source includes one frozen full-envelope CBOR hex vector. It is a
serialization oracle only; its repeated-byte IDs/digests are synthetic and do
not represent real keys, roots or cryptographic hashes.
