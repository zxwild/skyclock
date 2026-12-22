// Procedural limestone pyramid face WGSL shader:
// horizontal stone courses, weathering grain, gilded pyramidion cap with solar glint,
// dynamic ridge illumination, and lower atmospheric sand haze.

struct PyramidVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct DesertPyramidUniform {
    lit_color: vec4<f32>,
    shade_color: vec4<f32>,
    haze_color: vec4<f32>,
    gold_color: vec4<f32>,
    // x = face_lit [0..1], y = is_left_face (1.0 or 0.0), z = daylight_factor [0..1], w = sun_azimuth [-1..1]
    lighting: vec4<f32>,
    // x = courses count, y = aerial_haze [0..1], z = celebration_boost [0..1], w = sand_haze_dim [0..1]
    details: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> pyr: DesertPyramidUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q += dot(q, q + 34.5);
    return fract(q.x * q.y);
}

fn noise2(p: vec2<f32>) -> f32 {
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
fn fragment(in: PyramidVertexOutput) -> @location(0) vec4<f32> {
    // uv.x: 0.0 at outer slope edge -> 1.0 at central pyramid ridge.
    // uv.y: 0.0 at pyramid base -> 1.0 at golden apex.
    let u = clamp(in.uv.x, 0.0, 1.0);
    let v = clamp(in.uv.y, 0.0, 1.0);

    let face_lit = pyr.lighting.x;
    let daylight = pyr.lighting.z;
    let courses = max(pyr.details.x, 12.0);

    // Base stone tone interpolated smoothly between shaded & sunlit face palettes.
    var stone = mix(pyr.shade_color.rgb, pyr.lit_color.rgb, face_lit);

    // Horizontal limestone masonry courses with subtle staggered vertical joints.
    let row_id = floor(v * courses);
    let row_f = fract(v * courses);
    let course_groove = smoothstep(0.0, 0.14, row_f) * (1.0 - smoothstep(0.88, 1.0, row_f));

    // Tapered block count per row (fewer blocks near apex, more near base).
    let blocks_in_row = max(3.0, (1.0 - v * 0.82) * courses * 0.72);
    let col_coord = u * blocks_in_row + fract(row_id * 0.37) * 2.5;
    let col_id = floor(col_coord);
    let col_f = fract(col_coord);
    let joint = smoothstep(0.0, 0.08, col_f) * (1.0 - smoothstep(0.92, 1.0, col_f));

    // Individual weathered block tonal variation + fine desert sandstone grain.
    let block_var = (hash21(vec2<f32>(col_id, row_id)) - 0.5) * 0.11;
    let grain = (noise2(vec2<f32>(u * 42.0, v * 58.0)) - 0.5) * 0.09;
    let weather = noise2(vec2<f32>(u * 9.0 + 3.1, v * 12.0)) * 0.07;

    let mortar_shade = 0.88 + 0.12 * (course_groove * 0.72 + joint * 0.28);
    stone *= mortar_shade + block_var + grain - weather;

    // Crisp sunlit ridge bevel highlight along u -> 1.0 so the two pyramid faces meet cleanly.
    let ridge_edge = smoothstep(0.84, 1.0, u);
    stone += pyr.lit_color.rgb * ridge_edge * (0.06 + 0.12 * face_lit);

    // Slight vertical gradient (warmer/brighter near upper sunlit slopes).
    stone *= 0.93 + 0.11 * v;

    // Gilded pyramidion capstone (top ~13% of pyramid) with dynamic solar/lunar metallic sheen.
    let cap_mask = smoothstep(0.855, 0.875, v);
    let cap_ridge = smoothstep(0.75, 1.0, u);
    let sun_glint = pow(clamp(face_lit * 0.85 + 0.15, 0.0, 1.0), 1.8) * (0.55 + 0.45 * daylight);
    let gb_d = (u - 0.78) * 5.2;
    let glint_band = exp(-(gb_d * gb_d)) * sun_glint * (0.45 + 0.55 * pyr.details.z);
    let gold_lit = pyr.gold_color.rgb * (0.62 + 0.52 * face_lit + 0.24 * cap_ridge)
        + vec3<f32>(1.0, 0.96, 0.72) * (glint_band + pyr.details.z * 0.35);
    stone = mix(stone, gold_lit, cap_mask);

    // Aerial perspective & warm desert dust haze hugging the base of the pyramids.
    let base_haze = (1.0 - smoothstep(0.0, 0.42, v)) * (0.46 + 0.25 * pyr.details.y);
    let total_haze = clamp(base_haze + pyr.details.y * 0.22 + pyr.details.w * 0.28, 0.0, 0.78);
    let final_rgb = mix(stone, pyr.haze_color.rgb, total_haze);

    return vec4<f32>(final_rgb, 1.0);
}
