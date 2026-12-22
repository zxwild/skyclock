// Procedural floating sky-island rock & timber pier WGSL shader for Sky Harbor.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero exponential calls.

struct SkyIslandVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct SkyIslandUniform {
    lit_color: vec4<f32>,
    shade_color: vec4<f32>,
    accent_color: vec4<f32>,
    lantern_glow: vec4<f32>,
    // x = azimuth_x, y = daylight, z = elapsed_secs, w = celebration_boost
    params: vec4<f32>,
    // x = surface_mode (0=floating rock island, 1=harbor timber planks),
    // y = detail_scale, z = lantern_strength, w = moss_or_rivet_amt
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: SkyIslandUniform;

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
fn fragment(in: SkyIslandVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);
    let light_dir = clamp(u.params.x * 0.82, -0.82, 0.82);
    let side_light = clamp(0.5 + (uv.x - 0.5) * light_dir * 1.35, 0.0, 1.0);
    let cyl = smoothstep(0.0, 0.38, uv.x) * smoothstep(0.0, 0.38, 1.0 - uv.x);
    let detail = max(u.style.y, 1.0);

    var col = vec3<f32>(0.5);

    if u.style.x < 0.5 {
        // Mode 0: Layered floating cliff rock with overhanging emerald grass/moss & crystal veins.
        let strata_n = vnoise(vec2<f32>(uv.x * 4.5 * detail, height_up * 2.4 * detail));
        let strata_y = height_up * 7.5 + (strata_n - 0.5) * 1.1;
        let ledge = fract(strata_y);
        let grain = vnoise(vec2<f32>(uv.x * 11.0 * detail, height_up * 11.0 * detail));

        let face_lit = clamp(0.24 + 0.44 * side_light + 0.22 * cyl + 0.16 * height_up, 0.0, 1.0);
        col = mix(u.shade_color.rgb, u.lit_color.rgb, face_lit);
        col *= 0.86 + 0.24 * grain;

        // Horizontal stratified cliff bevels.
        let ledge_top = smoothstep(0.72, 0.94, ledge);
        let ledge_crease = smoothstep(0.0, 0.14, ledge);
        col += vec3<f32>(0.06, 0.05, 0.04) * ledge_top * (0.4 + 0.6 * u.params.y);
        col *= 0.78 + 0.22 * ledge_crease;

        // Soft emerald moss & trailing ivy creeping down from the grassy top rim.
        let moss_wiggle = vnoise(vec2<f32>(uv.x * 9.0, 2.5)) * 0.24;
        let moss_lo = clamp(0.76 - u.style.w * 0.35 - moss_wiggle, 0.15, 0.82);
        let moss_hi = min(moss_lo + 0.14, 0.99);
        let moss_mask = smoothstep(moss_lo, moss_hi, height_up);
        col = mix(col, u.accent_color.rgb * (0.70 + 0.36 * face_lit), moss_mask * 0.88);

        // Deep underside shadow toward the floating tapered tip.
        let tip_shade = smoothstep(0.0, 0.42, height_up);
        col *= 0.68 + 0.32 * tip_shade;
    } else {
        // Mode 1: Warm storybook timber pier planks with subtle grain & brass rivets.
        let plank_rows = 4.5 * detail;
        let row = floor(height_up * plank_rows);
        let row_f = fract(height_up * plank_rows);
        let plank_id = hash21(vec2<f32>(row + 3.1, 7.7));
        let wood_grain = vnoise(vec2<f32>(uv.x * 16.0, height_up * 42.0 + plank_id * 5.0));

        let seam = smoothstep(0.0, 0.10, row_f) * smoothstep(0.0, 0.10, 1.0 - row_f);
        let face_lit = clamp(0.32 + 0.38 * side_light + 0.30 * height_up, 0.0, 1.0);
        col = mix(u.shade_color.rgb, u.lit_color.rgb, face_lit);
        col *= 0.88 + 0.16 * plank_id + 0.12 * (wood_grain - 0.5);
        col = mix(u.shade_color.rgb * 0.52, col, 0.35 + 0.65 * seam);

        // Gleaming brass bolts along plank ends.
        let bolt_x = fract(uv.x * 6.0);
        let bolt_d = length(vec2<f32>(bolt_x - 0.5, row_f - 0.5));
        let bolt = 1.0 - smoothstep(0.06, 0.13, bolt_d);
        col = mix(col, u.accent_color.rgb, bolt * u.style.w * 0.72);
    }

    // Warm golden harbor lantern bounce at dusk & night.
    let flicker = 0.92 + 0.08 * sin(u.params.z * 5.8 + uv.x * 5.0);
    let lantern_reach = smoothstep(0.35, 0.98, height_up);
    col += u.lantern_glow.rgb * u.style.z * lantern_reach * flicker * 0.38;

    // Celebration golden shimmer.
    col += vec3<f32>(0.18, 0.14, 0.06) * u.params.w * (0.3 + 0.7 * height_up);

    return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
