// Procedural crystal-clear aquarium water volume, undulating surface meniscus,
// and gently shimmering refracted underwater caustic light shafts.
// Metal-safe: zero pow() calls and strictly ascending smoothstep() ranges.

struct WaterVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct AquariumWaterUniform {
    shallow_tint: vec4<f32>,
    deep_tint: vec4<f32>,
    caustic_color: vec4<f32>,
    surface_color: vec4<f32>,
    // x = elapsed_secs, y = daylight [0..1], z = sun/moon azimuth_x [-1..1], w = celebration_boost
    params: vec4<f32>,
    // x = mist_dim [0..1], y = surface_v [0..1], z = caustic_strength [0..1], w = unused
    details: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> water: AquariumWaterUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q += dot(q, q + 34.53);
    return fract(q.x * q.y);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y
    );
}

@fragment
fn fragment(in: WaterVertexOutput) -> @location(0) vec4<f32> {
    // Bevy Rectangle UVs: uv.y = 0.0 at TOP, uv.y = 1.0 at BOTTOM.
    let u = clamp(in.uv.x, 0.0, 1.0);
    let v = clamp(in.uv.y, 0.0, 1.0);
    let t = water.params.x;
    let daylight = water.params.y;
    let azimuth = water.params.z;
    let celeb = water.params.w;
    let mist_dim = water.details.x;
    let surf_v = water.details.y;
    let caustic_str = water.details.z;

    // Animated undulating surface meniscus line near the top of the aquarium glass.
    let wave = sin(u * 26.0 + t * 1.6) * 0.011
        + cos(u * 44.0 - t * 1.15) * 0.0055
        + sin(u * 13.0 + t * 0.75) * 0.004;
    let wave_v = surf_v + wave;

    // Above the water line stays completely transparent so the outdoor sky, Sun, and Moon shine vividly!
    let below_mask = smoothstep(wave_v - 0.008, wave_v + 0.012, v);
    if (below_mask < 0.002) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    let depth = clamp((v - wave_v) / max(1.0 - wave_v, 0.1), 0.0, 1.0);

    // Subtle vertical tint: ultra-clear upper water (so Sun & Moon remain crisp!) -> soft turquoise depth.
    var col = mix(water.shallow_tint.rgb, water.deep_tint.rgb, smoothstep(0.05, 0.92, depth));
    var alpha = mix(0.075, 0.28, smoothstep(0.02, 0.96, depth));

    // Shimmering bright surface meniscus highlight right along the water line.
    let meniscus_band = smoothstep(wave_v - 0.004, wave_v + 0.008, v)
        * (1.0 - smoothstep(wave_v + 0.010, wave_v + 0.052, v));
    let foam_shimmer = 0.72 + 0.28 * sin(u * 58.0 - t * 2.2 + value_noise(vec2<f32>(u * 18.0, t * 0.6)) * 3.0);
    col = mix(col, water.surface_color.rgb, meniscus_band * 0.78 * foam_shimmer);
    alpha = max(alpha, meniscus_band * (0.36 + 0.18 * daylight) * foam_shimmer);

    // Refracted caustic light shafts slanting gently with the active sun/moon azimuth.
    let slant_u = u + (depth * azimuth * 0.16) - depth * 0.08;
    let shaft_a = sin(slant_u * 28.0 + sin(t * 0.7 + depth * 3.2) * 0.9) * 0.5 + 0.5;
    let shaft_b = sin(slant_u * 48.0 - t * 0.95 + value_noise(vec2<f32>(slant_u * 12.0, depth * 3.0)) * 2.8) * 0.5 + 0.5;
    let raw_shaft = shaft_a * 0.58 + shaft_b * 0.42;
    let sharp_shaft = smoothstep(0.56, 0.96, raw_shaft);
    let shaft_fade = smoothstep(0.0, 0.12, depth) * (1.0 - smoothstep(0.32, 0.92, depth));
    let caustic_power = sharp_shaft * shaft_fade * caustic_str * (0.45 + 0.55 * daylight + celeb * 0.35);

    col += water.caustic_color.rgb * caustic_power * 0.55;
    alpha += caustic_power * 0.14;

    // Gentle cool underwater haze swell during wrong-answer feedback.
    let haze_col = mix(vec3<f32>(0.08, 0.24, 0.34), vec3<f32>(0.38, 0.64, 0.72), daylight);
    col = mix(col, haze_col, mist_dim * 0.26);
    alpha = clamp(alpha + mist_dim * 0.10, 0.0, 0.58) * below_mask;

    return vec4<f32>(col, alpha);
}
