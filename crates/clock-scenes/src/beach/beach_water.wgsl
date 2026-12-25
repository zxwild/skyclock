// Crystal-clear Mediterranean Azure Coast water WGSL shader:
// depth-graded sapphire-to-turquoise transparency, visible sandy seabed with sunlit caustics,
// directional swells, sky & cliffside-village reflections, aspect-corrected circular sun/moon
// sparkles, and organic lapping lacy surf foam along the curved cove shoreline.

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct BeachWaterUniform {
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    deep_water: vec4<f32>,
    shallow_water: vec4<f32>,
    seabed_color: vec4<f32>,
    glint_color: vec4<f32>,
    foam_color: vec4<f32>,
    // x = elapsed_secs, y = daylight [0..1], z = active_celestial_u [0..1], w = twilight [0..1]
    params: vec4<f32>,
    // x = aspect_ratio (width / height), y = village_glow [0..1], z = celebration [0..1], w = sun_elev [0..1]
    extra: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> water: BeachWaterUniform;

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

// Smooth curved cove shoreline height in top-down UV space (v = 0 horizon, v = 1 bottom).
fn shoreline_v(u: f32) -> f32 {
    let c = u - 0.5;
    // Gentle inward crescent bay with subtle rocky headlands on the far flanks.
    return 0.77 - 0.13 * c * c * 4.0
        + 0.018 * sin(u * 11.5 + 0.6)
        + 0.009 * cos(u * 23.0 - 0.4);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv; // Top-down: v = 0 at horizon, v = 1 at bottom of water strip.
    let t = water.params.x;
    let day = water.params.y;
    let cel_u = water.params.z;
    let twilight = water.params.w;
    let aspect = max(water.extra.x, 1.0);
    let village_glow = water.extra.y;
    let celeb = water.extra.z;

    // Animated tide swash gently advancing and receding along the curved shoreline.
    let swash_phase = t * 0.92 + sin(uv.x * 7.2) * 0.65;
    let swash = sin(swash_phase) * 0.026 + sin(swash_phase * 2.0 - 0.7) * 0.009;
    let shore_v = shoreline_v(uv.x) + swash;

    // Signed distance from shoreline: > 0 is open water, <= 0 is dry sand beyond swash.
    let dist_from_shore = shore_v - uv.y;
    let edge_alpha = smoothstep(-0.012, 0.022, dist_from_shore);
    if (edge_alpha <= 0.001) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Normalized depth: 0 at shoreline -> 1 at deep horizon.
    let depth = clamp(dist_from_shore / max(shore_v, 0.15), 0.0, 1.0);
    let persp = 1.0 + (1.0 - uv.y) * 2.8;

    // Multi-layered directional Mediterranean swells & capillary ripples.
    let px = uv.x * aspect;
    let swell_a = sin(uv.y * 42.0 * persp - t * 1.55 + sin(px * 3.1 + t * 0.45) * 1.6);
    let swell_b = cos(uv.y * 68.0 * persp + t * 1.15 + sin(px * 5.8 - t * 0.70) * 1.9);
    let swell_c = sin((px * 9.5 + uv.y * 26.0) - t * 2.1);
    let ripple = 0.48 * swell_a + 0.34 * swell_b + 0.18 * swell_c;

    // Depth-graded water absorption: crystal turquoise shallows -> deep cobalt/sapphire offshore.
    let shallow_mix = 1.0 - smoothstep(0.04, 0.66, depth);
    let water_body = mix(water.deep_water.rgb, water.shallow_water.rgb, shallow_mix);

    // Transparent seabed + submerged boulders + shimmering underwater caustics in the shallows.
    let clarity = (1.0 - smoothstep(0.02, 0.46, depth)) * (0.45 + 0.55 * day);
    let bed_uv = vec2<f32>(px * 4.2, uv.y * 9.5) + vec2<f32>(ripple * 0.08, swell_a * 0.05);
    let bed_n1 = vnoise(bed_uv + vec2<f32>(t * 0.18, -t * 0.14));
    let bed_n2 = vnoise(bed_uv * 1.65 - vec2<f32>(t * 0.22, t * 0.12));
    let caustic_ridge = 1.0 - abs(bed_n1 - bed_n2) * 2.6;
    let caustic_clamped = clamp(caustic_ridge, 0.0, 1.0);
    let caustic = caustic_clamped * caustic_clamped * caustic_clamped;

    // Subtle dark submerged coastal rocks visible through shallow turquoise water near flanks.
    let reef_noise = vnoise(vec2<f32>(px * 2.2, uv.y * 6.5));
    let flank_reef = smoothstep(0.22, 0.46, abs(uv.x - 0.5)) * smoothstep(0.56, 0.78, reef_noise);
    let seabed = mix(water.seabed_color.rgb, water.seabed_color.rgb * 0.42, flank_reef * 0.75);
    let lit_seabed = seabed + vec3<f32>(0.24, 0.44, 0.42) * caustic * (0.28 + 0.72 * day);

    var color = mix(water_body, lit_seabed, clarity * 0.68);

    // Live Fresnel sky reflection (stronger near the distant horizon, softened in shallows).
    let sky_refl = mix(water.sky_horizon.rgb, water.sky_zenith.rgb, 0.35 + 0.45 * uv.y);
    let fresnel = (0.14 + 0.44 * (1.0 - smoothstep(0.0, 0.85, uv.y))) * (0.85 + 0.15 * ripple);
    color = mix(color, sky_refl, clamp(fresnel, 0.08, 0.58));

    // Warm golden reflection of the left-flank Riviera hillside village & lighthouse at dusk/night.
    let village_u = (uv.x - 0.19) / 0.12;
    let village_band = exp(-village_u * village_u) * (1.0 - smoothstep(0.06, 0.68, uv.y));
    let village_shimmer = 0.55 + 0.45 * sin(uv.y * 95.0 + t * 2.8 + swell_a * 2.2);
    color = color + vec3<f32>(1.0, 0.58, 0.18) * village_band * village_shimmer * village_glow * 0.36;

    // Sun / moon shimmer path + aspect-ratio-corrected circular micro-sparkles.
    let path_width = 0.045 + 0.12 * uv.y;
    let rel_u = (uv.x + ripple * 0.008 - cel_u) / path_width;
    let path_env = exp(-rel_u * rel_u);
    let ribbon_glint = smoothstep(0.56, 0.96, ripple);

    // Circular sparkle grid scaled by real aspect ratio (never stretched rectangles).
    let sparkle_grid = vec2<f32>(uv.x * aspect * 22.0, uv.y * 22.0);
    let sp_cell = floor(sparkle_grid);
    let sp_local = fract(sparkle_grid) - 0.5;
    let sp_seed = hash21(sp_cell);
    let sp_jitter = vec2<f32>(sp_seed - 0.5, hash21(sp_cell + 17.3) - 0.5) * 0.45;
    let sp_dist = length(sp_local - sp_jitter);
    let sp_circle = 1.0 - smoothstep(0.06, 0.24, sp_dist);
    let sp_twinkle = smoothstep(0.58, 0.98, sin(t * (2.6 + sp_seed * 3.8) + sp_seed * 6.283));
    let sparkle_dot = sp_circle * sp_twinkle * step(0.42, sp_seed);

    let glint_strength = 0.52 + 0.48 * day + 0.28 * twilight + 0.35 * celeb;
    color = color + water.glint_color.rgb
        * (path_env * (0.20 + 0.72 * ribbon_glint) + sparkle_dot * (0.14 + 0.86 * path_env))
        * glint_strength;

    // Lacy white surf foam breaking along the advancing shoreline + secondary offshore wave crest.
    let foam_noise = vnoise(vec2<f32>(px * 16.0, uv.y * 26.0 - t * 0.85));
    let foam_lace = smoothstep(0.30, 0.74, foam_noise);
    let primary_band = (1.0 - smoothstep(0.005, 0.058, dist_from_shore))
        * smoothstep(-0.008, 0.012, dist_from_shore);
    let primary_foam = primary_band * (0.48 + 0.52 * foam_lace);

    let second_wave_dist = abs(dist_from_shore - (0.095 + 0.018 * sin(t * 0.92 + uv.x * 5.0)));
    let second_foam = (1.0 - smoothstep(0.004, 0.026, second_wave_dist))
        * smoothstep(0.42, 0.78, foam_noise)
        * 0.58;

    let foam_total = clamp(primary_foam + second_foam, 0.0, 0.94);
    color = mix(color, water.foam_color.rgb, foam_total);

    // Subtle horizon atmospheric softening into the sky band at v -> 0.
    let horizon_fade = 1.0 - smoothstep(0.0, 0.075, uv.y);
    color = mix(color, water.sky_horizon.rgb, horizon_fade * 0.58);

    return vec4<f32>(color, edge_alpha);
}
