// Procedural diurnal sky, atmospheric sun/moon scattering, twinkling starfield,
// horizon heat shimmer, and celebration aura WGSL fragment shader.

struct SkyVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct DiurnalSkyUniform {
    zenith_color: vec4<f32>,
    horizon_color: vec4<f32>,
    sun_glow_color: vec4<f32>,
    // xy = sun UV, z = sun elevation [-1..1], w = daylight_factor [0..1]
    sun_params: vec4<f32>,
    // xy = moon UV, z = moon elevation [-1..1], w = elapsed time seconds
    moon_params: vec4<f32>,
    // x = star intensity, y = heat shimmer strength, z = cloud/wisp density, w = celebration boost
    atmosphere: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> sky: DiurnalSkyUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var sum = 0.0;
    var amp = 0.5;
    for (var i = 0; i < 3; i = i + 1) {
        sum += amp * value_noise(p);
        p = p * 2.05 + vec2<f32>(11.3, 7.1);
        amp *= 0.5;
    }
    return sum;
}

@fragment
fn fragment(in: SkyVertexOutput) -> @location(0) vec4<f32> {
    // Bevy Rectangle UV: y = 0 at top, y = 1 at bottom -> flip so h = 1 at zenith, 0 at bottom.
    let h = clamp(1.0 - in.uv.y, 0.0, 1.0);
    let time_s = sky.moon_params.w;
    let daylight = sky.sun_params.w;

    // Subtle desert heat-shimmer distortion near lower horizon during hot daytime.
    let shimmer_mask = (1.0 - smoothstep(0.08, 0.45, h)) * sky.atmosphere.y * daylight;
    let shimmer = sin(in.uv.y * 95.0 - time_s * 5.2 + in.uv.x * 18.0) * 0.012 * shimmer_mask;

    // Smooth multi-step atmospheric vertical sky gradient with warm horizon scatter band.
    let grad_t = pow(clamp(h + shimmer, 0.0, 1.0), 0.72);
    let mid_sky = mix(sky.horizon_color.rgb, sky.zenith_color.rgb, 0.36);
    var col = mix(sky.horizon_color.rgb, mid_sky, smoothstep(0.0, 0.34, grad_t));
    col = mix(col, sky.zenith_color.rgb, smoothstep(0.24, 1.0, grad_t));

    // Aspect-corrected sky coordinates for circular celestial halos.
    let aspect = vec2<f32>(abs(dpdy(in.uv.y)) / max(abs(dpdx(in.uv.x)), 0.000001), 1.0);

    // Volumetric solar glow, soft rays & horizon scatter when sun is near or above horizon.
    let sun_vis = smoothstep(-0.28, 0.20, sky.sun_params.z);
    let sun_delta = (in.uv - sky.sun_params.xy) * aspect;
    let d_sun = length(sun_delta);
    let sun_ang = atan2(sun_delta.y, sun_delta.x);
    let soft_rays = 0.78 + 0.22 * (
        sin(sun_ang * 10.0 + time_s * 0.28) * 0.6 +
        cos(sun_ang * 16.0 - time_s * 0.18) * 0.4
    );
    let sun_halo = exp(-d_sun * 3.6) * 0.50 * soft_rays + exp(-d_sun * 11.5) * 0.38;
    col += sky.sun_glow_color.rgb * sun_halo * sun_vis;

    // Warm golden-rose horizon scatter glow during dawn & sunset (low sun elevation).
    let twilight_sun = smoothstep(-0.18, 0.08, sky.sun_params.z) * (1.0 - smoothstep(0.12, 0.55, sky.sun_params.z));
    let hb_d = (h - 0.16) * 5.2;
    let horizon_band = exp(-(hb_d * hb_d)) * exp(-abs(in.uv.x - sky.sun_params.x) * 2.2);
    col += sky.sun_glow_color.rgb * horizon_band * twilight_sun * 0.38;

    // Silvery nocturnal moon halo.
    let moon_vis = smoothstep(-0.22, 0.22, sky.moon_params.z);
    let d_moon = length((in.uv - sky.moon_params.xy) * aspect);
    let moon_halo = exp(-d_moon * 5.8) * 0.28 + exp(-d_moon * 16.0) * 0.14;
    col += vec3<f32>(0.74, 0.86, 1.0) * moon_halo * moon_vis * (1.0 - daylight * 0.75);

    // Soft drifting stylized high clouds / desert wisps tinted by sunrise & sunset.
    let wisp_density = sky.atmosphere.z;
    if (wisp_density > 0.01) {
        let cloud_uv = vec2<f32>(in.uv.x * 5.2 + time_s * 0.013, in.uv.y * 4.4);
        let n = fbm(cloud_uv) * 0.68 + fbm(cloud_uv * 2.1 - vec2<f32>(time_s * 0.008, 0.0)) * 0.32;
        let cloud_band = smoothstep(0.32, 0.78, h) * (1.0 - smoothstep(0.72, 0.98, h));
        let cloud_mask = smoothstep(0.54, 0.80, n) * cloud_band * wisp_density;
        let sunset_tint = mix(sky.horizon_color.rgb * 1.20, sky.sun_glow_color.rgb * 1.15, twilight_sun * 0.65);
        let cloud_tint = mix(sunset_tint, vec3<f32>(1.0, 0.98, 0.94), 0.52 * daylight * (1.0 - twilight_sun * 0.6));
        col = mix(col, cloud_tint, cloud_mask * 0.42);
    }

    // GPU procedural twinkling starfield + delicate Milky Way band at twilight & night.
    let night_strength = pow(clamp(1.0 - daylight, 0.0, 1.0), 1.35) * sky.atmosphere.x;
    if (night_strength > 0.01 && h > 0.18) {
        let horizon_fade = smoothstep(0.20, 0.54, h);

        // Delicate diagonal Milky Way luminous nebula ribbon across upper night sky.
        let mw_coord = vec2<f32>(
            (in.uv.x - 0.5) * 0.84 + (in.uv.y - 0.32) * 0.54,
            -(in.uv.x - 0.5) * 0.54 + (in.uv.y - 0.32) * 0.84
        );
        let mw_y = mw_coord.y * 7.5;
        let mw_band = exp(-(mw_y * mw_y));
        let mw_dust = fbm(mw_coord * vec2<f32>(7.5, 16.0) + vec2<f32>(2.4, 1.1));
        let mw_rift = smoothstep(0.35, 0.74, mw_dust);
        let mw_col = vec3<f32>(0.42, 0.50, 0.78) * mw_band * mw_rift * night_strength * horizon_fade * 0.24;
        col += mw_col;

        // Primary bright stars with individual twinkle rates and warm/cool tints.
        let grid = in.uv * vec2<f32>(148.0, 148.0 / aspect.x);
        let cell = floor(grid);
        let local = fract(grid) - 0.5;
        let rnd = hash21(cell);
        let star_thresh = select(0.966, 0.944, mw_band > 0.35);
        if (rnd > star_thresh) {
            let offset = vec2<f32>(hash21(cell + 13.7) - 0.5, hash21(cell + 29.1) - 0.5) * 0.55;
            let dist = length(local - offset);
            let mag = 0.65 + 0.75 * fract(rnd * 53.0);
            let core = (1.0 - smoothstep(0.01, 0.19, dist)) * mag;
            let twinkle = 0.58 + 0.42 * sin(time_s * (2.0 + fract(rnd * 91.0) * 3.8) + rnd * 40.0);
            let star_tint = mix(vec3<f32>(0.84, 0.91, 1.0), vec3<f32>(1.0, 0.93, 0.76), fract(rnd * 17.0));
            col += star_tint * core * twinkle * night_strength * horizon_fade * 1.25;
        }
    }

    // Warm golden festive celebration aura + rotating celebratory sunbeams when child answers correctly.
    let celeb = sky.atmosphere.w;
    if (celeb > 0.01) {
        let center_delta = (in.uv - vec2<f32>(0.5, 0.5)) * aspect;
        let center_dist = length(center_delta);
        let c_ang = atan2(center_delta.y, center_delta.x);
        let rays = 0.5 + 0.5 * sin(c_ang * 14.0 + time_s * 2.8);
        let fine_rays = 0.5 + 0.5 * cos(c_ang * 28.0 - time_s * 1.9);
        let aura = exp(-center_dist * 1.9) * (0.14 + 0.16 * rays + 0.08 * fine_rays) * celeb;
        col += vec3<f32>(1.0, 0.88, 0.44) * aura;
    }

    return vec4<f32>(col, 1.0);
}
