import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct ConsciousnessUniforms {
    allostatic_load: f32,
    arousal: f32,
    danger: f32,
    time: f32,
    resolution: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(2) var<uniform> consciousness: ConsciousnessUniforms;

fn hash(p: vec2<f32>) -> f32 {
    let h = dot(p, vec2<f32>(127.1, 311.7));
    return fract(sin(h) * 43758.5453);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let load = consciousness.allostatic_load;
    let arousal = consciousness.arousal;
    let danger = consciousness.danger;
    let t = consciousness.time;

    let aberration = load * 0.008 + danger * 0.004;
    let r = textureSample(screen_texture, texture_sampler, uv + vec2<f32>(aberration, 0.0)).r;
    let g = textureSample(screen_texture, texture_sampler, uv).g;
    let b = textureSample(screen_texture, texture_sampler, uv - vec2<f32>(aberration, 0.0)).b;
    var color = vec3<f32>(r, g, b);

    let scanline_freq = consciousness.resolution.y * 0.5;
    let scanline = sin(uv.y * scanline_freq * 3.14159) * 0.5 + 0.5;
    let scanline_intensity = 0.03 + arousal * 0.08;
    color = color * (1.0 - scanline_intensity * (1.0 - scanline));

    let calm_tint = vec3<f32>(1.02, 1.01, 0.98);
    let stress_tint = vec3<f32>(0.95, 1.0, 1.05);
    let tint = mix(calm_tint, stress_tint, load);
    color = color * tint;

    let center = uv - vec2<f32>(0.5, 0.5);
    let dist = length(center);
    let vignette_strength = 0.3 + load * 0.4 + danger * 0.3;
    let vignette = 1.0 - smoothstep(0.3, 0.9, dist) * vignette_strength;
    color = color * vignette;

    let grain = hash(uv * consciousness.resolution + vec2<f32>(t * 100.0, t * 73.0));
    let grain_intensity = 0.02 + arousal * 0.06;
    color = color + (grain - 0.5) * grain_intensity;

    if (danger > 0.1) {
        let red_shift = danger * 0.15;
        color.r = color.r + red_shift;
        color.g = color.g * (1.0 - danger * 0.2);
        color.b = color.b * (1.0 - danger * 0.3);
    }

    if (load < 0.1) {
        let calm_glow = (1.0 - load * 10.0) * 0.05;
        color = color + vec3<f32>(calm_glow * 0.8, calm_glow * 0.6, calm_glow * 0.1);
    }

    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
