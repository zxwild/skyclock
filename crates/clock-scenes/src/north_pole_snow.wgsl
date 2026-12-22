// Procedural sparkling Arctic snowdrifts & ice-shelf WGSL shader for North Pole.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero exponential calls.

struct NorthPoleSnowVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct NorthPoleSnowUniform {
    lit_snow: vec4<f32>,
    shade_snow: vec4<f32>,
    aurora_tint: vec4<f32>,
    lantern_glow: vec4<f32>,
    // x = elapsed_secs, y = daylight, z = azimuth_x, w = celebration_boost
    params: vec4<f32>,
    // x = aurora_strength, y = lantern_strength, z = drift_scale, w = unused
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: NorthPoleSnowUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q += dot(q, q + 34.53);
    return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

@fragment
fn fragment(in: NorthPoleSnowVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);
    let t = u.params.x;
    let day = clamp(u.params.y, 0.0, 1.0);
    let scale = max(u.style.z, 1.0);

    // Sculpted wind-swept snowdrifts with soft blue hollows.
    let drift_a = vnoise(vec2<f32>(uv.x * 6.5 * scale, height_up * 3.2));
    let drift_b = vnoise(vec2<f32>(uv.x * 14.0 * scale + 2.3, height_up * 6.0));
    let drift = drift_a * 0.65 + drift_b * 0.35;

    let slope_lit = clamp(0.32 + 0.46 * height_up + (drift - 0.5) * 0.42, 0.0, 1.0);
    var col = mix(u.shade_snow.rgb, u.lit_snow.rgb, slope_lit);

    // Crisp sunlit frost crust along top ridge of the snow shelf.
    let ridge_rim = smoothstep(0.80, 0.98, height_up);
    col += vec3<f32>(0.12, 0.14, 0.16) * ridge_rim * (0.45 + 0.55 * day);

    // Twinkling tiny circular diamond-dust frost sparkles (aspect-matched to 2400x190 shelf!).
    let spark_grid = vec2<f32>(uv.x * 420.0, height_up * 34.0);
    let cell = floor(spark_grid);
    let cell_f = fract(spark_grid);
    let rnd = hash21(cell);
    let jitter = vec2<f32>(hash21(cell + vec2<f32>(17.3, 4.1)), hash21(cell + vec2<f32>(9.7, 23.5)));
    let center = vec2<f32>(0.25, 0.25) + jitter * 0.50;
    let d_dot = length(cell_f - center);
    let dot_mask = 1.0 - smoothstep(0.06, 0.24, d_dot);
    let twinkle = 0.5 + 0.5 * sin(t * 3.2 + rnd * 31.0);
    let sparkle = smoothstep(0.89, 0.985, rnd) * smoothstep(0.55, 0.96, twinkle) * dot_mask;
    col += vec3<f32>(0.90, 0.98, 1.0) * sparkle * (0.60 + 0.40 * day + 0.45 * u.params.w);

    // Subtle emerald-cyan Aurora glow washing across the snowy ground at night.
    let aurora_wash = smoothstep(0.35, 0.98, height_up) * (0.65 + 0.35 * drift);
    col += u.aurora_tint.rgb * u.style.x * aurora_wash * 0.24;

    // Warm golden glow pools cast on the snow around the left igloo (u ≈ 0.31) & right pole lantern (u ≈ 0.69).
    let d_igloo = length(vec2<f32>((uv.x - 0.32) * 3.6, (height_up - 0.78) * 2.2));
    let d_pole = length(vec2<f32>((uv.x - 0.68) * 3.8, (height_up - 0.76) * 2.2));
    let pool_l = 1.0 - smoothstep(0.05, 0.58, d_igloo);
    let pool_r = 1.0 - smoothstep(0.05, 0.52, d_pole);
    let flicker = 0.92 + 0.08 * sin(t * 6.0 + uv.x * 8.0);
    col += u.lantern_glow.rgb * u.style.y * (pool_l * pool_l * 0.72 + pool_r * pool_r * 0.58) * flicker;

    // Celebration golden frost glow.
    col += vec3<f32>(0.14, 0.20, 0.18) * u.params.w * (0.3 + 0.7 * ridge_rim);

    return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
