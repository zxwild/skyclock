// Procedural mossy woodland glade floor WGSL shader:
// rolling emerald moss contours, organic woodland floor grain, morning dew sparkle,
// bioluminescent mushroom ground bounce at night, and atmospheric horizon mist.

struct GladeVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct ForestGladeUniform {
    lit_moss: vec4<f32>,
    deep_moss: vec4<f32>,
    crest_rim: vec4<f32>,
    mist_color: vec4<f32>,
    // x = sun_azimuth, y = daylight, z = elapsed_secs, w = dew_shimmer [0..1]
    params: vec4<f32>,
    // x = wave_freq, y = wave_phase, z = distance_haze [0..1], w = biolum_strength [0..1]
    contour: vec4<f32>,
    // x = celebration_boost, y = wrong_dim, z = glow_u_left, w = glow_u_right
    accent: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> glade: ForestGladeUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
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
fn fragment(in: GladeVertexOutput) -> @location(0) vec4<f32> {
    let u = in.uv.x;
    let v = in.uv.y;
    let sun_x = glade.params.x;
    let daylight = glade.params.y;
    let time_s = glade.params.z;
    let dew = glade.params.w;

    // Rolling mossy hill slope lighting tracking the sun/moon azimuth.
    let arg = u * 6.2831853 * glade.contour.x + glade.contour.y;
    let slope = cos(arg) + 0.35 * cos(arg * 2.1 + 0.7);
    let sun_dir = mix(0.55, -0.55, clamp(sun_x * 0.5 + 0.5, 0.0, 1.0));
    let lit_t = smoothstep(-0.45, 0.55, slope * sign(sun_dir + 0.001) + (v - 0.45) * 0.85);

    var col = mix(glade.deep_moss.rgb, glade.lit_moss.rgb, lit_t);

    // Multi-scale velvety moss tufts & woodland leaf-litter texture.
    let clump = value_noise(vec2<f32>(u * 28.0, v * 14.0));
    let fine_moss = value_noise(vec2<f32>(u * 110.0, v * 58.0));
    col *= 0.88 + 0.16 * clump + 0.08 * fine_moss;

    // Soft dappled sunlight pools filtering through overhead canopy during day.
    let dapple_n = value_noise(vec2<f32>(u * 12.0 + sin(time_s * 0.25) * 0.08, v * 6.0));
    let dapple = smoothstep(0.54, 0.82, dapple_n) * daylight * smoothstep(0.25, 0.95, v);
    col += vec3<f32>(0.24, 0.28, 0.10) * dapple * 0.36;

    // Morning dew sparkles along the mossy surface.
    let spark_cell = floor(vec2<f32>(u * 300.0, v * 120.0));
    let sparkle = smoothstep(0.95, 0.995, hash21(spark_cell))
        * (0.5 + 0.5 * sin(time_s * 2.8 + hash21(spark_cell + 7.1) * 6.2831))
        * dew * smoothstep(0.30, 0.96, v);
    col += vec3<f32>(0.88, 1.0, 0.92) * sparkle * 0.32;

    // Soft sunlit/moonlit mossy ridge rim right along the crest.
    let rim = smoothstep(0.88, 0.995, v) * (0.40 + 0.60 * lit_t);
    col = mix(col, glade.crest_rim.rgb, rim * 0.46);

    // Bioluminescent mushroom light pools bathing the mossy floor at night & celebration!
    let biolum = clamp(glade.contour.w + glade.accent.x * 0.55, 0.0, 1.35);
    if (biolum > 0.01) {
        let d_left = length(vec2<f32>((u - glade.accent.z) * 5.2, (v - 0.72) * 1.9));
        let d_right = length(vec2<f32>((u - glade.accent.w) * 5.2, (v - 0.72) * 1.9));
        let pool_l = exp(-d_left * 2.4) * biolum;
        let pool_r = exp(-d_right * 2.4) * biolum;
        col += vec3<f32>(0.18, 0.96, 0.78) * pool_l * 0.32;
        col += vec3<f32>(0.58, 0.46, 1.0) * pool_r * 0.28;
    }

    // Ground grounding & atmospheric depth mist.
    col *= 0.76 + 0.24 * smoothstep(0.0, 0.65, v);
    let mist = clamp(glade.contour.z * smoothstep(0.45, 1.0, v) + glade.accent.y * 0.22, 0.0, 0.58);
    col = mix(col, glade.mist_color.rgb, mist);

    return vec4<f32>(col, 1.0);
}
