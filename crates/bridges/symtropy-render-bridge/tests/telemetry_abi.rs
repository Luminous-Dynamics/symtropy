// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::mem::{align_of, offset_of, size_of};

use symtropy_render_bridge::{LinkTelemetryGpu, NodeTelemetryGpu, TelemetrySettings, TunnelState};

#[test]
fn node_telemetry_matches_the_64_byte_shader_storage_layout() {
    assert_eq!(align_of::<NodeTelemetryGpu>(), 16);
    assert_eq!(size_of::<NodeTelemetryGpu>(), 64);

    assert_eq!(offset_of!(NodeTelemetryGpu, position), 0);
    assert_eq!(offset_of!(NodeTelemetryGpu, variational_free_energy), 12);
    assert_eq!(offset_of!(NodeTelemetryGpu, bandwidth_bps), 16);
    assert_eq!(offset_of!(NodeTelemetryGpu, latency_ms), 20);
    assert_eq!(offset_of!(NodeTelemetryGpu, tunnel_state), 24);
    assert_eq!(offset_of!(NodeTelemetryGpu, dht_holding_completeness), 28);
    assert_eq!(offset_of!(NodeTelemetryGpu, gossip_frequency_hz), 32);
    assert_eq!(offset_of!(NodeTelemetryGpu, validation_failure_count), 36);
    assert_eq!(offset_of!(NodeTelemetryGpu, wasm_memory_fraction), 40);
    assert_eq!(offset_of!(NodeTelemetryGpu, last_hot_reload_time), 44);
    assert_eq!(offset_of!(NodeTelemetryGpu, holographic_coherence), 48);
    assert_eq!(offset_of!(NodeTelemetryGpu, thermal_gradient), 52);
    assert_eq!(offset_of!(NodeTelemetryGpu, circuit_load), 56);
    assert_eq!(offset_of!(NodeTelemetryGpu, _padding), 60);
}

#[test]
fn link_telemetry_matches_the_32_byte_shader_storage_layout() {
    assert_eq!(align_of::<LinkTelemetryGpu>(), 16);
    assert_eq!(size_of::<LinkTelemetryGpu>(), 32);

    assert_eq!(offset_of!(LinkTelemetryGpu, source_node_idx), 0);
    assert_eq!(offset_of!(LinkTelemetryGpu, target_node_idx), 4);
    assert_eq!(offset_of!(LinkTelemetryGpu, link_thickness), 8);
    assert_eq!(offset_of!(LinkTelemetryGpu, particle_velocity), 12);
    assert_eq!(offset_of!(LinkTelemetryGpu, link_color), 16);
}

#[test]
fn telemetry_settings_matches_the_16_byte_uniform_layout() {
    assert_eq!(align_of::<TelemetrySettings>(), 16);
    assert_eq!(size_of::<TelemetrySettings>(), 16);

    assert_eq!(offset_of!(TelemetrySettings, node_index), 0);
    assert_eq!(offset_of!(TelemetrySettings, time), 4);
    assert_eq!(offset_of!(TelemetrySettings, deformation_scale), 8);
    assert_eq!(offset_of!(TelemetrySettings, noise_frequency), 12);
}

#[test]
fn default_telemetry_settings_enable_a_visible_but_bounded_overlay() {
    let settings = TelemetrySettings::default();
    assert_eq!(settings.node_index, 0);
    assert_eq!(settings.deformation_scale, 0.65);
}

#[test]
fn tunnel_state_values_match_the_shader_categorical_abi() {
    assert_eq!(TunnelState::Disconnected as u32, 0);
    assert_eq!(TunnelState::SovereignSecure as u32, 1);
    assert_eq!(TunnelState::FallbackSecure as u32, 2);
    assert_eq!(TunnelState::UnvettedOrUntrusted as u32, 3);
}
