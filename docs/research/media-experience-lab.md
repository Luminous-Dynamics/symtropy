# Symtropy Research: Deterministic Media Experience and Display Qualification Lab

**Status:** Research and benchmark design; no physics-engine/runtime changes  
**Date:** 2026-12-20  
**Related programme:** Luminous Media / future Luminous HDMI hub and television.

## 1. Purpose

Symtropy can serve as a deterministic experience laboratory for the systems around a television:

- remote-control and UI interaction timing;
- catalog/search workload and navigation traces;
- network conditions that affect delivery;
- adaptive-bitrate decision scenarios;
- device resource and thermal envelopes;
- audio/video synchronization and playback lifecycle state;
- household/device simulations and reproducible failure scenarios.

Symtropy simulation is not a substitute for measuring an actual panel, codec decoder, Wi-Fi chipset, HDMI link, speaker, or streaming provider. Synthetic scenarios are useful for repeatability and test generation; product claims require physical measurements on identified hardware.

## 2. Research shift: benchmark the viewer journey, not just the hardware spec sheet

A television can have impressive peak brightness and still be unpleasant due to poor tone mapping, subtitle blooming, aggressive motion interpolation, slow input switching, remote latency, network stalls or a noisy home screen.

The qualification programme should model a complete journey:

~~~text
Wake -> Home -> Search -> Resolve title -> Check offer
     -> Handoff -> First frame -> Watch -> Pause/resume
     -> Switch device -> Resume / exit -> Return home
~~~

Record timestamps and evidence at each transition. Distinguish application latency, provider launch latency, network startup delay, media startup delay and panel response time.

## 3. Deterministic scenario model

A scenario fixture should pin:

- fixture ID and schema version;
- deterministic PRNG seed;
- client/device profile;
- display mode and negotiated output mode;
- provider adapter capabilities;
- catalog/offer snapshot and observation timestamps;
- network trace (bandwidth, RTT, jitter, loss, outages);
- playback representation ladder and segment durations;
- remote input sequence;
- audio format / language / subtitle selection;
- thermal and power envelope, when physically measured;
- expected state transitions and invariants.

Do not use floating-point nondeterminism as a reason to claim exact cross-machine physics determinism. Record the engine version, platform, configuration and tolerances required for each test.

## 4. Test suites

### A. Interaction and UI responsiveness

- cold boot to first interactive frame;
- wake/resume to first interactive frame;
- remote key-to-focus latency;
- remote key-to-visible-action latency;
- focus traversal completeness;
- overscan/safe-area layout;
- large-text and high-contrast modes;
- caption and audio-description discovery;
- reduced-motion behavior;
- app switch, deep link, back navigation and crash recovery.

Proposed targets:
- cold boot to interactive home: ≤ 3 s on reference hub hardware;
- remote input to visible focus response: p95 ≤ 50 ms;
- search result interaction: p95 ≤ 300 ms after results are available;
- no unreachable actionable control in automated focus-graph tests.

### B. Playback quality of experience

Simulate and then physically validate:
- startup delay / time to first frame;
- rebuffer count and total rebuffer ratio;
- dropped frames;
- representation changes and oscillation;
- quality stability;
- audio/video sync drift;
- resume accuracy;
- interruption recovery;
- network loss and reconnect behavior.

Proposed first-party player targets (not external provider guarantees):
- time to first frame: p95 ≤ 2.0 s on the defined broadband fixture;
- rebuffer ratio ≤ 0.2% of watched time on the nominal network fixture;
- resume-position error ≤ 2 s for first-party content;
- audio/video synchronization within ± 40 ms on reference hardware;
- no infinite retry loop or silent false-success after provider/network failure.

For external streaming providers, report only launch and observed destination behavior unless an official playback integration provides trustworthy metrics.

### C. Network resilience

Use fixed traces and controlled impairment:
- constrained bandwidth;
- step changes in throughput;
- high RTT and jitter;
- packet loss;
- temporary DNS failure;
- CDN endpoint timeout;
- captive portal;
- Wi-Fi roam;
- brief link outage;
- stale manifests and unavailable segments.

