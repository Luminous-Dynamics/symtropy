import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct TelemetrySettings {
    node_index: u32,
    time: f32,
    deformation_scale: f32,
    noise_frequency: f32,
};

struct NodeTelemetryGpu {
    position: vec3<f32>,
    variational_free_energy: f32,
    bandwidth_bps: f32,
    latency_ms: f32,
    tunnel_state: u32,
    dht_holding_completeness: f32,
    gossip_frequency_hz: f32,
    validation_failure_count: u32,
    wasm_memory_fraction: f32,
    last_hot_reload_time: f32,
    holographic_coherence: f32,
    thermal_gradient: f32,
    circuit_load: f32,
    _padding: f32,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> settings: TelemetrySettings;

@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var<storage, read> nodes: array<NodeTelemetryGpu>;

fn finite_or_zero(value: f32) -> f32 {
    if (!(value == value) || abs(value) > 1.0e20) {
        return 0.0;
    }
    return value;
}

fn tunnel_state_tint(state: u32) -> vec3<f32> {
    if (state == 1u) {
        return vec3<f32>(0.08, 0.48, 0.92);
    }
    if (state == 2u) {
        return vec3<f32>(0.96, 0.58, 0.08);
    }
    if (state == 3u) {
        return vec3<f32>(0.92, 0.12, 0.10);
    }
    return vec3<f32>(0.42, 0.44, 0.48);
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let node_count = arrayLength(&nodes);

    // Missing node data is deliberately neutral: do not invent a secure,
    // trusted, zero-risk, or fully-complete telemetry state.
    if (settings.node_index < node_count) {
        let node = nodes[settings.node_index];
        let strength = clamp(finite_or_zero(settings.deformation_scale), 0.0, 1.0);
        let completeness = clamp(finite_or_zero(node.dht_holding_completeness), 0.0, 1.0);
        let state_tint = tunnel_state_tint(node.tunnel_state);
        let confidence_tint = mix(
            vec3<f32>(0.42, 0.44, 0.48),
            state_tint,
            completeness
        );
        pbr_input.material.base_color = vec4<f32>(
            mix(pbr_input.material.base_color.rgb, confidence_tint, strength),
            pbr_input.material.base_color.a
        );
    }

    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    var out: FragmentOutput;
@if(PREPASS_PIPELINE) {
    out = deferred_output(in, pbr_input);
} @else {
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
}

    return out;
}
