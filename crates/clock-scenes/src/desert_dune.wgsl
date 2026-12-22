// Procedural sculpted desert sand dune WGSL shader:
// crisp sunlit ridge crest, wind-carved sand ripples on windward slope,
// colored leeward shadow (violet-blue by day, deep indigo by night),
// warm torch bounce near oasis, and optional sand-mist dimming.

struct DuneVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct DesertDuneUniform {
    sunlit_color: vec4<f32>,
    shadow_color: vec4<f32>,
    crest_rim_color: vec4<f32>,
    haze_color: vec4<f32>,
    // x = sun_azimuth [-1..1], y = daylight [0..1], z = elapsed_secs, w = ripple_scale
    params: vec4<f32>,
    // x = ridge_freq, y = ridge_phase, z = distance_haze [0..1], w = sand_mist_dim [0..1]
    contour: vec4<f32>,
    // x = torch_u [0..1], y = torch_strength [0..1], z = celebration_boost, w = layer_depth
    accent: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> dune: DesertDuneUniform;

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
fn fragment(in: DuneVertexOutput) -> @location(0) vec4<f32> {
    // uv.x = horizontal ribbon position [0..1]; uv.y = 0 at bottom -> 1.0 right along crest edge.
    let u = in.uv.x;
    let v = in.uv.y;
    let sun_x = dune.params.x;
    let daylight = dune.params.y;
    let time_s = dune.params.z;
    let ripple_scale = dune.params.w;

    // Derivative of the dune ridge wave determines windward vs leeward slope facing the sun!
    let wave_arg = u * 6.2831853 * dune.contour.x + dune.contour.y;
    let slope_dir = cos(wave_arg) + 0.45 * cos(wave_arg * 2.05 + 0.8);
    // Sunlit side flips smoothly as sun travels from east (sun_x < 0) to west (sun_x > 0).
    let sun_bias = mix(0.55, -0.55, clamp(sun_x * 0.5 + 0.5, 0.0, 1.0));
    let slip_face = smoothstep(-0.32, 0.42, slope_dir * sign(sun_bias + 0.001) + (v - 0.58) * 0.65);

    // Sculpted S-curve shadow edge descending diagonally from the sharp ridge crest.
    let ridge_shadow_band = smoothstep(0.15, 0.88, slip_face);
    var col = mix(dune.shadow_color.rgb, dune.sunlit_color.rgb, ridge_shadow_band);

    // Fine wind-carved sand ripples across windward sunlit slopes.
    let warp = value_noise(vec2<f32>(u * 14.0, v * 8.0)) * 0.45;
    let ripple_phase = (v * 34.0 + u * 16.0 + warp * 5.0) * ripple_scale;
    let ripple = sin(ripple_phase) * 0.5 + 0.5;
    let ripple_strength = (0.045 + 0.055 * ridge_shadow_band) * smoothstep(0.10, 0.92, v);
    col *= 1.0 + (ripple - 0.5) * ripple_strength;

    // Subtle crystalline sand grain sparkle in bright daylight.
    let grain = (value_noise(vec2<f32>(u * 160.0, v * 75.0)) - 0.5) * 0.045;
    let sparkle = smoothstep(0.955, 0.995, hash21(floor(vec2<f32>(u * 380.0, v * 160.0 + sin(time_s * 0.4) * 0.05))))
        * daylight * ridge_shadow_band * 0.16;
    col += vec3<f32>(grain) + vec3<f32>(1.0, 0.94, 0.74) * sparkle;

    // Crisp luminous wind-blown crest rim highlight right along the top ridge (v -> 1.0).
    let crest_rim = smoothstep(0.90, 0.995, v) * (0.35 + 0.65 * ridge_shadow_band);
    col = mix(col, dune.crest_rim_color.rgb, crest_rim * 0.52);

    // Depth darkening gently toward the bottom of the frame for rich foreground grounding.
    col *= 0.82 + 0.18 * smoothstep(0.0, 0.72, v);

    // Warm flickering oasis torchlight bounce on nearby foreground/midground sand at dusk & night!
    let torch_strength = dune.accent.y;
    if (torch_strength > 0.01) {
        let d_torch = length(vec2<f32>((u - dune.accent.x) * 4.5, (v - 0.78) * 1.4));
        let bounce = exp(-d_torch * 2.6) * torch_strength;
        col += vec3<f32>(1.0, 0.56, 0.16) * bounce * 0.34;
    }

    // Distance atmospheric haze + gentle sand-mist veil during correction feedback.
    let haze = clamp(dune.contour.z * smoothstep(0.45, 1.0, v) + dune.contour.w * 0.25, 0.0, 0.55);
    col = mix(col, dune.haze_color.rgb, haze);

    return vec4<f32>(col, 1.0);
}