Test that adaptive quality selection avoids buffer collapse, does not oscillate excessively, and recovers after connectivity returns. Measure against simple throughput-only and buffer-aware ABR baselines before proposing a novel controller.

### D. Display and image pipeline qualification

The simulation lab can generate scene/test-pattern sequences and store measurement receipts. Actual results require a calibrated instrument and known environment.

Measure:
- black level and local-dimming blooming around subtitles and small highlights;
- near-black detail and uniformity;
- peak and sustained luminance at multiple window sizes;
- EOTF tracking and HDR tone mapping;
- clipping and highlight roll-off;
- grayscale and color accuracy;
- BT.709 / DCI-P3 / BT.2020 coverage and volume;
- viewing-angle shift;
- 24p cadence and motion clarity;
- panel response and overshoot;
- input lag and frame pacing;
- VRR behavior and HDMI mode negotiation;
- thermal throttling, fan noise, power and standby draw.

Proposed engineering target after calibration: average ΔE2000 ≤ 2 on the declared test patch set. Always report patch set, source pattern, instrument, calibration date, window size, picture mode, ambient light, panel hours, firmware and measurement uncertainty.

### E. Gaming and low-latency mode

- stable 4K120/VRR on the named test source and cable;
- correct ALLM mode transition;
- no unexpected processing path in game mode;
- measured input-to-photon latency;
- frame pacing, dropped/repeated frames and VRR boundary behavior;
- HDMI audio/video synchronization.

Do not advertise "under 10 ms" without specifying refresh rate, input path, test instrument, signal processing mode and whether measurement is input-to-photon or processing-only. HDMI 2.2 bandwidth is an interface ceiling, not proof of panel performance.

## 5. Benchmark matrix

| Benchmark | Baseline | Target | Evidence |
|---|---|---:|---|
| Home responsiveness | Reference TV / hub | p95 focus response ≤ 50 ms | Timestamped remote trace |
| Search latency | Local deterministic catalog | p95 ≤ 300 ms | Fixed workload and trace |
| Playback startup | First-party test stream | p95 ≤ 2 s | Instrumented player events |
| Rebuffer ratio | Simple fixed-rate ABR | ≤ 0.2% nominal fixture | Reproducible network trace |
| ABR stability | Throughput-only / buffer-aware ABR | ≥ 20% fewer oscillations without more stalls | Same ladder and traces |
| Resume accuracy | First-party player | ≤ 2 s error | Paired playback state |
| A/V sync | Reference media source | ± 40 ms | Audio/video measurement |
| SDR/HDR calibration | Out-of-box and calibrated mode | Avg ΔE2000 ≤ 2 after calibration | Colorimeter/spectroradiometer receipt |
| Gaming latency | Reference display and source | Characterize; target ≤ 10 ms end-to-end at 4K120 | Photodiode/latency analyzer |
| Resource envelope | Named reference hub | No UI jank under concurrent discovery + playback telemetry | CPU/RAM/thermal trace |

Targets are hypotheses to be tested, not achieved results.

## 6. How Symtropy should help

- Use Bevy to visualize interaction timelines, network conditions, ABR state and display measurement fixtures.
- Use deterministic seeded scenarios to reproduce UI/device lifecycle problems.
- Use Symtropy's deterministic replay facilities only where the underlying subsystem actually meets its own determinism contract.
- Model remote navigation and focus as discrete state graphs first; use N-dimensional physics only when it supplies a useful measurable model.
- Generate adversarial scenarios: stale provider data, missing deep links, wrong market, lost network, decoder errors, stale resume state, unexpected display-mode changes.
- Export machine-readable run artifacts that bind test inputs, code/version identifiers, hardware identity, raw observations and result calculations.

## 7. Evidence architecture

Every benchmark result should include:
- run ID and UTC timestamp;
- test source commit and binary digest;
- engine and fixture versions;
- hardware model / firmware / driver;
- network trace identity;
- measurement device identity and calibration date where applicable;
- raw observation artifact digest;
- algorithm and parameter version;
- pass/fail rule and uncertainty;
- explicit scope and limitations.

