# Symtropy Renderer Benchmark

This package contains frozen rendering fixtures for comparing Bevy engine and renderer paths.

## ROOM-TWIN-01

The first runnable fixture uses a fixed camera rail and two world variants:
- A: far doorway is open.
- B: far doorway is closed by a panel.
- The first two captures share the same camera pose and scene view; the later capture reveals the differing topology.

Run each variant into a separate output directory:

    SYMTROPY_ROOM_TWIN_VARIANT=A \
    SYMTROPY_DEMO_CAPTURE_DIR=target/room-twin/a \
    cargo run -p symtropy-render-benchmark --bin room-twin

    SYMTROPY_ROOM_TWIN_VARIANT=B \
    SYMTROPY_DEMO_CAPTURE_DIR=target/room-twin/b \
    cargo run -p symtropy-render-benchmark --bin room-twin

The capture plugin writes PNG files at 1.5, 4.0 and 7.0 seconds by default and exits after the captures have been flushed. SYMTROPY_DEMO_CAPTURE_TIMES may override capture times; preserve the default schedule when comparing this fixture.

## Benchmark integrity

Do not compare captures unless the following are identical:
- fixture source and commit;
- engine and renderer settings;
- camera rail and capture times;
- resolution and graphics backend;
- GPU/driver and OS profile;
- color management and lighting.

The first two frames are the shared observation prefix. The reveal frame is expected to distinguish the two variants. A test that changes the shared prefix is a regression in the fixture itself, not a renderer optimization.

## Limits

The package is a correctness and visual regression fixture, not a GPU performance benchmark by itself. Capture quality and frame-time measurements require a named GPU host and the protocol in benchmarks/rendering/README.md.
