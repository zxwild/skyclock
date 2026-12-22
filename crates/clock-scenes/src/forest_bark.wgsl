// Procedural ancient woodland oak bark WGSL shader:
// vertical furrowed bark ridges, organic lichen & emerald moss patches,
// cylindrical trunk shading, and dynamic diurnal sun/moon rim lighting.

struct BarkVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct ForestBarkUniform {
    bark_lit: vec4<f32>,
    bark_shade: vec4<f32>,
    moss_color: vec4<f32>,
    rim_color: vec4<f32>,
    // x = sun_azimuth [-1..1], y = daylight [0..1], z = elapsed_secs, w = side_sign (-1 left tree, +1 right tree)
    params: vec4<f32>,
    // x = moss_density [0..1], y = lantern_glow [0..1], z = lantern_v [0..1], w = mist_dim [0..1]
    details: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> bark: ForestBarkUniform;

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
fn fragment(in: BarkVertexOutput) -> @location(0) vec4<f32> {
    let u = clamp(in.uv.x, 0.0, 1.0);
    let v = clamp(in.uv.y, 0.0, 1.0);
    let sun_x = bark.params.x;
    let daylight = bark.params.y;
    let side_sign = bark.params.w;

    // Cylindrical cross-section normal across the trunk width (u in [0..1]).
    let cyl_x = (u - 0.5) * 2.0;
    let cyl_z = sqrt(max(1.0 - cyl_x * cyl_x * 0.82, 0.08));
    // Light direction tracks active celestial body with gentle inward glade bias.
    let light_x = clamp(sun_x * 0.72 - side_sign * 0.32, -0.92, 0.92);
    let ndl = clamp(cyl_x * light_x + cyl_z * 0.58, 0.0, 1.0);

    // Deep vertical oak bark fissures warped gently by organic grain noise.
    let warp = value_noise(vec2<f32>(u * 6.0, v * 12.0)) * 0.55;
    let ridge_a = sin((u * 26.0 + warp * 4.5) * 3.14159265) * 0.5 + 0.5;
    let ridge_b = value_noise(vec2<f32>(u * 18.0 + warp, v * 46.0));
    let bark_height = clamp(ridge_a * 0.58 + ridge_b * 0.42, 0.0, 1.0);
    let crevice = smoothstep(0.18, 0.74, bark_height);

    // Base bark shading combining cylindrical form and furrowed relief.
    var col = mix(bark.bark_shade.rgb, bark.bark_lit.rgb, ndl * (0.55 + 0.45 * crevice));
    col *= 0.76 + 0.30 * crevice;

    // Velvety emerald moss patches clinging to the lower trunk & glade-facing damp bark.
    let moss_noise = value_noise(vec2<f32>(u * 7.5 + 3.1, v * 14.0)) * 0.65
        + value_noise(vec2<f32>(u * 16.0, v * 30.0)) * 0.35;
    let low_bias = 1.0 - smoothstep(0.18, 0.78, v);
    let moss_mask = smoothstep(0.56 - low_bias * 0.22, 0.74 - low_bias * 0.16, moss_noise)
        * bark.details.x;
    let moss_shaded = bark.moss_color.rgb * (0.58 + 0.46 * ndl);
    col = mix(col, moss_shaded, clamp(moss_mask * 0.86, 0.0, 0.86));

    // Warm sunlit / cool moonlit rim light on the inner glade-facing silhouette edge!
    let inner_edge = select(smoothstep(0.66, 0.98, u), 1.0 - smoothstep(0.02, 0.34, u), side_sign > 0.0);
    let rim_strength = inner_edge * (0.32 + 0.42 * daylight + (1.0 - daylight) * 0.28);
    col = mix(col, bark.rim_color.rgb, clamp(rim_strength * 0.62, 0.0, 0.65));

    // Warm hollow-tree lantern bounce illuminating nearby bark at dusk & night.
    let lantern_glow = bark.details.y;
    if (lantern_glow > 0.01) {
        let d_lan = length(vec2<f32>((u - 0.5) * 1.4, (v - bark.details.z) * 4.2));
        let warm_bounce = exp(-d_lan * 3.0) * lantern_glow;
        col += vec3<f32>(1.0, 0.68, 0.24) * warm_bounce * 0.52;
    }

    // Subtle ground ambient occlusion near root base + gentle mist dimming on wrong answer.
    col *= 0.72 + 0.28 * smoothstep(0.0, 0.22, v);
    col *= 1.0 - bark.details.w * 0.18;

    return vec4<f32>(col, 1.0);
}
