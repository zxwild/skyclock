// Warm Mediterranean golden-cream sand cove with wet mirror-like swash band,
// wind-sculpted micro-ripples, and sunlit circular quartz micro-sparkles.

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct BeachSandUniform {
    dry_sand: vec4<f32>,
    wet_sand: vec4<f32>,
    sky_reflect: vec4<f32>,
    shadow_tint: vec4<f32>,
    // x = elapsed_secs, y = daylight [0..1], z = active_celestial_u [0..1], w = aspect_ratio
    params: vec4<f32>,
    // x = twilight [0..1], y = celebration [0..1], z = unused, w = unused
    extra: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> sand: BeachSandUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(127.1, 311.7));
    q = q + dot(q, q.yx + 19.19);
    return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv; // Top-down: v = 0 at shoreline contour, v = 1 at bottom of screen.
    let t = sand.params.x;
    let day = sand.params.y;
    let cel_u = sand.params.z;
    let aspect = max(sand.params.w, 1.0);
    let twilight = sand.extra.x;
    let celeb = sand.extra.y;

    let px = uv.x * aspect;

    // Wind-blown coastal sand ripples & warm organic grain variation.
    let dune_wave = sin(uv.y * 34.0 + vnoise(vec2<f32>(px * 3.8, uv.y * 6.0)) * 3.2);
    let broad_var = vnoise(vec2<f32>(px * 1.9, uv.y * 3.5));
    let fine_grain = hash21(floor(vec2<f32>(px * 140.0, uv.y * 140.0)));

    var dry = sand.dry_sand.rgb * (0.92 + 0.08 * broad_var + 0.038 * dune_wave + 0.05 * (fine_grain - 0.5));
    // Soft foreground vignette toward the very bottom edge for painterly depth.
    let fg_shade = smoothstep(0.62, 1.0, uv.y);
    dry = mix(dry, dry * sand.shadow_tint.rgb, fg_shade * 0.28);

    // Wet swash zone hugging the upper beach curve (tracks tide timing in beach_water.wgsl).
    let swash_reach = 0.26 + 0.065 * sin(t * 0.92 + sin(uv.x * 7.2) * 0.65)
        + 0.03 * vnoise(vec2<f32>(px * 6.0, 2.0));
    let wet_mask = 1.0 - smoothstep(swash_reach - 0.08, swash_reach + 0.09, uv.y);

    // Wet sand catches a silky sheen of sky/sunset/moonlight aligned with the celestial body.
    let rel_u = (uv.x - cel_u) / 0.24;
    let sheen_path = 0.35 + 0.65 * exp(-rel_u * rel_u);
    let wet_base = mix(sand.wet_sand.rgb, sand.sky_reflect.rgb, (0.20 + 0.22 * sheen_path) * (0.45 + 0.55 * day + 0.35 * twilight));
    var color = mix(dry, wet_base, wet_mask);

    // Aspect-corrected circular sunlit sand crystal glints on dry upper sand.
    let sp_grid = vec2<f32>(px * 36.0, uv.y * 36.0);
    let sp_cell = floor(sp_grid);
    let sp_local = fract(sp_grid) - 0.5;
    let sp_seed = hash21(sp_cell);
    let sp_circle = 1.0 - smoothstep(0.05, 0.22, length(sp_local));
    let sp_flicker = smoothstep(0.74, 0.99, sin(t * 2.0 + sp_seed * 6.283));
    let glint = sp_circle * sp_flicker * step(0.86, sp_seed) * (1.0 - wet_mask * 0.7) * (day * 0.32 + celeb * 0.28);
    color = color + vec3<f32>(1.0, 0.96, 0.84) * glint;

    return vec4<f32>(color, 1.0);
}
