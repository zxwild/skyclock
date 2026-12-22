// Procedural aquarium sandy seabed WGSL shader:
// coral-sand dunes, fine grain & smooth shell flecks, animated projected caustic web,
// warm pearl/treasure glow bounce at dusk & night, and subtle underwater horizon haze.
// Metal-safe: zero pow() calls and strictly ascending smoothstep() ranges.

struct SandVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct AquariumSandUniform {
    lit_sand: vec4<f32>,
    shade_sand: vec4<f32>,
    caustic_color: vec4<f32>,
    haze_color: vec4<f32>,
    // x = azimuth_x [-1..1], y = daylight [0..1], z = elapsed_secs, w = celebration_boost
    params: vec4<f32>,
    // x = wave_freq, y = wave_phase, z = distance_haze [0..1], w = pearl_glow_strength [0..1]
    contour: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> sand: AquariumSandUniform;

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
fn fragment(in: SandVertexOutput) -> @location(0) vec4<f32> {
    // Horizon ribbon UVs: u in [0..1] left->right, v = 0 bottom -> 1 crest ridge.
    let u = in.uv.x;
    let v = in.uv.y;
    let sun_x = sand.params.x;
    let daylight = sand.params.y;
    let time_s = sand.params.z;
    let celeb = sand.params.w;

    // Sculpted sandy mound lighting following the active sun/moon azimuth.
    let arg = u * 6.2831853 * sand.contour.x + sand.contour.y;
    let slope = cos(arg) + 0.35 * cos(arg * 2.15 + 0.6);
    let sun_bias = mix(0.55, -0.55, clamp(sun_x * 0.5 + 0.5, 0.0, 1.0));
    let lit_t = smoothstep(-0.42, 0.52, slope * sign(sun_bias + 0.001) + (v - 0.45) * 0.80);

    var col = mix(sand.shade_sand.rgb, sand.lit_sand.rgb, lit_t);

    // Subtle coral-sand ripples & organic mineral flecks.
    let warp = value_noise(vec2<f32>(u * 18.0, v * 10.0)) * 0.4;
    let ripple = sin(v * 32.0 + u * 12.0 + warp * 4.5) * 0.5 + 0.5;
    col *= 0.94 + 0.08 * ripple;

    let grain = (value_noise(vec2<f32>(u * 170.0, v * 90.0)) - 0.5) * 0.05;
    let speck = smoothstep(0.94, 0.99, hash21(floor(vec2<f32>(u * 290.0, v * 130.0))));
    col += vec3<f32>(grain) + vec3<f32>(0.96, 0.94, 0.86) * speck * 0.08;

    // Animated dancing caustic web projected onto the sandy floor!
    let c_p1 = vec2<f32>(u * 22.0 + time_s * 0.32, v * 11.0 - time_s * 0.24);
    let c_p2 = vec2<f32>(u * 17.0 - time_s * 0.28, v * 14.0 + time_s * 0.18);
    let n1 = abs(value_noise(c_p1) - 0.5) * 2.0;
    let n2 = abs(value_noise(c_p2) - 0.5) * 2.0;
    let web = 1.0 - smoothstep(0.06, 0.34, min(n1, n2));
    let web_mask = smoothstep(0.18, 0.92, v) * (0.28 + 0.72 * daylight + celeb * 0.40);
    col += sand.caustic_color.rgb * web * web_mask * 0.34;

    // Soft bright sandy ridge rim highlight.
    let rim = smoothstep(0.88, 0.995, v) * (0.45 + 0.55 * lit_t);
    col = mix(col, sand.lit_sand.rgb * 1.12, rim * 0.36);

    // Warm golden glow bounce from the central pearl treasure chest at dusk & night!
    let pearl_glow = sand.contour.w;
    if (pearl_glow > 0.01) {
        let d_pearl = length(vec2<f32>((u - 0.50) * 6.0, (v - 0.82) * 1.8));
        let bounce = exp(-d_pearl * 2.5) * pearl_glow;
        col += vec3<f32>(1.0, 0.86, 0.48) * bounce * 0.44;
    }

    // Subtle grounding & underwater depth haze along distant crest.
    col *= 0.80 + 0.20 * smoothstep(0.0, 0.65, v);
    col = mix(col, sand.haze_color.rgb, clamp(sand.contour.z * smoothstep(0.45, 1.0, v), 0.0, 0.50));

    return vec4<f32>(col, 1.0);
}
