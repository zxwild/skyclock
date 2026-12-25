// Crisp Mediterranean Azure Coast sea WGSL shader:
// vivid deep-sapphire-to-turquoise color gradient, fine intersecting wavelets,
// sharp solar/lunar specular path + aspect-corrected circular sparkles,
// nighttime village reflection, and a clean crisp shoreline surf edge (zero blurriness).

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

// Smooth curved cove shoreline height in top-down UV space (v = 0 horizon, v = 1 bottom).
fn shoreline_v(u: f32) -> f32 {
    let c = u - 0.5;
    return 0.77 - 0.11 * c * c * 4.0
        + 0.012 * sin(u * 11.5 + 0.6)
        + 0.005 * cos(u * 23.0 - 0.4);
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

    // Gentle tide swash along the curved shoreline.
    let swash_phase = t * 0.92 + sin(uv.x * 7.2) * 0.55;
    let swash = sin(swash_phase) * 0.014 + sin(swash_phase * 2.0 - 0.7) * 0.004;
    let shore_v = shoreline_v(uv.x) + swash;

    // Crisp shoreline cutoff (clean ~2px anti-aliased water edge, zero foggy halo).
    let dist_from_shore = shore_v - uv.y;
    let edge_alpha = smoothstep(-0.002, 0.004, dist_from_shore);
    if (edge_alpha <= 0.001) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Normalized depth: 0 at shoreline -> 1 at deep horizon.
    let depth = clamp(dist_from_shore / max(shore_v, 0.15), 0.0, 1.0);
    let persp = 1.0 + (1.0 - uv.y) * 2.4;
    let px = uv.x * aspect;

    // Crisp, fine intersecting Mediterranean wave trains (matching desert / maya / mountains).
    let w1 = sin(uv.y * 136.0 * persp - t * 1.9 + 1.8 * sin(px * 6.8 + t * 0.55));
    let w2 = sin(uv.y * 86.0 * persp + t * 1.35 + 1.4 * sin(px * 11.5 - t * 0.85));
    let w3 = cos((px * 15.0 + uv.y * 62.0) - t * 2.1);
    let waves = w1 + w2;
    let ripple = 0.45 * w1 + 0.35 * w2 + 0.20 * w3;

    // Rich, crisp azure gradient: vivid Côte d'Azur turquoise near shore -> deep sapphire offshore.
    let shallow_mix = 1.0 - smoothstep(0.02, 0.58, depth);
    var color = mix(water.deep_water.rgb, water.shallow_water.rgb, shallow_mix);
    // Crisp wavelet crest/trough light modulation so surface reads sharply.
    color = color * (0.91 + 0.13 * ripple);

    // Subtle crisp sky reflection without washing out the water saturation.
    let sky_refl = mix(water.sky_horizon.rgb, water.sky_zenith.rgb, 0.45 + 0.35 * uv.y);
    let fresnel = clamp(0.11 + 0.18 * (1.0 - smoothstep(0.0, 0.72, uv.y)) + 0.04 * ripple, 0.08, 0.32);
    color = mix(color, sky_refl, fresnel);

    // Warm golden shimmering reflection of the left-flank Riviera hillside village at dusk/night.
    let village_u = (uv.x - 0.19) / 0.11;
    let village_band = exp(-village_u * village_u) * (1.0 - smoothstep(0.06, 0.64, uv.y));
    let village_shimmer = smoothstep(0.05, 0.95, 0.5 + 0.5 * sin(uv.y * 120.0 + t * 2.8 + w1 * 2.4));
    color = color + vec3<f32>(1.0, 0.58, 0.16) * village_band * village_shimmer * village_glow * 0.42;

    // Sharp specular wave-crest glints along the sun / moon reflection column.
    let path_width = 0.042 + 0.105 * uv.y;
    let rel_u = (uv.x + ripple * 0.007 - cel_u) / path_width;
    let path_env = exp(-rel_u * rel_u);
    let wave_glint = smoothstep(1.42, 1.94, waves);

    // Aspect-ratio-corrected crisp circular pinpoints on bright crests.
    let sparkle_grid = vec2<f32>(px * 26.0, uv.y * 26.0);
    let sp_cell = floor(sparkle_grid);
    let sp_local = fract(sparkle_grid) - 0.5;
    let sp_seed = hash21(sp_cell);
    let sp_jitter = vec2<f32>(sp_seed - 0.5, hash21(sp_cell + 17.3) - 0.5) * 0.42;
    let sp_circle = 1.0 - smoothstep(0.03, 0.14, length(sp_local - sp_jitter));
    let sp_twinkle = smoothstep(0.66, 0.99, sin(t * (2.8 + sp_seed * 3.6) + sp_seed * 6.283));
    let sparkle_dot = sp_circle * sp_twinkle * step(0.55, sp_seed);

    let glint_strength = 0.56 + 0.44 * day + 0.25 * twilight + 0.35 * celeb;
    color = color + water.glint_color.rgb
        * (path_env * (0.14 + 0.78 * wave_glint) + wave_glint * 0.10 + sparkle_dot * (0.12 + 0.88 * path_env))
        * glint_strength;

    // Clean, razor-crisp thin surf foam lip hugging the shoreline (zero wide blurry cloud).
    let lip_wave = 0.003 * sin(px * 24.0 + t * 1.4) + 0.002 * cos(px * 41.0 - t * 1.9);
    let foam_lip = (1.0 - smoothstep(0.003, 0.015 + lip_wave, dist_from_shore))
        * smoothstep(-0.001, 0.003, dist_from_shore);
    color = mix(color, water.foam_color.rgb, clamp(foam_lip * 0.88, 0.0, 0.90));

    // Tight horizon edge integration at v -> 0.
    let horizon_fade = 1.0 - smoothstep(0.0, 0.028, uv.y);
    color = mix(color, water.sky_horizon.rgb, horizon_fade * 0.34);

    return vec4<f32>(color, edge_alpha);
}
