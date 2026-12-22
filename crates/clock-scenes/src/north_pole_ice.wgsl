// Procedural crystalline Arctic icebergs & snow-block igloo WGSL shader for North Pole.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero exponential calls.

struct NorthPoleIceVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct NorthPoleIceUniform {
    lit_ice: vec4<f32>,
    shade_ice: vec4<f32>,
    aurora_tint: vec4<f32>,
    hearth_glow: vec4<f32>,
    // x = azimuth_x, y = daylight, z = elapsed_secs, w = celebration_boost
    params: vec4<f32>,
    // x = mode (0=crystal iceberg, 1=snow-block igloo),
    // y = facet_or_block_scale, z = aurora_strength, w = hearth_strength
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: NorthPoleIceUniform;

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
fn fragment(in: NorthPoleIceVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);
    let light_dir = clamp(u.params.x * 0.85, -0.85, 0.85);
    let side_light = clamp(0.5 + (uv.x - 0.5) * light_dir * 1.45, 0.0, 1.0);
    let day = clamp(u.params.y, 0.0, 1.0);

    var col = vec3<f32>(0.8);

    if u.style.x < 0.5 {
        // Mode 0: Crisp faceted crystalline glacial iceberg with sunlit & shaded crystal planes.
        let main_ridge = 0.48 + (height_up - 0.5) * 0.14;
        let left_plane = 1.0 - smoothstep(main_ridge - 0.025, main_ridge + 0.025, uv.x);
        let sub_ridge_l = 0.26 + height_up * 0.14;
        let sub_ridge_r = 0.74 - height_up * 0.12;
        let far_left = 1.0 - smoothstep(sub_ridge_l - 0.02, sub_ridge_l + 0.02, uv.x);
        let far_right = smoothstep(sub_ridge_r - 0.02, sub_ridge_r + 0.02, uv.x);

        let lit_l = clamp(0.76 - light_dir * 0.34, 0.24, 1.0);
        let lit_r = clamp(0.42 + light_dir * 0.34, 0.16, 0.96);
        var facet_lit = mix(lit_r, lit_l, left_plane);
        // Secondary crystalline bevel planes on outer shoulders.
        facet_lit = mix(facet_lit, clamp(lit_l * 0.78, 0.18, 0.92), far_left * 0.65);
        facet_lit = mix(facet_lit, clamp(lit_r * 0.72, 0.12, 0.85), far_right * 0.65);

        let scale = max(u.style.y, 1.0);
        let frost_grain = vnoise(vec2<f32>(uv.x * 7.0 * scale, height_up * 9.0 * scale));
        // Sharp luminous crystal ridge edges where ice planes meet.
        let edge_main = 1.0 - smoothstep(0.0, 0.028, abs(uv.x - main_ridge));
        let edge_l = 1.0 - smoothstep(0.0, 0.022, abs(uv.x - sub_ridge_l));
        let edge_r = 1.0 - smoothstep(0.0, 0.022, abs(uv.x - sub_ridge_r));
        let ridge_glint = clamp(edge_main * 0.9 + (edge_l + edge_r) * 0.45, 0.0, 1.0);

        // Deep glacial cyan refraction near waterline + crisp white snow crest near summit.
        let waterline = 1.0 - smoothstep(0.0, 0.34, height_up);
        let snow_cap = smoothstep(0.66, 0.93, height_up + (frost_grain - 0.5) * 0.10);

        col = mix(u.shade_ice.rgb, u.lit_ice.rgb, clamp(facet_lit + (frost_grain - 0.5) * 0.08, 0.0, 1.0));
        col = mix(col, vec3<f32>(0.14, 0.56, 0.80) * (0.42 + 0.58 * day), waterline * 0.48);
        col = mix(col, u.lit_ice.rgb * 1.10, snow_cap * 0.46);
        col += vec3<f32>(0.18, 0.24, 0.28) * ridge_glint * (0.35 + 0.65 * day);

        // Soft Aurora Borealis sheen reflecting off icy crystal facets at twilight & night!
        let aurora_rim = smoothstep(0.24, 0.96, height_up) * (0.35 + 0.65 * facet_lit);
        col += u.aurora_tint.rgb * u.style.z * aurora_rim * 0.36;
    } else {
        // Mode 1: Cozy curved snow-block igloo dome with warm lantern hearth glowing through the snow!
        let nx = (uv.x - 0.5) * 2.0;
        let rows = 5.5 * max(u.style.y, 1.0);
        let row = floor(height_up * rows);
        let row_f = fract(height_up * rows);
        let stagger = (row - 2.0 * floor(row * 0.5)) * 0.5;
        let cols = 4.5 + (1.0 - height_up) * 3.0;
        let col_f = fract(uv.x * cols + stagger);

        let seam_h = smoothstep(0.0, 0.09, row_f) * smoothstep(0.0, 0.09, 1.0 - row_f);
        let seam_v = smoothstep(0.0, 0.07, col_f) * smoothstep(0.0, 0.07, 1.0 - col_f);
        let block_mask = seam_h * seam_v;
        let block_id = hash21(vec2<f32>(floor(uv.x * cols + stagger) + 3.0, row + 9.0));

        let dome_shade = smoothstep(0.0, 0.42, uv.x) * smoothstep(0.0, 0.42, 1.0 - uv.x);
        let lit = clamp(0.28 + 0.40 * side_light + 0.24 * dome_shade + 0.16 * height_up, 0.0, 1.0);
        col = mix(u.shade_ice.rgb, u.lit_ice.rgb, lit);
        col *= 0.92 + 0.12 * block_id;
        col = mix(u.shade_ice.rgb * 0.72, col, 0.45 + 0.55 * block_mask);

        // Warm cozy hearth lantern radiating softly through the lower snow blocks at dusk & night!
        let flicker = 0.92 + 0.08 * sin(u.params.z * 6.5 + uv.x * 4.0);
        let hearth_d = length(vec2<f32>(nx * 0.85, height_up * 1.15));
        let hearth_mask = 1.0 - smoothstep(0.08, 0.92, hearth_d);
        col += u.hearth_glow.rgb * u.style.w * hearth_mask * hearth_mask * flicker * 0.78;
        col += u.aurora_tint.rgb * u.style.z * smoothstep(0.55, 0.98, height_up) * 0.18;
    }

    // Celebration icy-golden sparkle shimmer.
    col += vec3<f32>(0.18, 0.24, 0.22) * u.params.w * (0.35 + 0.65 * height_up);

    return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
