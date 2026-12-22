// Procedural volumetric cumulus clouds & sea-of-clouds WGSL shader for Sky Harbor.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero exponential calls.

struct SkyCloudVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct SkyCloudUniform {
    lit_top: vec4<f32>,
    shade_mid: vec4<f32>,
    underbelly_tint: vec4<f32>,
    // x = elapsed_secs, y = daylight, z = azimuth_x, w = celebration_boost
    params: vec4<f32>,
    // x = scroll_speed, y = is_cloud_sea (0=billowing cloud, 1=horizon sea), z = seed, w = opacity
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: SkyCloudUniform;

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

fn fbm(p: vec2<f32>) -> f32 {
    var v = 0.0;
    v += 0.52 * vnoise(p);
    v += 0.30 * vnoise(p * 2.07 + vec2<f32>(7.3, 4.1));
    v += 0.18 * vnoise(p * 4.15 + vec2<f32>(13.7, 9.2));
    return v;
}

@fragment
fn fragment(in: SkyCloudVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);
    let t = u.params.x;
    let drift = t * u.style.x;
    let seed = u.style.z;

    var alpha = 0.0;
    var puff = 0.5;
    var billow_top = height_up;

    if u.style.y < 0.5 {
        // Individual fluffy multi-lobe cumulus cloud sculpted from 5 overlapping soft domes.
        let p = vec2<f32>((uv.x - 0.5) * 2.0, (height_up - 0.42) * 2.0);
        let d0 = length((p - vec2<f32>(0.0, 0.14)) * vec2<f32>(1.05, 1.25));
        let d1 = length((p - vec2<f32>(-0.42, -0.02)) * vec2<f32>(1.25, 1.45));
        let d2 = length((p - vec2<f32>(0.42, -0.04)) * vec2<f32>(1.25, 1.48));
        let d3 = length((p - vec2<f32>(-0.68, -0.18)) * vec2<f32>(1.60, 1.85));
        let d4 = length((p - vec2<f32>(0.68, -0.18)) * vec2<f32>(1.60, 1.85));
        let d_min = min(min(d0, min(d1, d2)), min(d3, d4));

        let n = fbm(vec2<f32>(uv.x * 4.4 + drift * 0.22 + seed, height_up * 3.8 + seed * 0.5));
        puff = n;
        let shape_d = d_min - (n - 0.5) * 0.24;
        // Soft flat-ish cloud base so clouds feel grounded in air currents.
        let base_cut = smoothstep(0.08, 0.30, height_up + (n - 0.5) * 0.10);
        let edge_fade = (1.0 - smoothstep(0.36, 0.72, shape_d)) * base_cut;
        alpha = edge_fade * u.style.w;
        billow_top = clamp(height_up * 0.78 + n * 0.34, 0.0, 1.0);
    } else {
        // Infinite horizon sea of clouds along the bottom of Sky Harbor.
        let wave_x = uv.x * 7.5 + drift + seed;
        let ridge = 0.50
            + 0.13 * sin(wave_x * 1.4)
            + 0.08 * sin(wave_x * 2.9 + 1.4)
            + 0.05 * cos(wave_x * 5.2 + seed);
        let n = fbm(vec2<f32>(wave_x * 1.25, height_up * 3.4 + seed));
        puff = n;
        let crest = ridge + (n - 0.5) * 0.24;
        alpha = (1.0 - smoothstep(crest - 0.18, crest + 0.10, height_up)) * u.style.w;
        billow_top = clamp(1.0 - (crest - height_up) * 1.65 + (n - 0.5) * 0.35, 0.0, 1.0);
    }

    if alpha < 0.004 {
        discard;
    }

    // Volumetric sun/moon shading: glowing silver-gold crest, soft mid-body, warm sunlit underbelly!
    let az = clamp(u.params.z * 0.65, -0.65, 0.65);
    let side_rim = clamp(0.5 + (uv.x - 0.5) * az * 0.85, 0.0, 1.0);
    let top_lit = smoothstep(0.24, 0.88, billow_top + (puff - 0.5) * 0.22);
    let belly = 1.0 - smoothstep(0.12, 0.58, height_up);

    var col = mix(u.shade_mid.rgb, u.lit_top.rgb, clamp(top_lit * 0.82 + side_rim * 0.22, 0.0, 1.0));
    col = mix(col, u.underbelly_tint.rgb, belly * 0.68);

    // Bright crisp sunlit upper rim + celebration golden warmth.
    let silver_lining = smoothstep(0.66, 0.96, billow_top) * (0.45 + 0.55 * u.params.y);
    col += vec3<f32>(0.18, 0.17, 0.14) * silver_lining;
    col += vec3<f32>(0.16, 0.12, 0.06) * u.params.w * (0.4 + 0.6 * top_lit);

    return vec4<f32>(max(col, vec3<f32>(0.0)), clamp(alpha, 0.0, 1.0));
}
