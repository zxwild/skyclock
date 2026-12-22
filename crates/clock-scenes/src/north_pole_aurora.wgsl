// Procedural dancing Aurora Borealis curtains WGSL shader for North Pole.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero exponential calls.

struct NorthPoleAuroraVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct NorthPoleAuroraUniform {
    aurora_low: vec4<f32>,
    aurora_mid: vec4<f32>,
    aurora_high: vec4<f32>,
    // x = elapsed_secs, y = visibility [0..1], z = celebration_boost, w = daylight
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: NorthPoleAuroraUniform;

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

fn curtain_layer(uv: vec2<f32>, t: f32, freq: f32, base_h: f32, phase: f32) -> vec2<f32> {
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);
    let wave = sin(uv.x * freq + t * 0.42 + phase) * 0.11
        + sin(uv.x * freq * 2.15 - t * 0.64 + phase * 1.4) * 0.055
        + (vnoise(vec2<f32>(uv.x * 5.0 + t * 0.14, phase)) - 0.5) * 0.09;
    let ribbon_y = height_up - (base_h + wave);

    // Bright crisp lower aurora edge fading softly upward into shimmering vertical rays.
    let lower_cut = smoothstep(-0.04, 0.06, ribbon_y);
    let upper_fade = 1.0 - smoothstep(0.05, 0.46, ribbon_y);
    let ray_x = uv.x * 26.0 + sin(uv.x * 7.0 + t * 0.55 + phase) * 2.4;
    let ray_n = vnoise(vec2<f32>(ray_x, t * 0.32 + phase)) * 0.65
        + vnoise(vec2<f32>(ray_x * 2.2, -t * 0.48 + phase)) * 0.35;
    let rays = 0.45 + 0.55 * smoothstep(0.26, 0.82, ray_n);

    let intensity = lower_cut * upper_fade * rays;
    let grad_h = clamp((ribbon_y + 0.02) / 0.44, 0.0, 1.0);
    return vec2<f32>(intensity, grad_h);
}

@fragment
fn fragment(in: NorthPoleAuroraVertexOutput) -> @location(0) vec4<f32> {
    let vis = clamp(u.params.y, 0.0, 1.0);
    if vis < 0.004 {
        discard;
    }

    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let t = u.params.x;
    let celeb = u.params.z;

    let c1 = curtain_layer(uv, t, 6.2, 0.30, 0.0);
    let c2 = curtain_layer(uv, t * 1.15, 8.4, 0.46, 2.1);
    let c3 = curtain_layer(uv, t * 0.85, 4.8, 0.18, 4.3);

    // Soft side fade so curtains float gracefully inside the sky dome.
    let edge_x = smoothstep(0.02, 0.16, uv.x) * smoothstep(0.02, 0.16, 1.0 - uv.x);

    let col1 = mix(
        mix(u.aurora_low.rgb, u.aurora_mid.rgb, smoothstep(0.08, 0.52, c1.y)),
        u.aurora_high.rgb,
        smoothstep(0.45, 0.92, c1.y),
    );
    let col2 = mix(
        mix(u.aurora_mid.rgb, u.aurora_low.rgb, smoothstep(0.05, 0.45, c2.y)),
        u.aurora_high.rgb,
        smoothstep(0.40, 0.88, c2.y),
    );
    let col3 = mix(u.aurora_low.rgb, u.aurora_high.rgb, smoothstep(0.12, 0.84, c3.y));

    let total_rgb = col1 * c1.x * 0.86 + col2 * c2.x * 0.68 + col3 * c3.x * 0.56;
    let alpha_raw = clamp((c1.x * 0.68 + c2.x * 0.52 + c3.x * 0.42) * edge_x, 0.0, 0.92);
    let boost = 1.0 + 0.42 * celeb;
    let alpha = clamp(alpha_raw * vis * boost, 0.0, 0.88);

    if alpha < 0.004 {
        discard;
    }

    return vec4<f32>(max(total_rgb * boost, vec3<f32>(0.0)), alpha);
}
