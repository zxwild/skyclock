// Procedural medieval castle ashlar masonry WGSL shader.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero pow().

struct CastleStoneVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct CastleStoneUniform {
    lit_stone: vec4<f32>,
    shade_stone: vec4<f32>,
    moss_tint: vec4<f32>,
    torch_glow: vec4<f32>,
    // x = azimuth_x, y = daylight, z = elapsed_secs, w = celebration_boost
    params: vec4<f32>,
    // x = block_scale_x, y = block_scale_y, z = torch_strength, w = moss_height
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: CastleStoneUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q += dot(q, q + 34.53);
    return fract(q.x * q.y);
}

fn value_noise(p: vec2<f32>) -> f32 {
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
fn fragment(in: CastleStoneVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    // Bevy 2D mesh UV: y=0 at top, y=1 at bottom.
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);

    let bx = max(u.style.x, 1.0);
    let by = max(u.style.y, 1.0);
    let row = floor(height_up * by);
    let row_f = fract(height_up * by);
    let stagger = (row - 2.0 * floor(row * 0.5)) * 0.5;
    let col = floor(uv.x * bx + stagger);
    let col_f = fract(uv.x * bx + stagger);

    let block_id = hash21(vec2<f32>(col + 13.7, row + 5.3));
    let stone_grain = value_noise(vec2<f32>(uv.x * bx * 5.0, height_up * by * 5.0)) * 0.65
        + value_noise(vec2<f32>(uv.x * bx * 12.0, height_up * by * 12.0)) * 0.35;

    // Mortar seams with subtle weathered irregularity.
    let mortar_h = smoothstep(0.0, 0.08, row_f) * smoothstep(0.0, 0.08, 1.0 - row_f);
    let mortar_v = smoothstep(0.0, 0.055, col_f) * smoothstep(0.0, 0.055, 1.0 - col_f);
    let block_mask = mortar_h * mortar_v;
    let bevel_top = smoothstep(0.76, 0.96, row_f) * block_mask;
    let bevel_bot = smoothstep(0.04, 0.24, row_f);

    // Directional side shading synchronized to Sun/Moon azimuth.
    let light_dir = clamp(u.params.x * 0.85, -0.85, 0.85);
    let side_light = clamp(0.5 + (uv.x - 0.5) * light_dir * 1.45, 0.0, 1.0);
    let cyl_shade = smoothstep(0.0, 0.42, uv.x) * smoothstep(0.0, 0.42, 1.0 - uv.x);
    let face_lit = clamp(0.30 + 0.46 * side_light + 0.24 * cyl_shade, 0.0, 1.0);

    var col_rgb = mix(u.shade_stone.rgb, u.lit_stone.rgb, face_lit);
    // Subtle per-block tone variation and chisel grain.
    col_rgb *= 0.88 + 0.22 * block_id + 0.14 * (stone_grain - 0.5);
    col_rgb += vec3<f32>(0.055, 0.052, 0.046) * bevel_top * (0.45 + 0.55 * u.params.y);
    col_rgb *= 0.74 + 0.26 * bevel_bot;

    // Recessed mortar groove darkening.
    let mortar_col = u.shade_stone.rgb * 0.54;
    col_rgb = mix(mortar_col, col_rgb, 0.40 + 0.60 * block_mask);

    // Subtle mossy weathering creeping up from the foundation (strictly ascending smoothstep).
    let moss_n = value_noise(vec2<f32>(uv.x * 8.5, height_up * 10.0));
    let moss_hi = max(u.style.w + 0.10, 0.12);
    let moss_band = 1.0 - smoothstep(0.0, moss_hi, height_up + (moss_n - 0.5) * 0.16);
    col_rgb = mix(col_rgb, u.moss_tint.rgb * (0.68 + 0.35 * face_lit), moss_band * 0.50);

    // Warm flickering torchlight bounce climbing up the walls at dusk & night.
    let flicker = 0.90 + 0.10 * sin(u.params.z * 7.2 + uv.x * 6.0);
    let torch_x = 1.0 - smoothstep(0.05, 0.85, abs(uv.x - 0.5) * 1.4);
    let torch_y = 1.0 - smoothstep(0.06, 0.82, height_up);
    let torch_amt = u.style.z * torch_x * torch_y * flicker * (0.85 + 0.35 * u.params.w);
    col_rgb += u.torch_glow.rgb * torch_amt * 0.44;

    // Celebration golden rim shimmer.
    col_rgb += vec3<f32>(0.24, 0.19, 0.09) * u.params.w * (0.3 + 0.7 * bevel_top);

    return vec4<f32>(max(col_rgb, vec3<f32>(0.0)), 1.0);
}
