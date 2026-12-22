// Procedural reflective Arctic ocean WGSL shader with Sun/Moon shimmer & Aurora Borealis reflection.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero exponential calls.

struct NorthPoleWaterVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct NorthPoleWaterUniform {
    shallow_tint: vec4<f32>,
    deep_tint: vec4<f32>,
    glint_color: vec4<f32>,
    aurora_reflect: vec4<f32>,
    // x = elapsed_secs, y = daylight, z = azimuth_x, w = celebration_boost
    params: vec4<f32>,
    // x = aurora_strength, y = ripple_scale, z = unused, w = unused
    details: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: NorthPoleWaterUniform;

@fragment
fn fragment(in: NorthPoleWaterVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let t = u.params.x;
    let day = clamp(u.params.y, 0.0, 1.0);
    let rscale = max(u.details.y, 0.5);

    // Depth gradient from icy distant horizon (uv.y = 0) toward foreground ice shelf (uv.y = 1).
    let depth_t = smoothstep(0.0, 0.92, uv.y);
    let wave1 = sin(uv.x * 26.0 * rscale + t * 1.25 + uv.y * 10.0) * 0.5 + 0.5;
    let wave2 = sin(uv.x * 48.0 * rscale - t * 1.65 + uv.y * 18.0) * 0.5 + 0.5;
    let ripple = wave1 * 0.58 + wave2 * 0.42;

    var col = mix(u.shallow_tint.rgb, u.deep_tint.rgb, depth_t);
    col *= 0.88 + 0.22 * ripple;

    // Sun / Moon shimmering reflection column aligned with celestial azimuth.
    let sky_u = clamp(0.5 + u.params.z * 0.26, 0.10, 0.90);
    let dist_x = abs(uv.x - sky_u + (ripple - 0.5) * 0.035);
    let col_w = 0.045 + 0.075 * uv.y;
    let glint_band = 1.0 - smoothstep(0.0, col_w, dist_x);
    let sparkle = smoothstep(0.56, 0.94, ripple);
    let glint = glint_band * (0.45 + 0.55 * sparkle) * (0.52 + 0.48 * day);
    col += u.glint_color.rgb * glint * 0.72;

    // Dancing emerald-cyan Aurora Borealis shimmer mirrored across the dark Arctic sea!
    let aurora_wave = sin(uv.x * 10.5 + t * 0.72 + uv.y * 5.0) * 0.5 + 0.5;
    let aurora_band = smoothstep(0.28, 0.92, aurora_wave) * (0.42 + 0.58 * ripple);
    let aurora_fade = 1.0 - smoothstep(0.15, 0.95, uv.y);
    col += u.aurora_reflect.rgb * u.details.x * aurora_band * aurora_fade * 0.55;

    // Crisp icy foam shimmer near the top horizon edge.
    let rim_ice = 1.0 - smoothstep(0.0, 0.14, uv.y);
    col += vec3<f32>(0.22, 0.30, 0.36) * rim_ice * (0.35 + 0.65 * day);

    // Celebration sparkle on waves.
    col += vec3<f32>(0.14, 0.24, 0.22) * u.params.w * sparkle;

    return vec4<f32>(max(col, vec3<f32>(0.0)), 0.96);
}
