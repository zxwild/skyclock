// Procedural coral reef branch WGSL shader:
// cylindrical volume shading, porous polyp micro-texture, warm sunlit tips by day,
// and pulsing fluorescent coral bioluminescence at dusk/night and celebration!
// Metal-safe: zero pow() calls and strictly ascending smoothstep() ranges.

struct CoralVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct AquariumCoralUniform {
    day_color: vec4<f32>,
    tip_color: vec4<f32>,
    biolum_color: vec4<f32>,
    shade_color: vec4<f32>,
    // x = daylight [0..1], y = biolum_strength [0..1.4], z = elapsed_secs, w = phase
    params: vec4<f32>,
    // x = azimuth_x [-1..1], y = celebration, z = wrong_dim, w = pore_scale
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> coral: AquariumCoralUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q += dot(q, q + 41.27);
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
fn fragment(in: CoralVertexOutput) -> @location(0) vec4<f32> {
    let u = clamp(in.uv.x, 0.0, 1.0);
    let v = clamp(in.uv.y, 0.0, 1.0);
    let daylight = coral.params.x;
    let biolum = coral.params.y;
    let time_s = coral.params.z;
    let phase = coral.params.w;
    let sun_x = coral.style.x;
    let pore_scale = max(coral.style.w, 1.0);

    // Cylindrical rounding across branch width (u in [0..1]).
    let cx = (u - 0.5) * 2.0;
    let cz = sqrt(max(1.0 - min(cx * cx * 0.85, 0.90), 0.10));
    let nrm = normalize(vec3<f32>(cx * 0.82, 0.28 + (v - 0.5) * 0.22, cz));
    let light_dir = normalize(vec3<f32>(sun_x * 0.65, 0.68, 0.58));
    let ndl = clamp(dot(nrm, light_dir), 0.0, 1.0);

    // Porous coral polyp texture.
    let p_n = value_noise(vec2<f32>(u * 14.0 * pore_scale + phase, v * 20.0 * pore_scale));
    let polyp = smoothstep(0.56, 0.84, p_n);
    let pore = 1.0 - smoothstep(0.18, 0.42, p_n);

    // Blend base coral color toward bright growing tips near v -> 1.0.
    let base_col = mix(coral.day_color.rgb, coral.tip_color.rgb, smoothstep(0.45, 0.96, v));
    let shaded = mix(coral.shade_color.rgb, base_col, 0.36 + 0.64 * ndl) * (0.90 + 0.16 * polyp - 0.12 * pore);

    // Gentle grounding near seabed attachment (v -> 0.0) and ambient darkening at night.
    var col = shaded * (0.68 + 0.32 * smoothstep(0.0, 0.24, v)) * mix(0.38, 1.0, daylight);

    // Pulsing fluorescent coral bioluminescence at dusk/night & celebration!
    let pulse = 0.78 + 0.22 * sin(time_s * 1.9 + phase);
    let glow_eff = clamp(biolum * pulse * (1.0 - coral.style.z * 0.65) + coral.style.y * 0.52, 0.0, 1.5);
    if (glow_eff > 0.01) {
        let tip_glow = smoothstep(0.38, 0.98, v) * 0.88 + 0.16;
        let polyp_glow = polyp * 0.75;
        col += coral.biolum_color.rgb * (tip_glow + polyp_glow) * glow_eff * 0.68;
    }

    return vec4<f32>(col, 1.0);
}