Classify evidence:
- SIMULATED: controlled synthetic scenario;
- SOFTWARE_MEASURED: instrumented software behavior;
- HARDWARE_MEASURED: physical device measurement;
- PROVIDER_REPORTED: provider-originated telemetry with authorization;
- USER_ASSERTED: user-provided status.

Never promote a simulated result to hardware-measured or provider-reported evidence.

## 8. Industry and standards reference points

- RTINGS 2026 TV lineup and RGB Mini-LED analysis: https://www.rtings.com/tv/learn/2026-lineup
- RTINGS RGB Mini-LED vs OLED comparison: https://www.rtings.com/tv/learn/rgb-mini-led-vs-oled
- RTINGS Mini-LED vs OLED analysis: https://www.rtings.com/tv/learn/mini-led-vs-oled
- HDMI 2.2 technical overview: https://www.hdmi.org/spec/hdmi2
- MPEG-DASH standard: https://www.mpeg.org/standards/MPEG-DASH/
- ATSC 3.0 standards: https://www.atsc.org/atsc-documents/type/3-0-standards/
- DVB-I service discovery: https://dvb.org/solutions/service-discovery-metadata/
- HbbTV specifications: https://www.hbbtv.org/resource-library/specifications/

## 9. Immediate work

1. Define a small versioned scenario schema and a fixed local catalog/playback fixture.
2. Build a deterministic remote navigation and search benchmark before integrating a provider.
3. Add network traces and compare baseline ABR policies with identical representation ladders.
4. Create a physical measurement checklist and evidence receipt format.
5. Select one reference display and one reference HDMI hub; record exact model, firmware and configuration before collecting measurements.
6. Only after the baseline is reproducible, test novel Symtropy-guided control strategies.

**Non-claim:** Symtropy simulation does not establish panel image quality, real-world streaming reliability, or physical device performance without independent hardware measurements.


## 10. Current standards update (2026-12 snapshot)

The external integration model should reflect current published and draft standards distinctly:

- HbbTV 2.0.5 was published by ETSI in September 2026; it incorporates DRM, WebAssembly and updates touching accessibility / DVB-I integration.
- DVB BlueBook A177r8 (draft TS 103 770 V1.3.1) is dated 30 June 2026. DVB's listed published ETSI edition remains TS 103 770 V1.2.1 from 5 September 2024.
- ATSC A/300:2026 was approved 14 April 2026 and defines the US ATSC 3.0 system suite.
- HDMI 2.2 supports up to 96 Gbps; the HDMI organization describes LIP as a device latency-information mechanism intended to improve synchronization across connected equipment.

For Symtropy this means the test laboratory should model the whole HDMI chain, not only the panel or media source. Add test cases for negotiated link modes, source-to-display processing latency, AVR/soundbar delay, LIP-present versus LIP-absent behavior, and measured lip-sync error. A simulated LIP exchange is not evidence that physical devices implement it correctly.

References:
- https://developer.hbbtv.org/news/hbbtv-2-0-5-specification-published-by-etsi
- https://dvb.org/?standard=service-discovery-and-programme-metadata-for-dvb-i
- https://www.atsc.org/atsc-documents/a3002019-atsc-3-0-system/
- https://www.hdmi.org/spec/hdmi2
- https://www.hdmi.org/blog/detail/189


## 11. Shared display qualification receipt

The coordinating Luminous Platform research branch now defines a versioned measurement receipt at:

- contracts/media/display-measurement-receipt-v1.schema.json
- contracts/media/fixtures/display-simulated.json
- contracts/media/check_display_receipt.py

The schema keeps simulated, software-measured, hardware-measured, provider-reported and user-asserted evidence as separate classes. A hardware-measured receipt requires device, instrument, environment and per-observation raw artifact digests. A simulated receipt requires a simulation configuration and cannot be presented as a physical panel measurement.

This is a shared contract proposal, not a validated hardware-results database. Symtropy should consume the same contract rather than create a competing receipt format.
