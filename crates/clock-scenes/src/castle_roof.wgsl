// Procedural medieval slate-shingle turret roof WGSL shader.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero pow().

struct CastleRoofVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct CastleRoofUniform {
    lit_slate: vec4<f32>,
    shade_slate: vec4<f32>,
    glint_color: vec4<f32>,
    // x = azimuth_x, y = daylight, z = elapsed_secs, w = celebration_boost
    params: vec4<f32>,
    // x = tile_cols, y = tile_rows, z = sheen_strength, w = tint_shift
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: CastleRoofUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(91.7, 217.3));
    q += dot(q, q + 29.53);
    return fract(q.x * q.y);
}

@fragment
fn fragment(in: CastleRoofVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);

    let rows = max(u.style.y, 2.0);
    let cols = max(u.style.x, 2.0);
    let row = floor(height_up * rows);
    let row_f = fract(height_up * rows);
    let stagger = (row - 2.0 * floor(row * 0.5)) * 0.5;
    let col = floor(uv.x * cols + stagger);
    let col_f = fract(uv.x * cols + stagger);

    // Scalloped shingle lip at the bottom edge of each row.
    let dx = (col_f - 0.5) * 2.0;
    let scallop = 1.0 - dx * dx;
    let edge_shadow = smoothstep(0.0, 0.24, row_f + (1.0 - scallop) * 0.12);
    let tile_sep = smoothstep(0.0, 0.08, col_f) * smoothstep(0.0, 0.08, 1.0 - col_f);
    let tile_var = hash21(vec2<f32>(col + 3.1, row + 7.9));

    // Conical shading responding to Sun/Moon azimuth.
    let light_dir = clamp(u.params.x * 0.90, -0.90, 0.90);
    let side_light = clamp(0.5 + (uv.x - 0.5) * light_dir * 1.65, 0.0, 1.0);
    let ridge_gloss = 1.0 - abs(uv.x - (0.5 + light_dir * 0.24)) * 2.6;
    let gloss_band = smoothstep(0.20, 0.95, ridge_gloss);
    let gloss_sharp = gloss_band * gloss_band;

    var col_rgb = mix(u.shade_slate.rgb, u.lit_slate.rgb, side_light * 0.85 + height_up * 0.15);
    col_rgb *= 0.86 + 0.24 * tile_var;
    col_rgb *= 0.68 + 0.32 * edge_shadow;
    col_rgb *= 0.84 + 0.16 * tile_sep;

    // Gentle sunlit or moonlit sheen along the slate ridge.
    let sheen = gloss_sharp * u.style.z * (0.42 + 0.58 * u.params.y + 0.35 * u.params.w);
    col_rgb += u.glint_color.rgb * sheen * 0.36;

    // Soft shadow near the eaves for crisp silhouette separation against sky & stone.
    let eave_ao = smoothstep(0.0, 0.14, height_up);
    col_rgb *= 0.78 + 0.22 * eave_ao;

    return vec4<f32>(max(col_rgb, vec3<f32>(0.0)), 1.0);
}
