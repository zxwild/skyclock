// Procedural fairytale mushroom cap WGSL shader:
// 3D rounded dome shading, sculpted polka-dots or fairy-cap speckles by day,
// and pulsing bioluminescent cyan/emerald/violet inner luminescence by night!

struct MushroomVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct ForestMushroomUniform {
    day_cap_color: vec4<f32>,
    spot_color: vec4<f32>,
    biolum_color: vec4<f32>,
    gill_color: vec4<f32>,
    // x = daylight [0..1], y = biolum_strength [0..1.4], z = elapsed_secs, w = phase_offset
    params: vec4<f32>,
    // x = sun_azimuth [-1..1], y = spot_pattern (0=fairy speckles, 1=toadstool dots), z = celebration, w = wrong_dim
    style: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> mush: ForestMushroomUniform;

@fragment
fn fragment(in: MushroomVertexOutput) -> @location(0) vec4<f32> {
    // uv.x in [0..1] across cap width, uv.y in [0..1] from lower gill rim to crown apex.
    let u = clamp(in.uv.x, 0.0, 1.0);
    let v = clamp(in.uv.y, 0.0, 1.0);
    let daylight = mush.params.x;
    let biolum = mush.params.y;
    let time_s = mush.params.z;
    let phase = mush.params.w;
    let sun_x = mush.style.x;

    // Pseudo-hemispherical 3D dome normal for rich rounded volume.
    let nx = (u - 0.5) * 1.85;
    let ny = (v - 0.25) * 1.15;
    let nz = sqrt(max(1.0 - min(nx * nx + ny * ny * 0.45, 0.90), 0.10));
    let nrm = normalize(vec3<f32>(nx, ny, nz));
    let light_dir = normalize(vec3<f32>(sun_x * 0.72, 0.58, 0.65));
    let ndl = clamp(dot(nrm, light_dir), 0.0, 1.0);
    let spec_h = normalize(light_dir + vec3<f32>(0.0, 0.0, 1.0));
    let ndh = clamp(dot(nrm, spec_h), 0.0, 1.0);
    let spec = ndh * ndh * ndh * ndh * ndh * ndh * 0.28 * (0.35 + 0.65 * daylight);

    // Subtle radial gill ribbing near the bottom edge of the cap.
    let rib = sin(u * 38.0 + phase) * 0.5 + 0.5;
    let lower_rim = 1.0 - smoothstep(0.06, 0.28, v);

    // Decorative cream dots / luminescent fairy spots on the cap dome.
    let spot_a = length(vec2<f32>((u - 0.28) * 1.25, (v - 0.52) * 1.05));
    let spot_b = length(vec2<f32>((u - 0.52) * 1.15, (v - 0.74) * 1.05));
    let spot_c = length(vec2<f32>((u - 0.73) * 1.25, (v - 0.48) * 1.05));
    let spot_d = length(vec2<f32>((u - 0.44) * 1.35, (v - 0.34) * 1.15));
    let spot_e = length(vec2<f32>((u - 0.64) * 1.35, (v - 0.68) * 1.15));
    let d_spot = min(min(min(spot_a, spot_b), min(spot_c, spot_d)), spot_e);
    let spot_r = mix(0.065, 0.105, mush.style.y);
    let spot_mask = 1.0 - smoothstep(spot_r * 0.68, spot_r, d_spot);

    // Day palette shaded by spherical lighting + warm lower gill underside bounce.
    let day_shade = 0.42 + 0.66 * ndl;
    var base = mush.day_cap_color.rgb * day_shade;
    base = mix(base, mush.spot_color.rgb * (0.62 + 0.42 * ndl), spot_mask * 0.90);
    base = mix(base, mush.gill_color.rgb * (0.75 + 0.25 * rib), lower_rim * 0.55);
    base += vec3<f32>(1.0, 0.96, 0.88) * spec;

    // Gentle night darkening of passive cap surface before adding self-luminous magic!
    let ambient_dim = mix(0.34, 1.0, daylight);
    var col = base * ambient_dim;

    // Pulsing fairytale bioluminescence concentrated in spots, lower gill edge, and translucent crown!
    let pulse = 0.78 + 0.22 * sin(time_s * 1.85 + phase);
    let glow_eff = clamp(biolum * pulse * (1.0 - mush.style.w * 0.65) + mush.style.z * 0.55, 0.0, 1.6);
    if (glow_eff > 0.01) {
        let rim_glow = lower_rim * (0.65 + 0.35 * rib);
        let dome_translucency = (1.0 - smoothstep(0.15, 0.92, v)) * 0.45 + 0.22;
        let spot_glow = spot_mask * 0.95;
        let emissive = mush.biolum_color.rgb * (dome_translucency + rim_glow * 0.72 + spot_glow * 0.85) * glow_eff;
        col += emissive;
    }

    return vec4<f32>(col, 1.0);
}
