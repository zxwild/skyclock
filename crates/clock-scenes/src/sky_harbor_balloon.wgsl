// Procedural silk hot-air balloon & airship hull WGSL shader for Sky Harbor.
// Metal-safe: explicit Bevy 0.20 VertexOutput, strictly ascending smoothstep ranges, zero exponential calls.

struct SkyBalloonVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct SkyBalloonUniform {
    primary_color: vec4<f32>,
    secondary_color: vec4<f32>,
    accent_color: vec4<f32>,
    burner_color: vec4<f32>,
    // x = azimuth_x, y = daylight, z = elapsed_secs, w = celebration_boost
    params: vec4<f32>,
    // x = pattern_mode (0=stripes, 1=chevron, 2=patchwork, 3=airship),
    // y = stripe_count, z = burner_strength, w = phase
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> u: SkyBalloonUniform;

@fragment
fn fragment(in: SkyBalloonVertexOutput) -> @location(0) vec4<f32> {
    let uv = clamp(in.uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    // uv.y = 0 at top crown, uv.y = 1 at bottom mouth.
    let height_up = clamp(1.0 - uv.y, 0.0, 1.0);
    let mode = u.style.x;
    let stripes = max(u.style.y, 3.0);

    // Spherical normal approximation across dome/hull for soft 3D volume.
    let nx = clamp((uv.x - 0.5) * 2.0, -0.98, 0.98);
    let ny = clamp((height_up - 0.52) * 1.85, -0.95, 0.95);
    let nz_sq = max(0.06, 1.0 - nx * nx * 0.72 - ny * ny * 0.45);
    let nz = sqrt(nz_sq);

    // Cylindrical meridian angle for realistic curved gores on a round balloon.
    let arc_u = 0.5 + asin(clamp(nx * 0.94, -0.94, 0.94)) / 3.14159265;

    var base_rgb = u.primary_color.rgb;
    var seam_shade = 1.0;

    if mode < 0.5 {
        // Mode 0: Classic vertical silk gores + decorative equatorial gold trim band.
        let gore = arc_u * stripes;
        let gore_idx = floor(gore);
        let gore_f = fract(gore);
        let is_alt = gore_idx - 2.0 * floor(gore_idx * 0.5);
        base_rgb = mix(u.primary_color.rgb, u.secondary_color.rgb, is_alt);

        // Soft quilted gore seam puffing.
        let seam = smoothstep(0.0, 0.14, gore_f) * smoothstep(0.0, 0.14, 1.0 - gore_f);
        seam_shade = 0.84 + 0.16 * seam;

        // Equatorial gold sash with diamond motifs.
        let band_dist = abs(height_up - 0.56);
        let band_mask = 1.0 - smoothstep(0.055, 0.085, band_dist);
        let trim_line = 1.0 - smoothstep(0.070, 0.092, band_dist);
        let diamond_x = abs(fract(arc_u * stripes * 2.0) - 0.5) * 2.0;
        let diamond_y = band_dist / 0.07;
        let diamond = 1.0 - smoothstep(0.55, 0.85, diamond_x + diamond_y);
        base_rgb = mix(base_rgb, u.accent_color.rgb, trim_line * 0.85);
        base_rgb = mix(base_rgb, u.primary_color.rgb * 0.92 + u.accent_color.rgb * 0.25, band_mask * 0.75);
        base_rgb = mix(base_rgb, u.accent_color.rgb * 1.15, diamond * band_mask * 0.88);
    } else if mode < 1.5 {
        // Mode 1: Playful storybook chevron zig-zag bands.
        let gore = arc_u * stripes;
        let gore_f = fract(gore);
        let zig = abs(gore_f - 0.5) * 2.0;
        let wave_y = height_up * 4.5 + zig * 0.55;
        let band_idx = floor(wave_y);
        let band_f = fract(wave_y);
        let is_alt = band_idx - 2.0 * floor(band_idx * 0.5);
        let edge_soft = smoothstep(0.0, 0.09, band_f) * smoothstep(0.0, 0.09, 1.0 - band_f);
        base_rgb = mix(u.primary_color.rgb, u.secondary_color.rgb, is_alt);
        base_rgb = mix(u.accent_color.rgb, base_rgb, 0.35 + 0.65 * edge_soft);
        let seam = smoothstep(0.0, 0.12, gore_f) * smoothstep(0.0, 0.12, 1.0 - gore_f);
        seam_shade = 0.86 + 0.14 * seam;
    } else if mode < 2.5 {
        // Mode 2: Festive storybook diamond patchwork with golden star medallions.
        let u_cell = arc_u * stripes;
        let v_cell = height_up * 4.2;
        let cu = floor(u_cell);
        let cv = floor(v_cell);
        let fu = fract(u_cell);
        let fv = fract(v_cell);
        let checker_raw = cu + cv;
        let checker = checker_raw - 2.0 * floor(checker_raw * 0.5);
        base_rgb = mix(u.primary_color.rgb, u.secondary_color.rgb, checker);

        let d_center = length(vec2<f32>(fu - 0.5, fv - 0.5));
        let dot_mask = 1.0 - smoothstep(0.14, 0.24, d_center);
        base_rgb = mix(base_rgb, u.accent_color.rgb, dot_mask * 0.88);

        let seam = smoothstep(0.0, 0.12, fu) * smoothstep(0.0, 0.12, 1.0 - fu);
        seam_shade = 0.86 + 0.14 * seam;
    } else {
        // Mode 3: Sleek brass-trimmed airship / zeppelin hull with lengthwise stripes.
        let long_f = fract(height_up * 5.0);
        let center_stripe = 1.0 - smoothstep(0.06, 0.12, abs(height_up - 0.50));
        let twin_trim = 1.0 - smoothstep(0.025, 0.055, abs(abs(height_up - 0.50) - 0.14));
        let nose_cap = 1.0 - smoothstep(0.08, 0.18, min(uv.x, 1.0 - uv.x));
        base_rgb = mix(u.primary_color.rgb, u.secondary_color.rgb, center_stripe * 0.92);
        base_rgb = mix(base_rgb, u.accent_color.rgb, max(twin_trim * 0.90, nose_cap * 0.65));
        let rib = smoothstep(0.0, 0.10, fract(uv.x * stripes)) * smoothstep(0.0, 0.10, 1.0 - fract(uv.x * stripes));
        let seam_h = smoothstep(0.0, 0.10, long_f) * smoothstep(0.0, 0.10, 1.0 - long_f);
        seam_shade = 0.88 + 0.08 * rib + 0.04 * seam_h;
    }

    // Crown & mouth brass collar detail on hot-air balloons.
    if mode < 2.5 {
        let crown = smoothstep(0.89, 0.96, height_up);
        let skirt = 1.0 - smoothstep(0.04, 0.11, height_up);
        base_rgb = mix(base_rgb, u.accent_color.rgb * 0.95, max(crown * 0.72, skirt * 0.82));
    }

    // Directional Sun/Moon 3D shading + soft silk sheen.
    let light_x = clamp(u.params.x * 0.82, -0.78, 0.78);
    let light_dir = normalize(vec3<f32>(light_x, 0.45, 0.72));
    let nrm = normalize(vec3<f32>(nx * 0.82, ny * 0.58, nz));
    let ndotl = clamp(dot(nrm, light_dir), 0.0, 1.0);

    let day = clamp(u.params.y, 0.0, 1.0);
    let night_dim = 0.34 + 0.66 * day;
    let ambient = mix(vec3<f32>(0.24, 0.30, 0.48), vec3<f32>(0.54, 0.58, 0.66), day);
    let key_tint = mix(vec3<f32>(0.62, 0.72, 0.94), vec3<f32>(1.04, 1.00, 0.92), day);

    var col = base_rgb * seam_shade * (ambient * 0.64 + key_tint * (0.42 + 0.66 * ndotl)) * night_dim;

    // Gentle sunlit silk highlight & rim bounce.
    let spec_raw = clamp(ndotl * 1.15 - 0.25, 0.0, 1.0);
    let spec = spec_raw * spec_raw * spec_raw;
    col += key_tint * spec * (0.14 + 0.18 * day);

    let rim = 1.0 - smoothstep(0.15, 0.88, nz);
    col += mix(vec3<f32>(0.42, 0.56, 0.86), vec3<f32>(1.0, 0.92, 0.72), day) * rim * 0.18;

    // Warm internal lantern glow from the hot-air burner shining through the silk at dusk/night!
    let flicker = 0.88 + 0.12 * sin(u.params.z * 6.4 + u.style.w * 2.3)
        + 0.06 * sin(u.params.z * 11.2 + u.style.w);
    let mouth_dist = length(vec2<f32>(nx * 0.75, height_up * 1.15));
    let lantern_core = 1.0 - smoothstep(0.05, 0.96, mouth_dist);
    let lantern_soft = lantern_core * lantern_core;
    let burner_amt = u.style.z * flicker * (0.85 + 0.35 * u.params.w);
    // Warm amber glow blends beautifully with the balloon's own silk color!
    col += (u.burner_color.rgb * 0.72 + base_rgb * 0.55) * lantern_soft * burner_amt * 1.15;

    // Celebration golden shimmer.
    col += vec3<f32>(0.22, 0.18, 0.08) * u.params.w * (0.35 + 0.65 * rim);

    return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
