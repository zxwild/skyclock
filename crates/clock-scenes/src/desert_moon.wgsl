// Procedural crescent moon (месяц) WGSL shader with subtle crater relief,
// spherical limb shading, crisp anti-aliased horns, and soft silvery atmospheric aura.

struct MoonVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct DesertMoonUniform {
    base_color: vec4<f32>,
    halo_color: vec4<f32>,
    // x = opacity [0..1], y = elapsed_secs, z = daylight_factor, w = celebration_boost
    params: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> moon: DesertMoonUniform;

fn crater_field(p: vec2<f32>, center: vec2<f32>, radius: f32) -> f32 {
    let d = length(p - center) / radius;
    let bowl = (1.0 - smoothstep(0.25, 1.0, d)) * 0.16;
    let rim_d = (d - 0.90) * 6.5;
    let rim = exp(-(rim_d * rim_d)) * 0.09;
    let dir = dot(normalize(p - center + vec2<f32>(1e-4, 0.0)), normalize(vec2<f32>(-0.7, 0.5)));
    let relief = (1.0 - smoothstep(0.72, 1.05, d)) * smoothstep(0.25, 0.75, d) * dir * 0.08;
    return -bowl + rim + relief;
}

@fragment
fn fragment(in: MoonVertexOutput) -> @location(0) vec4<f32> {
    // Map UV [0..1] to centered [-1..1] coordinates (flip y so +y is up).
    let p = vec2<f32>(in.uv.x * 2.0 - 1.0, (1.0 - in.uv.y) * 2.0 - 1.0);
    let r = length(p);
    let disc_r = 0.50;

    // Outer lunar circle minus an offset cutout circle -> classic unmistakable crescent moon!
    let outer_disc = 1.0 - smoothstep(disc_r - 0.018, disc_r + 0.018, r);
    let cutout_center = vec2<f32>(0.21, 0.11);
    let cutout_r = disc_r * 0.86;
    let d_cut = length(p - cutout_center);
    let cutout_mask = smoothstep(cutout_r - 0.018, cutout_r + 0.018, d_cut);

    let crescent = outer_disc * cutout_mask;

    // Soft silvery atmospheric halo hugging the crescent (letting night stars show through the hollow).
    let d_halo = length(p + vec2<f32>(0.10, 0.05));
    let halo = exp(-max(d_halo - disc_r * 0.55, 0.0) * 4.4)
        * 0.42
        * (1.0 - smoothstep(0.42, 1.0, r))
        * (0.35 + 0.65 * cutout_mask);

    if (crescent < 0.001 && halo < 0.004) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Normalized coordinates inside lunar sphere [-1..1] for gentle 3D shading & craters on the crescent.
    let lp = p / disc_r;
    let z_sphere = sqrt(max(1.0 - dot(lp, lp), 0.0));
    let nrm = normalize(vec3<f32>(lp.x, lp.y, z_sphere + 0.001));
    let light_dir = normalize(vec3<f32>(-0.55, -0.15, 0.82));
    let sphere_shade = 0.78 + 0.26 * max(dot(nrm, light_dir), 0.0);

    // Subtle soft shading near the inner terminator curve for crisp sculptural volume.
    let inner_edge = smoothstep(cutout_r, cutout_r + 0.16, d_cut);
    let terminator_shade = 0.84 + 0.16 * inner_edge;

    // Delicate craters positioned cleanly along the illuminated crescent arc.
    var crater = 0.0;
    crater += crater_field(lp, vec2<f32>(-0.56, 0.22), 0.20);
    crater += crater_field(lp, vec2<f32>(-0.62, -0.20), 0.24);
    crater += crater_field(lp, vec2<f32>(-0.34, -0.60), 0.20);
    crater += crater_field(lp, vec2<f32>(-0.14, 0.68), 0.15);
    crater += crater_field(lp, vec2<f32>(0.12, -0.70), 0.16);

    let lunar_tone = clamp(sphere_shade * terminator_shade + crater, 0.62, 1.12);
    let crescent_col = moon.base_color.rgb * lunar_tone;

    // Gentle luminous rim along outer crescent arc.
    let rim_glow = pow(clamp(1.0 - z_sphere, 0.0, 1.0), 2.0) * 0.18 * crescent;
    let final_rgb = mix(moon.halo_color.rgb, crescent_col + moon.halo_color.rgb * rim_glow, crescent);
    let alpha = clamp((crescent + halo * (1.0 - crescent)) * moon.params.x, 0.0, 1.0);

    return vec4<f32>(final_rgb, alpha);
}
