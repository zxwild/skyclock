// Procedural castle moat water WGSL shader with sky reflection, ripples & warm lantern/torch glints.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero pow().

struct CastleWaterVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct CastleWaterUniform {
    shallow_tint: vec4<f32>,
    deep_tint: vec4<f32>,
    glint_color: vec4<f32>,
    torch_reflect: vec4<f32>,
    // x = elapsed_secs, y = daylight, z = azimuth_x, w = celebration_boost
    params: vec4<f32>,
    // x = night_glow, y = mist_dim, z = ripple_scale, w = unused
    details: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: CastleWaterUniform;

@fragment
fn fragment(in: CastleWaterVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    // Bevy Rectangle UVs: y=0 at top shoreline, y=1 at bottom foreground.
    let t = u.params.x;
    let depth = clamp(uv.y, 0.0, 1.0);
    let r_scale = max(u.details.z, 0.5);

    let wave1 = sin(uv.x * 28.0 * r_scale + t * 1.65 + depth * 12.0);
    let wave2 = sin(uv.x * 46.0 * r_scale - t * 1.15 + sin(depth * 18.0 + t * 0.7));
    let ripple = (wave1 * 0.55 + wave2 * 0.45) * 0.5 + 0.5;

    var col_rgb = mix(u.shallow_tint.rgb, u.deep_tint.rgb, smoothstep(0.0, 0.88, depth));

    // Gentle sky/celestial reflection corridor shifting horizontally with Sun or Moon.
    let glint_x = 0.5 + u.params.z * 0.34;
    let dist_x = abs(uv.x - glint_x + (ripple - 0.5) * 0.06);
    let corridor = 1.0 - smoothstep(0.015, 0.24, dist_x);
    let glint_spark = smoothstep(0.58, 0.94, ripple);
    col_rgb += u.glint_color.rgb * corridor * glint_spark * (0.28 + 0.36 * u.params.y + 0.25 * u.params.w);

    // Subtle crisp water surface rim near the stone bank.
    let shoreline = 1.0 - smoothstep(0.0, 0.11, depth + wave1 * 0.012);
    col_rgb += u.glint_color.rgb * shoreline * (0.22 + 0.16 * u.params.y);

    // Warm golden shimmering reflections of castle windows & torches at dusk/night.
    let flicker = 0.88 + 0.12 * sin(t * 6.8 + uv.x * 9.0);
    let lamp_l = 1.0 - smoothstep(0.01, 0.16, abs(uv.x - 0.30 + wave2 * 0.014));
    let lamp_r = 1.0 - smoothstep(0.01, 0.16, abs(uv.x - 0.70 + wave1 * 0.014));
    let lamp_c = 1.0 - smoothstep(0.02, 0.18, abs(uv.x - 0.50 + wave2 * 0.012));
    let depth_fade = 1.0 - smoothstep(0.06, 0.85, depth);
    let lamps = (lamp_l + lamp_r + lamp_c * 0.55) * depth_fade * flicker;
    col_rgb += u.torch_reflect.rgb * lamps * (0.35 + 0.65 * glint_spark) * u.details.x * 0.58;

    // Gentle dimming during wrong-answer cool mist.
    col_rgb *= 1.0 - u.details.y * 0.28;

    return vec4<f32>(max(col_rgb, vec3<f32>(0.0)), 0.96);
}
